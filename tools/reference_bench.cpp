// notepadrust-syntax compiled-reference benchmark driver.
//
// The reference side of the head-to-head lexer benchmark: it runs the very
// same workload manifest as the Rust bench harness
// (crates/syntax/benches/lexing.rs reading crates/syntax/benches/cases.tsv)
// against the original C++ Lexilla lexers, with the same measurement
// protocol, and prints the same one-JSON-object-per-line schema on stdout so
// the two engines can be compared line for line on the same machine.
//
// Usage:
//   reference_bench [<cases.tsv>] [<corpus-dir>] [--quick] [--case <substr>]
//
// <cases.tsv> defaults to crates/syntax/benches/cases.tsv in this repository
// and <corpus-dir> to crates/syntax/tests/upstream-examples; both defaults
// can be baked out at compile time with -DDEFAULT_CASES_TSV=... and
// -DDEFAULT_CORPUS_DIR=... . `--quick` selects the short protocol of the
// Rust harness (0.3 ms per batch, 3 batches instead of 2 ms and 5); `--case
// <substr>` keeps the cases whose raw id contains <substr> (before any `@1m`
// suffix, like the positional filter of `cargo bench`).
//
// Diagnostics go to stderr; stdout carries only result lines:
//   {"case":"cpp/AllStyles.cxx","lexer":"cpp","bytes":2072,"lex_ns":12345.6,
//    "lex_mbps":167.9,"fold_ns":23456.7,"fold_mbps":88.4,
//    "relex_window_ns":1234.5,"relex_share_pct":10.01}
// fold_ns/fold_mbps are null when a full Fold call finished under 100 ns and
// therefore did no work: hypertext computes its fold levels inline during
// Lex and markdown/errorlist define no folder at all.
//
// Build (the recipe of tools/generate_fixtures.py plus -O2 -DNDEBUG so the
// reference numbers are release numbers; the default reference locations can
// be overridden through $LEXILLA_DIR and $SCINTILLA_INCLUDE):
//
//   LEXILLA_DIR="${LEXILLA_DIR:-/home/z/my-project/workspace/setup/lexilla/lexilla-master}"
//   SCINTILLA_INCLUDE="${SCINTILLA_INCLUDE:-/home/z/my-project/workspace/setup/scintilla/scintilla/include}"
//   g++ -std=c++20 -D_CRT_SECURE_NO_WARNINGS=1 -O2 -DNDEBUG \
//     -I"$LEXILLA_DIR/include" -I"$LEXILLA_DIR/lexlib" \
//     -I"$SCINTILLA_INCLUDE" -I"$LEXILLA_DIR/test" \
//     tools/reference_bench.cpp "$LEXILLA_DIR"/lexers/Lex*.cxx \
//     "$LEXILLA_DIR/src/Lexilla.cxx" "$LEXILLA_DIR/test/TestDocument.cxx" \
//     "$LEXILLA_DIR"/lexlib/Accessor.cxx \
//     "$LEXILLA_DIR"/lexlib/CharacterCategory.cxx \
//     "$LEXILLA_DIR"/lexlib/CharacterSet.cxx \
//     "$LEXILLA_DIR"/lexlib/DefaultLexer.cxx \
//     "$LEXILLA_DIR"/lexlib/InList.cxx "$LEXILLA_DIR"/lexlib/LexAccessor.cxx \
//     "$LEXILLA_DIR"/lexlib/LexerBase.cxx "$LEXILLA_DIR"/lexlib/LexerModule.cxx \
//     "$LEXILLA_DIR"/lexlib/LexerSimple.cxx "$LEXILLA_DIR"/lexlib/OptionSet.cxx \
//     "$LEXILLA_DIR"/lexlib/PropSetSimple.cxx \
//     "$LEXILLA_DIR"/lexlib/StyleContext.cxx "$LEXILLA_DIR"/lexlib/WordList.cxx \
//     -o reference_bench

#include <algorithm>
#include <cerrno>
#include <chrono>
#include <cstdarg>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <sstream>
#include <stdexcept>
#include <string>
#include <string_view>
#include <utility>
#include <vector>

#include "ILexer.h"
#include "Lexilla.h"
#include "TestDocument.h"

#ifndef DEFAULT_CASES_TSV
#define DEFAULT_CASES_TSV \
        "/home/z/my-project/repos/Syntax/crates/syntax/benches/cases.tsv"
#endif

#ifndef DEFAULT_CORPUS_DIR
#define DEFAULT_CORPUS_DIR \
        "/home/z/my-project/repos/Syntax/crates/syntax/tests/upstream-examples"
#endif

namespace {

// Measurement protocol constants, mirroring crates/syntax/benches/lexing.rs.
// `--quick` is the CI smoke protocol; full mode is the reported one.
constexpr double kQuickTargetNs = 300e3;         // Duration::from_micros(300)
constexpr uint32_t kQuickBatches = 3;
constexpr double kFullTargetNs = 2e6;            // Duration::from_millis(2)
constexpr uint32_t kFullBatches = 5;
constexpr uint32_t kMaxWarmupRuns = 32;
constexpr double kMaxBatchIters = 20000.0;
// A Fold call under this many nanoseconds did no work (see the file header).
constexpr double kFoldDidWorkNs = 100.0;
// Lines of context re-lexed by the incremental metric (WINDOW_LINES).
constexpr Sci_Position kWindowLines = 5;

[[noreturn]] void Fail(const char *format, ...) {
        va_list args;
        va_start(args, format);
        fprintf(stderr, "reference_bench: ");
        vfprintf(stderr, format, args);
        fputc('\n', stderr);
        va_end(args);
        std::exit(1);
}

// ---------------------------------------------------------------- workloads

// One row of the shared case manifest. Fields 5..12 are the eight word-list
// slots (empty = left unset) and field 13 is the `key=value;key=value` extra
// property list applied after `fold=1`.
struct Case {
        std::string id;
        std::string language;
        std::string file;
        size_t tile = 0;        // 0 = plain; > 0 = tile to at least this many bytes
        std::string keywords[8];
        std::vector<std::pair<std::string, std::string>> props;
};

// The id a case is reported under (tiled cases get the `@1m` suffix).
std::string ReportId(const Case &job) {
        return job.tile > 0 ? job.id + "@1m" : job.id;
}

// Split with Rust's `str::split` semantics: every separator produces a
// field, so "a\t\tb" yields "a", "", "b".
std::vector<std::string> Split(const std::string &text, char separator) {
        std::vector<std::string> fields;
        size_t start = 0;
        for (;;) {
                const size_t pos = text.find(separator, start);
                if (pos == std::string::npos) {
                        fields.push_back(text.substr(start));
                        return fields;
                }
                fields.push_back(text.substr(start, pos - start));
                start = pos + 1;
        }
}

// Lines with Rust's `str::lines` semantics: split on '\n', drop one trailing
// '\r', and no trailing empty field after a final newline.
std::vector<std::string> Lines(const std::string &data) {
        std::vector<std::string> lines;
        size_t pos = 0;
        while (pos < data.size()) {
                const size_t newline = data.find('\n', pos);
                if (newline == std::string::npos) {
                        lines.push_back(data.substr(pos));
                        break;
                }
                std::string line = data.substr(pos, newline - pos);
                if (!line.empty() && line.back() == '\r') {
                        line.pop_back();
                }
                lines.push_back(std::move(line));
                pos = newline + 1;
        }
        return lines;
}

size_t ParseUsize(const std::string &text, const char *what) {
        if (text.empty() ||
                        text.find_first_not_of("0123456789") != std::string::npos) {
                Fail("%s: '%s' is not a byte count", what, text.c_str());
        }
        return std::strtoull(text.c_str(), nullptr, 10);
}

// Parse benches/cases.tsv: 13 tab-separated fields per non-comment row.
std::vector<Case> LoadCases(const std::string &path) {
        std::ifstream in(path, std::ios::in | std::ios::binary);
        if (!in) {
                Fail("cannot open case manifest %s", path.c_str());
        }
        std::ostringstream buffer;
        buffer << in.rdbuf();
        if (in.bad()) {
                Fail("cannot read case manifest %s", path.c_str());
        }
        const std::string data = buffer.str();

        std::vector<Case> cases;
        for (const std::string &line : Lines(data)) {
                if (line.empty() || line[0] == '#') {
                        continue;
                }
                const std::vector<std::string> fields = Split(line, '\t');
                if (fields.size() != 13) {
                        Fail("cases.tsv row must have 13 fields: '%s'", line.c_str());
                }
                Case job;
                job.id = fields[0];
                job.language = fields[1];
                job.file = fields[2];
                job.tile = ParseUsize(fields[3], "cases.tsv tile bytes");
                for (int n = 0; n < 8; n++) {
                        job.keywords[n] = fields[4 + n];
                }
                for (const std::string &pair : Split(fields[12], ';')) {
                        if (pair.empty()) {
                                continue;
                        }
                        const size_t equals = pair.find('=');
                        if (equals == std::string::npos) {
                                Fail("cases.tsv prop must be key=value: '%s'", pair.c_str());
                        }
                        job.props.emplace_back(pair.substr(0, equals),
                                pair.substr(equals + 1));
                }
                cases.push_back(std::move(job));
        }
        return cases;
}

// Read a corpus document and strip a leading UTF-8 BOM, exactly like
// read_corpus() in the Rust harness.
bool ReadCorpus(const std::string &corpusDir, const std::string &file,
                std::string *text) {
        const std::string path = corpusDir + "/" + file;
        std::ifstream in(path, std::ios::in | std::ios::binary);
        if (!in) {
                return false;
        }
        std::ostringstream buffer;
        buffer << in.rdbuf();
        if (in.bad()) {
                return false;
        }
        *text = buffer.str();
        static const char kBom[] = "\xEF\xBB\xBF";
        if (text->size() >= 3 && std::memcmp(text->data(), kBom, 3) == 0) {
                text->erase(0, 3);
        }
        return true;
}

// Repeat `text` on line boundaries until at least `target` bytes, exactly
// like tile_to() in the Rust harness: insert '\n' between repeats whenever
// the accumulated text does not already end with one.
void TileTo(std::string *text, size_t target) {
        std::string out;
        out.reserve(target + text->size() + 1);
        while (out.size() < target) {
                if (!out.empty() && out.back() != '\n') {
                        out.push_back('\n');
                }
                out.append(*text);
        }
        *text = std::move(out);
}

// -------------------------------------------------------------- doc host

// The clamped document host of tools/reference_dump.cpp: out-of-range
// fold-level reads and writes fall back to the base fold level (0x400),
// where the reference TestDocument would throw std::out_of_range and abort
// the harness (upstream lexers exercise these paths, e.g. the COBOL folder
// writes the level of `lineCurrent - 1` at the first line). The
// LineFromPosition/LineStart semantics are inherited from the reference
// TestDocument, which the Rust TestDocument ports field for field.
// The SetStyleFor/SetStyles overrides count the style bytes written so the
// harness can assert that a full pass styles every document byte; they add
// one counter increment to the existing virtual write path.
class BenchDocument : public TestDocument {
public:
        int SCI_METHOD GetLevel(Sci_Position line) const override {
                try {
                        return TestDocument::GetLevel(line);
                } catch (const std::out_of_range &) {
                        return 0x400;
                }
        }
        int SCI_METHOD SetLevel(Sci_Position line, int level) override {
                try {
                        return TestDocument::SetLevel(line, level);
                } catch (const std::out_of_range &) {
                        return 0x400;
                }
        }
        bool SCI_METHOD SetStyleFor(Sci_Position length, char style) override {
                const bool result = TestDocument::SetStyleFor(length, style);
                if (result) {
                        styledBytes += length;
                }
                return result;
        }
        bool SCI_METHOD SetStyles(Sci_Position length, const char *styles) override {
                const bool result = TestDocument::SetStyles(length, styles);
                if (result) {
                        styledBytes += length;
                }
                return result;
        }
        void ResetStyledBytes() noexcept {
                styledBytes = 0;
        }
        Sci_Position StyledBytes() const noexcept {
                return styledBytes;
        }
private:
        Sci_Position styledBytes = 0;
};

// -------------------------------------------------------------- measuring

double NowNs() {
        return std::chrono::duration<double, std::nano>(
                std::chrono::steady_clock::now().time_since_epoch()).count();
}

// Median nanoseconds per iteration of `op`, timing it in batches that are
// sized to take about `targetNs` so timer overhead stays amortised. A
// warm-up loop estimates the per-iteration cost first. This is
// measure_median_ns() in crates/syntax/benches/lexing.rs, step for step:
// warm up until a quarter of the target has elapsed (at most 32 single
// iterations), derive the batch size from the estimate, then time `batches`
// batches and report the median sample.
template <class Op>
double MeasureMedianNs(double targetNs, uint32_t batches, Op op) {
        double warm = 0.0;
        uint32_t runs = 0;
        while (warm < targetNs / 4.0 && runs < kMaxWarmupRuns) {
                const double started = NowNs();
                op();
                warm += NowNs() - started;
                runs++;
        }
        const double estimateNs = warm / std::max<uint32_t>(runs, 1);
        const double batchEstimate =
                std::min(std::max(targetNs / std::max(estimateNs, 1.0), 1.0),
                        kMaxBatchIters);
        const uint32_t batch = static_cast<uint32_t>(batchEstimate);

        std::vector<double> samples;
        samples.reserve(batches);
        for (uint32_t b = 0; b < batches; b++) {
                const double started = NowNs();
                for (uint32_t i = 0; i < batch; i++) {
                        op();
                }
                samples.push_back((NowNs() - started) / batch);
        }
        std::sort(samples.begin(), samples.end());
        return samples[samples.size() / 2];
}

// ------------------------------------------------------------ running

struct Metrics {
        size_t bytes = 0;
        double lexNs = 0.0;
        double foldNs = 0.0;
        double windowNs = 0.0;
};

// Throughput in MiB per second (bytes / 1048576 / seconds).
double MbPerS(size_t bytes, double ns) {
        return static_cast<double>(bytes) / 1048576.0 / (ns / 1e9);
}

// Runs one case end to end: sets the lexer up like a host that turns folding
// on, loads the (optionally tiled) document, performs one full warm-up pass,
// then measures whole-document lex, whole-document fold and the re-lex of a
// five-line window mid-document. Returns false when the case is skipped
// because the document is too short for a window.
bool RunCase(const Case &job, const std::string &text, bool quick,
                Metrics *metrics) {
        const double targetNs = quick ? kQuickTargetNs : kFullTargetNs;
        const uint32_t batches = quick ? kQuickBatches : kFullBatches;

        Scintilla::ILexer5 *plexer = CreateLexer(job.language.c_str());
        if (!plexer) {
                Fail("no lexer '%s' (case %s)", job.language.c_str(), job.id.c_str());
        }
        for (int n = 0; n < 8; n++) {
                if (job.keywords[n].empty()) {
                        continue;
                }
                const Sci_Position result =
                        plexer->WordListSet(n, job.keywords[n].c_str());
                if (result != 0) {
                        Fail("word list %d rejected for %s: %lld", n, job.id.c_str(),
                                static_cast<long long>(result));
                }
        }
        // Fold like a host that turns folding on; without it most folders return
        // immediately and the fold metric would time a no-op. 0 means applied,
        // -1 means already at that value; both leave folding enabled.
        Sci_Position result = plexer->PropertySet("fold", "1");
        if (result != 0 && result != -1) {
                Fail("fold rejected for %s: %lld", job.id.c_str(),
                        static_cast<long long>(result));
        }
        for (const auto &prop : job.props) {
                result = plexer->PropertySet(prop.first.c_str(), prop.second.c_str());
                if (result != 0 && result != -1) {
                        Fail("property %s rejected for %s: %lld", prop.first.c_str(),
                                job.id.c_str(), static_cast<long long>(result));
                }
        }

        BenchDocument doc;
        doc.Set(std::string_view(text));
        const Sci_Position length = doc.Length();
        // One full pass so line states and fold levels are populated before any
        // measurement, exactly like a document that has been open for a while.
        doc.ResetStyledBytes();
        plexer->Lex(0, length, 0, &doc);
        plexer->Fold(0, length, 0, &doc);
        if (doc.StyledBytes() != length) {
                Fail("%s: full pass wrote %lld style bytes for %lld document bytes",
                        ReportId(job).c_str(), static_cast<long long>(doc.StyledBytes()),
                        static_cast<long long>(length));
        }

        // lex whole: the cost of a full re-colourise.
        metrics->bytes = text.size();
        metrics->lexNs = MeasureMedianNs(targetNs, batches,
                [plexer, length, &doc]() {
                        plexer->Lex(0, length, 0, &doc);
                });
        // fold whole: with folding enabled, like a host that shows fold levels.
        metrics->foldNs = MeasureMedianNs(targetNs, batches,
                [plexer, length, &doc]() {
                        plexer->Fold(0, length, 0, &doc);
                });

        // relex 5 lines: restart lexing mid-document like a host after an edit,
        // from a line boundary with the style of the character before it.
        const Sci_Position lastLine = doc.LineFromPosition(length);
        const Sci_Position windowLine = lastLine / 2;
        const Sci_Position start =
                std::max<Sci_Position>(0, doc.LineStart(windowLine));
        const Sci_Position end =
                std::min(doc.LineStart(windowLine + kWindowLines), length);
        if (!(start > 0 && end > start)) {
                fprintf(stderr, "reference_bench: %s: document too short for a "
                        "re-lex window\n", ReportId(job).c_str());
                plexer->Release();
                return false;
        }
        const int initStyle =
                static_cast<unsigned char>(doc.StyleAt(start - 1));
        const Sci_Position windowLength = end - start;
        metrics->windowNs = MeasureMedianNs(targetNs, batches,
                [plexer, start, windowLength, initStyle, &doc]() {
                        plexer->Lex(static_cast<Sci_PositionU>(start), windowLength,
                                initStyle, &doc);
                });

        plexer->Release();
        return true;
}

void PrintResult(const Case &job, const Metrics &metrics) {
        // A Fold call under 100 ns did no work: hypertext folds inline during
        // Lex, and markdown/errorlist define no folder. Report nothing rather
        // than a bogus throughput.
        const bool folds = metrics.foldNs >= kFoldDidWorkNs;
        printf("{\"case\":\"%s\",\"lexer\":\"%s\",\"bytes\":%llu,"
                "\"lex_ns\":%.1f,\"lex_mbps\":%.1f,\"fold_ns\":",
                ReportId(job).c_str(), job.language.c_str(),
                static_cast<unsigned long long>(metrics.bytes), metrics.lexNs,
                MbPerS(metrics.bytes, metrics.lexNs));
        if (folds) {
                printf("%.1f,\"fold_mbps\":%.1f", metrics.foldNs,
                        MbPerS(metrics.bytes, metrics.foldNs));
        } else {
                printf("null,\"fold_mbps\":null");
        }
        // The window's cost as a share of the full pass, per cent.
        printf(",\"relex_window_ns\":%.1f,\"relex_share_pct\":%.2f}\n",
                metrics.windowNs, 100.0 * metrics.windowNs / metrics.lexNs);
        fflush(stdout);
}

} // namespace

int main(int argc, char *argv[]) {
        std::string casesPath = DEFAULT_CASES_TSV;
        std::string corpusDir = DEFAULT_CORPUS_DIR;
        bool quick = false;
        std::string filter;

        std::vector<std::string> positional;
        for (int i = 1; i < argc; i++) {
                const std::string arg = argv[i];
                if (arg == "--quick") {
                        quick = true;
                } else if (arg == "--case") {
                        if (i + 1 >= argc) {
                                fprintf(stderr, "reference_bench: --case needs a substring\n");
                                return 2;
                        }
                        filter = argv[++i];
                } else if (arg.rfind("--case=", 0) == 0) {
                        filter = arg.substr(7);
                } else if (arg.size() >= 2 && arg[0] == '-' && arg[1] == '-') {
                        fprintf(stderr, "reference_bench: unknown option '%s'\n",
                                arg.c_str());
                        fprintf(stderr, "usage: reference_bench [<cases.tsv>] "
                                "[<corpus-dir>] [--quick] [--case <substr>]\n");
                        return 2;
                } else {
                        positional.push_back(arg);
                }
        }
        if (positional.size() >= 1) {
                casesPath = positional[0];
        }
        if (positional.size() >= 2) {
                corpusDir = positional[1];
        }
        if (positional.size() > 2) {
                fprintf(stderr, "reference_bench: too many positional arguments "
                        "(expected <cases.tsv> and <corpus-dir>)\n");
                return 2;
        }

        // Non-tiled cases first, then tiled, each group by id ascending -- the
        // same order as `jobs.sort_by_key(|c| (c.tile > 0, c.id.clone()))`.
        std::vector<Case> jobs;
        for (const Case &job : LoadCases(casesPath)) {
                if (job.id.find(filter) != std::string::npos) {
                        jobs.push_back(job);
                }
        }
        std::stable_sort(jobs.begin(), jobs.end(), [](const Case &a, const Case &b) {
                if ((a.tile > 0) != (b.tile > 0)) {
                        return a.tile == 0;
                }
                return a.id < b.id;
        });
        if (jobs.empty()) {
                fprintf(stderr, "reference_bench: no cases%s\n",
                        filter.empty() ? "" : " match the --case filter");
                return 1;
        }

        for (const Case &job : jobs) {
                std::string text;
                if (!ReadCorpus(corpusDir, job.file, &text)) {
                        Fail("read corpus document %s/%s: %s", corpusDir.c_str(),
                                job.file.c_str(), std::strerror(errno));
                }
                if (job.tile > 0) {
                        TileTo(&text, job.tile);
                }
                Metrics metrics;
                try {
                        if (!RunCase(job, text, quick, &metrics)) {
                                continue;       // too short for a window; reported on stderr
                        }
                } catch (const std::exception &e) {
                        Fail("%s: %s", ReportId(job).c_str(), e.what());
                }
                PrintResult(job, metrics);
        }
        return 0;
}
