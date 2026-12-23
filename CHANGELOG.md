# Changelog

All notable changes to this project are documented here. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); the
versioning scheme is [Semantic Versioning](https://semver.org/).

## [0.3.0] — 2026-12-23

Phases 2, 3 and the Phase 4 machinery of the mastery roadmap.

### Phase 2 — the measured head-to-head (roadmap gap #5)

- `benches/cases.tsv`: the single shared workload manifest (13 corpus
  cases + 4 tiled) for both engines.
- `tools/reference_bench.cpp`: the compiled-reference timing driver,
  same cases, same protocol as `benches/lexing.rs` (median-of-batches,
  warm-up sizing, BOM/tiling rules, incremental 5-line window).
- `tools/head_to_head.py`: interleaved-duel harness; publishes
  `docs/benchmarks.md` and the CI gate baseline
  (`benches/head-to-head-baseline.json`), `--check` gates on per-case
  ours/reference ratios with a 20% tolerance.
- `docs/benchmarks.md`: methodology, machine disclosure, variance
  discipline and the first measured table. Honest result: 0 wins /
  3 ties / 14 losses on whole-file lexing — every loss is a named
  Phase-6 optimization target.

### Phase 3 — refined mode (roadmap gaps #6, #12)

- `create_lexer_refined` + `refined::RefinedLexer`: opt-in refined
  mode, never the default, not exposed through the frozen C ABI.
- Divergences (each dual-tested in `tests/refined.rs`, classic pinned
  by the fixture/corpus/metadata suites): cpp digit separator also
  recognises `_` at the default (upstream issue #401, Go); cpp
  inactive/sub-styles named and described (the reference's own TODO);
  strict property diagnostics; every verified capacity clamp removed
  (tcmd 16,384/260, au3, plm 1024, progress 1000, tex, raku, vhdl,
  tcl, rebol, scriptol, sas, tads3, visualprolog, zig, ruby heredoc,
  erlang cur[100] — see the ledger).
- `docs/compatibility.md`: the divergence ledger, 19 rows + audit
  notes.
- Classic parity fix, fixture-pinned: erlang's `char cur[100]`
  truncation restored byte-exactly (new
  `erlang_capacity_clamp_cur100` differential fixture, both the atom
  and the doc-comment paths; the doc segment restarts *at* the `@`).

### Phase 4 — the property engine (machinery + first findings)

- `tests/property_engine.rs`: deterministic seeded campaign over all
  139 lexers (byte soup, language soup, EOF-edge truncations, CRLF
  twins) with the no-panic/hang watchdog, byte-determinism,
  whole-vs-per-line restart, sliding-window and CR/LF invariants.
- `tools/probe_per_line.cxx`, `tools/probe_window.cxx`,
  `tools/classify_crlf.py`, `tools/reference_stability_survey.py`:
  the reference-verification probes behind every exemption decision.
- Found and fixed during the first campaign: two host panics
  (partial-UTF-8 reads, lone-CR line-state desync — both
  never-reproduce clamps in `test_support`), the cpp task-marker
  EOF runaway (the reference hangs identically; we bound it), and an
  over-strict `debug_assert` in `LexAccessor::colour_to` (assert-off
  parity, edifact).
- Found and pinned (all probe-verified against the compiled
  reference): 7 port-bug restart instabilities (coffeescript, DMIS,
  ecl, eiffelkw, escript, f77, fortran), 3 hangs (dart window re-lex,
  diff CRLF twin, escseq whole-file) — each with a repro; 60+
  reference-verified stability exemptions documenting the reference's
  own measured instability surface (36+ lexers style `\r`\`\n`
  pairs differently, 34+ are restart-unstable on adversarial input).
  The campaign test ships `#[ignore]`d (CONVERGENCE IN PROGRESS) until
  the remaining catalogue findings are classified — the machinery,
  probes and findings ledger are all in place.

## [0.2.0] — 2026-12-23

Roadmap Phase 0 (hygiene and baselines) and Phase 1 (catalogue
completion) from `docs/roadmap-strongest.md`, landed together.

### Added

- **`bib` (BibTeX) lexer** — the catalogue is complete: 139 of 139
  upstream names. First-party port of the reference's documented
  behaviour with two upstream defects fixed rather than reproduced:
  the value-scan `IsAlphaNumeric` self-recursion (the compiled
  reference segfaults on every `name = value` line, so the lexer has
  never been verifiable by upstream's own harness) and the fold-level
  read/write one line past the document end. The `%`-comment close
  also happens at `\r` so CRLF line-ending pairs style consistently.
  Evidence: a first-party corpus in the upstream `TestLexers` format
  (`tests/upstream-examples/bib/`, three documents, hand-verified
  expected outputs — value-free documents are byte-verified against
  the compiled reference through the clamped harness), unit tests,
  and metadata conformance (`bib` row included).
- **PropertyNames parity layer** — `tests/property_names.txt` golden
  dumped from the compiled C++ reference via
  `tools/property_names_dump.cpp`, checked order-exact for all 139
  lexers (`tests/property_names.rs`). Empirical result: the ports
  were already conformant; the suspected ordering divergence was
  unverified, and the earlier plan to "sort the names" would have
  created one. The surface is now pinned.
- **Byte-integrity canary** — `tests/SHA256SUMS` over all 1,879
  byte-exact test inputs (fixtures, corpus, metadata snapshot,
  goldens), generated by `tools/gen_integrity_manifest.py` and
  verified by `tests/integrity.rs` together with a
  `.gitattributes`-pattern path-rot guard and
  fixtures/manifest coherence.
- `cppnocase` differential fixture (the case-insensitive C++
  variant previously had no dedicated coverage): 555 fixture
  documents total.
- `regen_catalogue.py` is now self-contained: the full 139-module
  upstream registration table is embedded (extracted from the
  reference `Lexilla.cxx` + per-lexer module definitions), duplicate
  keys and stale module names are gone, and the tool doubles as a
  porting checklist (it refuses to run when a table row has no
  module file). Regeneration also purges stale catalogue-name
  assertion runs left by earlier regenerations.
- Verilog sub-style surface pin test: the reference's surface is
  vestigial (`GetSubStyleBases()` empty, every allocation refused,
  verified by probe), and the port's default behaviour is exactly
  that; `lexers/verilog.rs` now asserts it stays that way.

### Fixed

- `.gitattributes` binary guards pointed at the pre-rename
  `crates/lexilla` paths and protected nothing; they now guard
  `crates/syntax/tests/` (and the canary proves it).
- `tools/generate_fixtures.py` wrote fixtures to the dead
  `crates/lexilla` path; regeneration would have silently landed
  nowhere. Now writes to `crates/syntax/tests/fixtures/`.
- `tools/reference_dump.cpp` self-identified with the stale
  "Lexilla-RS" project name.
- The C++ host round-trip expected a hardcoded 138-entry catalogue;
  now 139.
- Documentation truth-pass: README fixture/corpus/catalogue counts
  (555 fixtures / 139 names / 231 corpus documents), the stale
  22-name catalogue list in `lib.rs`, the broken
  `crate::lexer::Lexer5` doc link in `constants.rs`, the
  nonexistent `tests/word_list.rs` pointer, and the
  `lvRelease5`/`dvRelease4` verification note in the C ABI docs.

### Changed

- Version 0.1.0 → 0.2.0.

### Reconciled follow-up (same release)

Two parallel Phase 0/1 landings existed for a few hours (this branch and
an out-of-tree batch); this commit reconciles them onto one tree,
keeping each landing's strongest artefact:

- **First-party corpus expanded and asserted**: 13 documents in
  `tests/firstparty-examples/bib/` (every entry form, the three
  documented value shapes, quote/brace nesting incl. the inner-quote
  case, `@string`, parens, comments incl. the escaped `%`/`@`, the
  empty and no-trailing-newline shapes) with the per-document
  hand-derivation recorded in `VERIFICATION.md`; two corners are
  byte-verified against the compiled reference on a clamped host
  (empty document → level `0x1400`; plain documents → base levels +
  white-flagged implicit line). `tests/firstparty.rs` asserts the
  catalogue/metadata identity, byte-exact whole-document output,
  per-line restart convergence and CRLF/LF equivalence — and the
  crash-input representative. The shipped `bibtex.rs` passes all of
  it unchanged.
- **Verilog `PrimaryStyleFromStyle` fixed**: the reference masks the
  `activeFlag` (0x40) off *any* style; the port returned styles
  unchanged. Now masked like the reference, and the probe test
  extends to the full measured sub-style surface (distance 0x40,
  unallocated `StyleFromSubStyle` echoing).
- **Metadata property comparison made order-exact** (the snapshot's
  own order == `PropertyNames()` definition order); complements the
  whole-catalogue `property_names` golden with per-lexer, per-property
  types and descriptions.
- **Edit property gap closed** (coordinated): Edit 0.2.0 (`3ac52fd`)
  adds `LexerInstance::property_set`/`property_get` (upstream
  `ILexer5::PropertySet`/`PropertyGet` semantics; `LexState`
  forwarders; `SCI_SETPROPERTY` marks the document modified from the
  reported first-modification position; `SCI_GETPROPERTY`/`INT`
  consult the instance first). The `edit` adapter surfaces the pair
  (the workspace pins `3ac52fd`) and the integration tests prove the
  values take effect end to end.
- **`cppnocase` fixtures**: three more direct pairs (basic,
  mixed-case keyword lists, folding) — 558 total, all pre-existing
  pairs regenerated byte-identical through the compiled reference.
- The byte-integrity canary now covers the first-party corpus (its
  documentation files excluded), and CI additionally verifies the
  `.gitattributes` binary guards *resolve* in effect via
  `git check-attr` on a fresh checkout.

## [0.1.0] — 2026-12-22

Initial release: the full reference catalogue minus `bib` (138 of 139
names), byte-exact against the compiled C++ reference over 554
differential fixture documents, the vendored 231-document upstream
corpus (three run modes), metadata conformance, an independent C++
host round trip on the C ABI (Linux and Windows CI), and the
17-case benchmark suite with per-merge artifacts.
