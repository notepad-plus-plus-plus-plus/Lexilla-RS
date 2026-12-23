//! Lexing and folding throughput benchmarks.
//!
//! `cargo bench -p notepadrust-syntax [-- <args>]`
//!
//! Arguments:
//!
//! - a positional substring — only run cases whose id contains it
//! - `--list` — print the case ids and exit
//! - `--quick` — shorter runs (about 0.3 ms per batch, 3 batches); for CI
//!   smoke runs where precision matters less
//! - `--json` — one JSON object per line instead of the human table
//! - `--bench` — ignored (Cargo passes it when running via `cargo bench`)
//!
//! The harness is deliberately dependency-free: batches are timed with
//! `std::time::Instant` and the median batch is reported. Every case lexes a
//! document from the vendored upstream corpus (`tests/upstream-examples/`),
//! so the inputs are the same bytes the byte-exactness tests verify, and no
//! benchmark data has to be maintained separately. Three metrics are
//! measured per case:
//!
//! - `lex whole` — [`Lexer5::lex`] over the whole document, the cost of a
//!   full re-colourise.
//! - `fold whole` — [`Lexer5::fold`] over the whole document, with the
//!   `fold` option enabled like a host that turns folding on. A dash means
//!   the `Fold` method is a no-op for that lexer: hypertext computes its
//!   fold levels inline during `lex` (so its folding cost is included in
//!   the lex numbers), and markdown/errorlist define no folder at all.
//! - `relex 5 lines` — `lex` of a five-line window starting at a
//!   mid-document line boundary with the initial style taken from the
//!   character before the window, exactly as a host restarts incremental
//!   lexing after an edit. The share column shows this cost relative to the
//!   full-document pass, which is the incremental-processing win. Note that
//!   the cpp lexer's restart cost includes rebuilding the preprocessor
//!   define table from the define history below the restart line, exactly
//!   as the reference does; define-heavy documents (the `@1m` tiled
//!   `AllStyles.cxx` repeats one `#define` per region) pay proportionally.
//!
//! Cases suffixed `@1m` are the same documents tiled to about 1 MiB to
//! exercise large-document behaviour beyond the CPU caches. Setting up the
//! document (`TestDocument::set`) is not part of any measurement; the timed
//! operations are the lexer calls alone.

use std::cmp::Ordering;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use notepadrust_syntax::document::Document;
use notepadrust_syntax::lexer_module::Lexer5;
use notepadrust_syntax::test_support::TestDocument;

const BOM: &[u8] = b"\xEF\xBB\xBF";

/// Lines of context re-lexed by the incremental metric.
const WINDOW_LINES: usize = 5;

/// A benchmark case: a corpus document, the lexer that owns it, and a
/// representative keyword configuration (self-authored keyword lists of the
/// language; the corpus properties are configuration, not benchmark input,
/// and keyword-list size is what shapes lookup cost).
///
/// Cases live in `benches/cases.tsv` — the single workload manifest shared
/// with the compiled-reference driver of the head-to-head harness
/// (`tools/head_to_head.py`), so both engines always run the exact same
/// documents with the exact same configuration.
struct Case {
    id: String,
    language: String,
    file: String,
    /// Repeat the document on line boundaries to at least this many bytes
    /// (0 = plain document). Tiled cases are reported as `id@1m`.
    tile: usize,
    /// Word lists 0..8; empty entries are left unset.
    keywords: [String; 8],
    /// Extra lexer properties (`key`, `value`) applied after folding is
    /// enabled, for options a host must set for the folder to run.
    props: Vec<(String, String)>,
}

/// Parse the shared case manifest: tab-separated `id`, `lexer`, `file`,
/// `tile`, eight keyword lists, then `key=value` property pairs joined by
/// `;` (empty = none).
fn load_cases() -> Vec<Case> {
    const TSV: &str = include_str!("cases.tsv");
    let mut cases = Vec::new();
    for line in TSV.lines() {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 13, "cases.tsv row must have 13 fields: {line:?}");
        let keywords = std::array::from_fn::<String, 8, _>(|i| f[4 + i].to_string());
        let props = f[12]
            .split(';')
            .filter(|p| !p.is_empty())
            .map(|p| {
                let (k, v) = p.split_once('=').expect("cases.tsv prop must be key=value");
                (k.to_string(), v.to_string())
            })
            .collect();
        cases.push(Case {
            id: f[0].to_string(),
            language: f[1].to_string(),
            file: f[2].to_string(),
            tile: f[3].parse().expect("cases.tsv tile bytes"),
            keywords,
            props,
        });
    }
    cases
}

/// The id a case is reported under (tiled cases get the `@1m` suffix).
fn case_id(case: &Case) -> String {
    if case.tile > 0 {
        format!("{}@1m", case.id)
    } else {
        case.id.clone()
    }
}

fn corpus_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("upstream-examples")
}

fn read_corpus(file: &str) -> Vec<u8> {
    let mut text = fs::read(corpus_dir().join(file))
        .unwrap_or_else(|e| panic!("read corpus document {file}: {e}"));
    if text.starts_with(BOM) {
        text.drain(..BOM.len());
    }
    text
}

/// Repeat `text` (on line boundaries) until at least `target` bytes.
fn tile_to(text: &[u8], target: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(target + text.len() + 1);
    while out.len() < target {
        if !out.is_empty() && out.last() != Some(&b'\n') {
            out.push(b'\n');
        }
        out.extend_from_slice(text);
    }
    out
}

fn setup_lexer(case: &Case) -> Box<dyn Lexer5> {
    let mut lexer = notepadrust_syntax::create_lexer(&case.language)
        .unwrap_or_else(|| panic!("no lexer {}", case.language));
    for (n, keywords) in case.keywords.iter().enumerate() {
        if !keywords.is_empty() {
            assert_eq!(
                lexer.word_list_set(n as i32, keywords.as_bytes()),
                0,
                "word list {n} rejected for {}",
                case.id
            );
        }
    }
    // Fold like a host that turns folding on; without it most folders return
    // immediately and the fold metric would time a no-op. 0 means applied,
    // -1 means already at that value; both leave folding enabled.
    let result = lexer.property_set("fold", b"1");
    assert!(
        result == 0 || result == -1,
        "fold rejected for {}: {result}",
        case.id
    );
    for (key, value) in &case.props {
        let result = lexer.property_set(key, value.as_bytes());
        assert!(
            result == 0 || result == -1,
            "property {key} rejected for {}: {result}",
            case.id
        );
    }
    lexer
}

/// Time `op` in batches and return the median nanoseconds per iteration.
/// Batches are sized for ~`target` so timer overhead stays amortised, and a
/// warm-up pass estimates the per-iteration cost first.
fn measure_median_ns(target: Duration, batches: u32, mut op: impl FnMut()) -> f64 {
    let mut warm = Duration::ZERO;
    let mut runs = 0u32;
    while warm < target / 4 && runs < 32 {
        let t = Instant::now();
        op();
        warm += t.elapsed();
        runs += 1;
    }
    let estimate_ns = warm.as_secs_f64() * 1e9 / f64::from(runs.max(1));
    let batch = ((target.as_secs_f64() * 1e9) / estimate_ns.max(1.0)).clamp(1.0, 20_000.0) as u32;

    let mut samples = Vec::with_capacity(batches as usize);
    for _ in 0..batches {
        let t = Instant::now();
        for _ in 0..batch {
            op();
        }
        samples.push(t.elapsed().as_secs_f64() * 1e9 / f64::from(batch));
    }
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    samples[samples.len() / 2]
}

struct Metrics {
    bytes: usize,
    lex_ns: f64,
    fold_ns: f64,
    window_ns: f64,
}

impl Metrics {
    fn mb_per_s(bytes: usize, ns: f64) -> f64 {
        bytes as f64 / 1.048_576e6 / (ns / 1e9)
    }

    /// The incremental window's cost as a share of the full pass (per cent).
    fn window_share(&self) -> f64 {
        100.0 * self.window_ns / self.lex_ns
    }
}

fn run_case(case: &Case, text: &[u8], quick: bool) -> Metrics {
    let (target, batches) = if quick {
        (Duration::from_micros(300), 3)
    } else {
        (Duration::from_millis(2), 5)
    };

    let mut lexer = setup_lexer(case);
    let mut doc = TestDocument::new();
    doc.set(text);
    // One full pass so line states and fold levels are populated before any
    // measurement, exactly like a document that has been open for a while.
    lexer.lex(0, doc.length(), 0, &mut doc);
    lexer.fold(0, doc.length(), 0, &mut doc);
    assert_eq!(doc.styles_text().len(), text.len(), "style byte count");

    let lex_ns = measure_median_ns(target, batches, || {
        lexer.lex(0, doc.length(), 0, &mut doc);
    });
    let fold_ns = measure_median_ns(target, batches, || {
        lexer.fold(0, doc.length(), 0, &mut doc);
    });

    // Restart lexing mid-document like a host does after an edit: from a
    // line boundary, with the style of the character before the window.
    let last_line = doc.line_from_position(doc.length());
    let window_line = last_line / 2;
    let start = doc.line_start(window_line).max(0) as usize;
    let end = (doc.line_start(window_line + WINDOW_LINES as isize)).min(doc.length());
    assert!(
        start > 0 && end as usize > start,
        "document too short for a window"
    );
    let init_style = i32::from(doc.style_at(start as isize - 1));
    let window_len = end - start as isize;
    let window_ns = measure_median_ns(target, batches, || {
        lexer.lex(start, window_len, init_style, &mut doc);
    });

    Metrics {
        bytes: text.len(),
        lex_ns,
        fold_ns,
        window_ns,
    }
}

fn thousands(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let list = args.iter().any(|a| a == "--list");
    let json = args.iter().any(|a| a == "--json");
    let quick = args.iter().any(|a| a == "--quick");
    let filter = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .cloned()
        .unwrap_or_default();

    let mut jobs: Vec<Case> = load_cases()
        .into_iter()
        .filter(|c| c.id.contains(&filter))
        .collect();
    jobs.sort_by_key(|c| (c.tile > 0, c.id.clone()));

    if list {
        for c in &jobs {
            println!("{} ({})", case_id(c), c.language);
        }
        return;
    }

    if !json {
        println!(
            "Syntax lexer benchmarks (median of batches; {})\n",
            if quick { "quick mode" } else { "full mode" }
        );
        println!(
            "{:<32} {:>9}  {:>10} {:>8}  {:>10} {:>8}  {:>10} {:>8}",
            "case", "bytes", "lex µs", "MB/s", "fold µs", "MB/s", "relex 5l", "vs full"
        );
    }

    let mut results: Vec<(String, String, Metrics)> = Vec::new();
    for case in &jobs {
        let text = if case.tile > 0 {
            tile_to(&read_corpus(&case.file), case.tile)
        } else {
            read_corpus(&case.file)
        };
        let id = case_id(case);
        let metrics = run_case(case, &text, quick);
        // A `Fold` call under 100 ns did no work: hypertext folds inline
        // during `lex`, and markdown/errorlist define no folder. Report
        // nothing rather than a bogus throughput.
        let folds = metrics.fold_ns >= 100.0;
        if json {
            let fold_ns = if folds {
                format!("{:.1}", metrics.fold_ns)
            } else {
                "null".to_string()
            };
            let fold_mbps = if folds {
                format!("{:.1}", Metrics::mb_per_s(metrics.bytes, metrics.fold_ns))
            } else {
                "null".to_string()
            };
            println!(
                "{{\"case\":\"{}\",\"lexer\":\"{}\",\"bytes\":{},\"lex_ns\":{:.1},\
                 \"lex_mbps\":{:.1},\"fold_ns\":{},\"fold_mbps\":{},\
                 \"relex_window_ns\":{:.1},\"relex_share_pct\":{:.2}}}",
                id,
                case.language,
                metrics.bytes,
                metrics.lex_ns,
                Metrics::mb_per_s(metrics.bytes, metrics.lex_ns),
                fold_ns,
                fold_mbps,
                metrics.window_ns,
                metrics.window_share()
            );
        } else {
            let fold_us = if folds {
                format!("{:>10.1}", metrics.fold_ns / 1e3)
            } else {
                format!("{:>10}", "-")
            };
            let fold_mbps = if folds {
                format!("{:>8.1}", Metrics::mb_per_s(metrics.bytes, metrics.fold_ns))
            } else {
                format!("{:>8}", "-")
            };
            println!(
                "{:<32} {:>9}  {:>10.1} {:>8.1}  {} {}  {:>10.1} {:>7.1}%",
                id,
                thousands(metrics.bytes),
                metrics.lex_ns / 1e3,
                Metrics::mb_per_s(metrics.bytes, metrics.lex_ns),
                fold_us,
                fold_mbps,
                metrics.window_ns / 1e3,
                metrics.window_share()
            );
        }
        results.push((id, case.language.to_string(), metrics));
    }

    if !json && !results.is_empty() {
        let total_bytes: u64 = results.iter().map(|(_, _, m)| m.bytes as u64).sum();
        let lex_ns: f64 = results.iter().map(|(_, _, m)| m.lex_ns).sum();
        println!(
            "\naggregate whole-document lexing: {:.1} MB/s (weighted over {} cases)",
            total_bytes as f64 / 1.048_576e6 / (lex_ns / 1e9),
            results.len()
        );
    }
}
