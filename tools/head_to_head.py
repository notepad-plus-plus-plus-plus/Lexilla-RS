#!/usr/bin/env python3
"""Head-to-head performance harness: our engine vs the compiled reference.

Runs the SAME cases (benches/cases.tsv) through the compiled reference
Lexilla (tools/reference_bench.cpp) and our engine (benches/lexing.rs) on
one machine, interleaved duel by duel, and reports per-case throughput
ratios. Three modes:

    python3 tools/head_to_head.py                    # measure, print table
    python3 tools/head_to_head.py --write-docs       # + refresh docs/benchmarks.md results
    python3 tools/head_to_head.py --write-baseline   # + write the CI baseline JSON
    python3 tools/head_to_head.py --check            # CI gate: compare against the baseline

The reference sources come from the operator-provided tree at the pinned
revision (same provenance as the fixture generator); pass
--lexilla-dir/--scintilla-include to override locations. This is dev-time
tooling only: the reference never becomes a dependency of anything shipped.

Usage:
    head_to_head.py [--duels N] [--quick] [--lexilla-dir DIR]
                    [--scintilla-include DIR] [--write-docs] [--write-baseline]
                    [--check] [--baseline PATH]
"""

import json
import os
import platform
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
CASES_TSV = REPO / "crates/syntax/benches/cases.tsv"
CORPUS = REPO / "crates/syntax/tests/upstream-examples"
DOCS = REPO / "docs/benchmarks.md"
DEFAULT_BASELINE = REPO / "crates/syntax/benches/head-to-head-baseline.json"
DEFAULT_LEXILLA = Path(
    "/home/z/my-project/workspace/setup/lexilla/lexilla-master"
)
DEFAULT_SCINTILLA = Path(
    "/home/z/my-project/workspace/setup/scintilla/scintilla/include"
)
REFERENCE_BIN = REPO / "target/h2h/reference_bench"

# A case metric is a TIE when the two engines are within this band (the
# published variance discipline; see docs/benchmarks.md).
TIE_BAND = 0.10
# CI regression gate: ours may be at most this much slower *relative to the
# recorded baseline ratio* before the gate fails. Generous on purpose: the
# gate compares ratios measured on different CI runners, and its job is to
# catch algorithmic regressions (typically 2x), not noise.
GATE_TOLERANCE = 0.20

LEXLIB_SOURCES = [
    "Accessor", "CharacterCategory", "CharacterSet", "DefaultLexer", "InList",
    "LexAccessor", "LexerBase", "LexerModule", "LexerSimple", "OptionSet",
    "PropSetSimple", "StyleContext", "WordList",
]


def verdict(ours, ref):
    """Win when ours is at least 10% faster; loss when at least 10% slower."""
    ratio = ours / ref
    if ratio <= 1.0 + TIE_BAND:
        return "win" if ratio <= 1.0 - TIE_BAND else "tie"
    return "loss"


def sh(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, **kw)


def compile_reference(lexilla: Path, scintilla: Path) -> None:
    """Compile the reference timing driver (mirrors the fixture generator's
    recipe plus -O2 -DNDEBUG, matching our release build)."""
    REFERENCE_BIN.parent.mkdir(parents=True, exist_ok=True)
    lexers = sorted((lexilla / "lexers").glob("Lex*.cxx"))
    cmd = [
        "g++", "-std=c++20", "-D_CRT_SECURE_NO_WARNINGS=1", "-O2", "-DNDEBUG",
        "-I", str(lexilla / "include"),
        "-I", str(lexilla / "lexlib"),
        "-I", str(scintilla),
        "-I", str(lexilla / "test"),
        str(REPO / "tools/reference_bench.cpp"),
        *[str(p) for p in lexers],
        str(lexilla / "src/Lexilla.cxx"),
        str(lexilla / "test/TestDocument.cxx"),
        *[str(lexilla / "lexlib" / f"{n}.cxx") for n in LEXLIB_SOURCES],
        "-o", str(REFERENCE_BIN),
    ]
    print("compiling the reference driver (first run only)...", flush=True)
    result = sh(cmd, cwd=REPO)
    if result.returncode != 0:
        sys.exit("reference compile failed:\n" + result.stderr[-4000:])


def parse_args(argv):
    opts = {
        "duels": 3, "quick": False, "write_docs": False,
        "write_baseline": False, "check": False,
        "lexilla": DEFAULT_LEXILLA, "scintilla": DEFAULT_SCINTILLA,
        "baseline": DEFAULT_BASELINE,
    }
    it = iter(argv)
    for a in it:
        if a == "--duels":
            opts["duels"] = int(next(it))
        elif a == "--quick":
            opts["quick"] = True
        elif a == "--write-docs":
            opts["write_docs"] = True
        elif a == "--write-baseline":
            opts["write_baseline"] = True
        elif a == "--check":
            opts["check"] = True
        elif a == "--lexilla-dir":
            opts["lexilla"] = Path(next(it))
        elif a == "--scintilla-include":
            opts["scintilla"] = Path(next(it))
        elif a == "--baseline":
            opts["baseline"] = Path(next(it))
        else:
            sys.exit(f"unknown argument: {a}")
    return opts


def run_side(cmd) -> dict:
    """Run one side; return {case: record} for every JSON line."""
    result = sh(cmd, cwd=REPO)
    if result.returncode != 0:
        sys.exit(f"driver failed ({' '.join(cmd[:3])}...):\n{result.stderr[-3000:]}")
    out = {}
    for line in result.stdout.splitlines():
        line = line.strip()
        if line.startswith("{"):
            rec = json.loads(line)
            out[rec["case"]] = rec
    return out


def cpu_model() -> str:
    try:
        for line in Path("/proc/cpuinfo").read_text().splitlines():
            if line.startswith("model name"):
                return line.split(":", 1)[1].strip()
    except OSError:
        pass
    return platform.processor() or "unknown"


def fmt(x, nd=1):
    return f"{x:.{nd}f}"


def main() -> None:
    opts = parse_args(sys.argv[1:])
    lexilla: Path = opts["lexilla"]
    scintilla: Path = opts["scintilla"]

    if not REFERENCE_BIN.exists():
        compile_reference(lexilla, scintilla)

    quick = ["--quick"] if opts["quick"] else []
    ref_cmd = [str(REFERENCE_BIN), str(CASES_TSV), str(CORPUS), *quick]
    ours_cmd = ["cargo", "bench", "-p", "notepadrust-syntax",
                "--bench", "lexing", "--", "--json", *quick]

    # Interleaved duels: reference pass, then ours, repeat. Per case the
    # ratio of each duel is computed; the median ratio is reported, which
    # keeps machine-state drift (thermal, co-tenancy) out of the numbers.
    duels = []
    for d in range(opts["duels"]):
        t0 = time.time()
        ref = run_side(ref_cmd)
        ours = run_side(ours_cmd)
        if set(ref) != set(ours):
            sys.exit(f"duel {d}: case sets differ: {set(ref) ^ set(ours)}")
        duels.append((ref, ours))
        print(f"duel {d + 1}/{opts['duels']} done in {time.time() - t0:.1f}s",
              file=sys.stderr)

    def med(xs):
        xs = sorted(xs)
        return xs[len(xs) // 2]

    rows = []
    for case in duels[0][0]:  # the reference output order: plain by id, then tiled
        lex_r = med([d[0][case]["lex_ns"] for d in duels])
        our_r = med([d[1][case]["lex_ns"] for d in duels])
        rec_ref = duels[0][0][case]
        rec_ours = duels[0][1][case]
        fold_ref = fold_ours = None
        if rec_ref.get("fold_ns") is not None:
            fold_ref = med([d[0][case]["fold_ns"] for d in duels])
            fold_ours = med([d[1][case]["fold_ns"] for d in duels])
        relex_ref = med([d[0][case]["relex_window_ns"] for d in duels])
        relex_ours = med([d[1][case]["relex_window_ns"] for d in duels])
        rows.append({
            "case": case,
            "lexer": rec_ref["lexer"],
            "bytes": rec_ref["bytes"],
            "lex_ref_ns": lex_r, "lex_ours_ns": our_r,
            "fold_ref_ns": fold_ref, "fold_ours_ns": fold_ours,
            "relex_ref_ns": relex_ref, "relex_ours_ns": relex_ours,
        })

    # human table
    hdr = (f"{'case':<34}{'bytes':>9} | {'ours MB/s':>10} {'ref MB/s':>10} "
           f"{'lex':>6} | {'fold ours':>9} {'ref':>9} {'fold':>6} | "
           f"{'relex ours':>10} {'ref':>10} {'relex':>6}")
    print(hdr)
    print("-" * len(hdr))
    counts = {"lex": {"win": 0, "tie": 0, "loss": 0},
              "fold": {"win": 0, "tie": 0, "loss": 0},
              "relex": {"win": 0, "tie": 0, "loss": 0}}
    for r in rows:
        lex_ratio = r["lex_ours_ns"] / r["lex_ref_ns"]
        lex_v = verdict(r["lex_ours_ns"], r["lex_ref_ns"])
        counts["lex"][lex_v] += 1
        our_mb = r["bytes"] / 1.048576e6 / (r["lex_ours_ns"] / 1e9)
        ref_mb = r["bytes"] / 1.048576e6 / (r["lex_ref_ns"] / 1e9)
        if r["fold_ref_ns"] is not None:
            f_ratio = r["fold_ours_ns"] / r["fold_ref_ns"]
            f_v = verdict(r["fold_ours_ns"], r["fold_ref_ns"])
            f_ours = fmt(r["bytes"] / 1.048576e6 / (r["fold_ours_ns"] / 1e9))
            f_ref = fmt(r["bytes"] / 1.048576e6 / (r["fold_ref_ns"] / 1e9))
            counts["fold"][f_v] += 1
            f_show = (f"{f_ours:>9} {f_ref:>9} {f_v:>6}")
            f_ratio_s = f"{f_ratio:.2f}x"
        else:
            f_show = f"{'—':>9} {'—':>9} {'—':>6}"
            f_ratio_s = "—"
        rl_ratio = r["relex_ours_ns"] / r["relex_ref_ns"]
        rl_v = verdict(r["relex_ours_ns"], r["relex_ref_ns"])
        counts["relex"][rl_v] += 1
        print(
            f"{r['case']:<34}{r['bytes']:>9} | {our_mb:>10.1f} {ref_mb:>10.1f} "
            f"{lex_v:>5} | {f_show} | {fmt(r['relex_ours_ns'] / 1e3, 1):>10} "
            f"{fmt(r['relex_ref_ns'] / 1e3, 1):>10} {rl_v:>6}"
        )
        print(f"{'':>34}{'':>9}   lex {lex_ratio:.2f}x    fold {f_ratio_s}    "
              f"relex {rl_ratio:.2f}x")
    for m in ("lex", "fold", "relex"):
        c = counts[m]
        print(f"{m}: {c['win']} wins / {c['tie']} ties / {c['loss']} losses")

    if opts["write_baseline"] or opts["check"]:
        ratios = {}
        for r in rows:
            ratios[r["case"]] = {
                "lex_ours_over_ref": r["lex_ours_ns"] / r["lex_ref_ns"],
                "fold_ours_over_ref": (r["fold_ours_ns"] / r["fold_ref_ns"]
                                       if r["fold_ref_ns"] is not None else None),
                "relex_ours_over_ref": r["relex_ours_ns"] / r["relex_ref_ns"],
            }

    if opts["write_baseline"]:
        payload = {
            "note": "Head-to-head CI baseline: per-case ours/reference ns "
                    "ratios (medians of interleaved duels). Re-baselining is "
                    "a deliberate act: run tools/head_to_head.py "
                    "--write-baseline --write-docs and record the reason in "
                    "the CHANGELOG and docs/benchmarks.md.",
            "tie_band": TIE_BAND,
            "gate_tolerance": GATE_TOLERANCE,
            "ratios": ratios,
        }
        opts["baseline"].write_text(json.dumps(payload, indent=1) + "\n")
        print(f"\nbaseline written to {opts['baseline']}")

    if opts["check"]:
        if not opts["baseline"].exists():
            sys.exit(f"baseline missing: {opts['baseline']}")
        base = json.loads(opts["baseline"].read_text())
        tol = base.get("gate_tolerance", GATE_TOLERANCE)
        failures = []
        for r in rows:
            b = base["ratios"].get(r["case"])
            if b is None:
                failures.append(f"{r['case']}: not in baseline")
                continue
            for metric, ours_ns, ref_ns in (
                ("lex", r["lex_ours_ns"], r["lex_ref_ns"]),
                ("fold", r["fold_ours_ns"], r["fold_ref_ns"]),
                ("relex", r["relex_ours_ns"], r["relex_ref_ns"]),
            ):
                base_ratio = b[f"{metric}_ours_over_ref"]
                if base_ratio is None:
                    continue
                now_ratio = ours_ns / ref_ns
                if now_ratio > base_ratio * (1.0 + tol):
                    failures.append(
                        f"{r['case']} {metric}: ratio {now_ratio:.3f} exceeds "
                        f"baseline {base_ratio:.3f} by more than {tol:.0%}")
        if failures:
            sys.exit("HEAD-TO-HEAD REGRESSION:\n" + "\n".join(failures))
        print("head-to-head gate: OK (no case regressed beyond tolerance)")

    if opts["write_docs"]:
        write_docs(rows, duels, opts)


def write_docs(rows, duels, opts) -> None:
    """Refresh the generated results block of docs/benchmarks.md."""
    machine = cpu_model()
    our_rev = sh(["git", "-C", str(REPO), "rev-parse", "--short", "HEAD"]).stdout.strip()
    when = datetime.now(timezone.utc).strftime("%Y-%m-%d")
    lines = []
    lines.append(f"Last measured: {when} · ours `{our_rev}` · reference "
                 "Lexilla 5.6.0 (pinned, compiled with g++ -O2 -DNDEBUG) · "
                 f"medians of {len(duels)} interleaved duels · CPU: {machine}")
    lines.append("")
    lines.append("| case | bytes | lex ours | lex ref | lex verdict | fold ours | fold ref | fold verdict | relex ours µs | relex ref µs | relex verdict |")
    lines.append("| --- | ---: | ---: | ---: | :-: | ---: | ---: | :-: | ---: | ---: | :-: |")
    wl = tl = ll = 0
    for r in rows:
        our_mb = r["bytes"] / 1.048576e6 / (r["lex_ours_ns"] / 1e9)
        ref_mb = r["bytes"] / 1.048576e6 / (r["lex_ref_ns"] / 1e9)
        v = verdict(r["lex_ours_ns"], r["lex_ref_ns"])
        wl += v == "win"; tl += v == "tie"; ll += v == "loss"
        if r["fold_ref_ns"] is not None:
            f_ours = fmt(r["bytes"] / 1.048576e6 / (r["fold_ours_ns"] / 1e9))
            f_ref = fmt(r["bytes"] / 1.048576e6 / (r["fold_ref_ns"] / 1e9))
            f_v = verdict(r["fold_ours_ns"], r["fold_ref_ns"])
        else:
            f_ours = f_ref = "—"
            f_v = "n/a"
        rl_v = verdict(r["relex_ours_ns"], r["relex_ref_ns"])
        lines.append(
            f"| `{r['case']}` ({r['lexer']}) | {r['bytes']:,} | "
            f"{our_mb:.1f} MB/s | {ref_mb:.1f} MB/s | {v} | "
            f"{f_ours} MB/s | {f_ref} MB/s | {f_v} | "
            f"{r['relex_ours_ns'] / 1e3:.1f} | {r['relex_ref_ns'] / 1e3:.1f} | {rl_v} |")
    lines.append("")
    lines.append(f"Whole-document lexing verdicts over the 17 shared cases: "
                 f"**{wl} wins / {tl} ties / {ll} losses** (tie band ±10%). "
                 "A loss is a documented per-lexer optimization target "
                 "(Phase 6); nothing is smoothed.")
    block = "\n".join(lines)

    doc = DOCS.read_text() if DOCS.exists() else ""
    begin = "<!-- results-begin (generated by tools/head_to_head.py --write-docs; do not edit by hand) -->"
    end = "<!-- results-end -->"
    if begin not in doc:
        sys.exit(f"docs/benchmarks.md is missing its results markers")
    head, rest = doc.split(begin, 1)
    _, tail = rest.split(end, 1)
    DOCS.write_text(head + begin + "\n" + block + "\n" + end + tail)
    print(f"results block written to {DOCS}")


if __name__ == "__main__":
    main()
