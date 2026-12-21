#!/usr/bin/env python3
"""Regenerate the catalogue registration, the catalogue test, and the ABI
catalogue test from the canonical ported-lexer list, keeping the exact
upstream registration order (from the reference Lexilla.cxx).

Usage: python3 tools/regen_catalogue.py
"""
import re
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
UPSTREAM = ROOT.parent / "upstream_order.txt"

# module file -> list of catalogue names it provides (in descriptor order)
MODULES = {
    "ada": ["ada"],
    "asm": ["asm"],
    "bash": ["bash"],
    "batch": ["batch"],
    "bibtex": ["bibtex"],
    "cmake": ["cmake"],
    "cobol": ["cobol"],
    "coffee": ["coffee"],
    "cpp": ["cpp", "cppnocase"],
    "css": ["css"],
    "d": ["d"],
    "diff": ["diff"],
    "erlang": ["erlang"],
    "erlang": ["erlang"],
    "forth": ["forth"],
    "gap": ["gap"],
    "gap": ["gap"],
    "haskell": ["haskell"],
    "html": ["hypertext", "phpscript", "xml"],
    "inno": ["inno"],
    "inno": ["inno"],
    "json": ["json"],
    "latex": ["latex"],
    "lisp": ["lisp"],
    "lua": ["lua"],
    "makefile": ["makefile"],
    "markdown": ["markdown"],
    "matlab": ["matlab", "octave"],
    "metapost": ["metapost"],
    "metapost": ["metapost"],
        "pascal": ["pascal"],
    "nsis": ["nsis"],
    "perl": ["perl"],
    "powershell": ["powershell"],
    "props": ["props"],
    "ps": ["ps"],
    "python": ["python"],
    "r": ["r"],
    "registry": ["registry"],
    "ruby": ["ruby"],
    "rust": ["rust"],
    "smalltalk": ["smalltalk"],
    "smalltalk": ["smalltalk"],
    "sql": ["sql"],
    "tcl": ["tcl"],
    "tex": ["tex"],
    "tex": ["tex"],
    "toml": ["toml"],
    "vb": ["vb", "vbscript"],
    "verilog": ["verilog"],
    "verilog": ["verilog"],
    "vhdl": ["vhdl"],
    "yaml": ["yaml"],
}

# upstream catalogue name -> rust module + descriptor constant
DESCRIPTOR = {
    "ada": ("ada", "LM_ADA"),
    "asm": ("asm", "LM_ASM"),
    "bash": ("bash", "LM_BASH"),
    "batch": ("batch", "LM_BATCH"),
    "cmake": ("cmake", "LM_CMAKE"),
    "COBOL": ("cobol", "LM_COBOL"),
    "coffeescript": ("coffee", "LM_COFFEE"),
    "cpp": ("cpp", "LM_CPP"),
    "cppnocase": ("cpp", "LM_CPP_NOCASE"),
    "css": ("css", "LM_CSS"),
    "d": ("d", "LM_D"),
    "diff": ("diff", "LM_DIFF"),
    "erlang": ("erlang", "LM_ERLANG"),
    "erlang": ("erlang", "LM_ERLANG"),
    "forth": ("forth", "LM_FORTH"),
    "gap": ("gap", "LM_GAP"),
    "gap": ("gap", "LM_GAP"),
    "haskell": ("haskell", "LM_HASKELL"),
    "hypertext": ("html", "LM_HYPERTEXT"),
    "inno": ("inno", "LM_INNO"),
    "inno": ("inno", "LM_INNO"),
    "json": ("json", "LM_JSON"),
    "latex": ("latex", "LM_LATEX"),
    "lisp": ("lisp", "LM_LISP"),
    "lua": ("lua", "LM_LUA"),
    "makefile": ("makefile", "LM_MAKE"),
    "markdown": ("markdown", "LM_MARKDOWN"),
    "matlab": ("matlab", "LM_MATLAB"),
    "metapost": ("metapost", "LM_METAPOST"),
    "nsis": ("nsis", "LM_NSIS"),
    "metapost": ("metapost", "LM_METAPOST"),
    "octave": ("matlab", "LM_OCTAVE"),
    "pascal": ("pascal", "LM_PASCAL"),
    "nsis": ("nsis", "LM_NSIS"),
    "perl": ("perl", "LM_PERL"),
    "phpscript": ("html", "LM_PHPSCRIPT"),
    "powershell": ("powershell", "LM_POWERSHELL"),
    "props": ("props", "LM_PROPS"),
    "ps": ("ps", "LM_PS"),
    "python": ("python", "LM_PYTHON"),
    "r": ("r", "LM_R"),
    "registry": ("registry", "LM_REGISTRY"),
    "ruby": ("ruby", "LM_RUBY"),
    "rust": ("rust", "LM_RUST"),
    
    "SML": ("sml", "LM_SML"),
    "smalltalk": ("smalltalk", "LM_SMALLTALK"),
    "SML": ("sml", "LM_SML"),
    "smalltalk": ("smalltalk", "LM_SMALLTALK"),
    "SML": ("sml", "LM_SML"),
    "sql": ("sql", "LM_SQL"),
    "tex": ("tex", "LM_TEX"),
    "tcl": ("tcl", "LM_TCL"),
    "tex": ("tex", "LM_TEX"),
    "toml": ("toml", "LM_TOML"),
    "vb": ("vb", "LM_VB"),
    "vbscript": ("vb", "LM_VBSCRIPT"),
    "verilog": ("verilog", "LM_VERILOG"),
    "verilog": ("verilog", "LM_VERILOG"),
    "vhdl": ("vhdl", "LM_VHDL"),
    "xml": ("html", "LM_XML"),
    "yaml": ("yaml", "LM_YAML"),
}


def ported_names():
    """All catalogue names whose module file exists, in exact upstream order.

    Uses the extracted catalogue_names.txt (the real `CreateLexer` names in
    `AddLexerModules` order), so names like `bib`, `COBOL` and `SML` are
    exact.
    """
    lexers_dir = ROOT / "crates" / "lexilla" / "src" / "lexers"
    existing = {p.stem for p in lexers_dir.glob("*.rs")}
    names_file = UPSTREAM.parent / "catalogue_names.txt"
    result = []
    for name in names_file.read_text().splitlines():
        name = name.strip()
        if name and name in DESCRIPTOR and DESCRIPTOR[name][0] in existing:
            result.append(name)
    return result


def catalogue_body(names):
    lines = []
    current_mod = None
    for name in names:
        mod, desc = DESCRIPTOR[name]
        if mod != current_mod:
            lines.append(f"        catalogue.add(&lexers::{mod}::{desc});")
            current_mod = mod
        else:
            # multiple descriptors from one module: keep each add
            lines.append(f"        catalogue.add(&lexers::{mod}::{desc});")
    return "\n".join(lines)


def main():
    names = ported_names()
    n = len(names)

    lib = ROOT / "crates" / "lexilla" / "src" / "lib.rs"
    s = lib.read_text()
    body = catalogue_body(names)
    s = re.sub(
        r"(CATALUE_MARKER|[ \t]*catalogue\.add\(&lexers::[a-z_]+::LM_[A-Z_]+\);\n)+",
        body + "\n",
        s,
        count=1,
    )
    # catalogue test
    test_lines = [f"        assert_eq!(cat.count(), {n});"]
    for i, name in enumerate(names):
        test_lines.append(f'        assert_eq!(cat.name({i}), "{name}");')
    s = re.sub(
        r"[ \t]*assert_eq!\(cat\.count\(\), \d+\);\n(?:        assert_eq!\(cat\.name\(\d+\), \"[A-Za-z]+\"\);\n)+",
        "\n".join(test_lines) + "\n",
        s,
        count=1,
    )
    lib.write_text(s)

    abi = ROOT / "crates" / "lexilla-cabi" / "src" / "abi_tests.rs"
    s = abi.read_text()
    s = re.sub(r"assert_eq!\(count, \d+\);", f"assert_eq!(count, {n});", s, count=1)
    abi_lines = []
    for i, name in enumerate(names):
        abi_lines.append(
            f"    unsafe {{ GetLexerName({i}, buffer.as_mut_ptr(), 64) }};\n"
            f'    assert_eq!(cstr(buffer.as_ptr()), "{name}");'
        )
    s = re.sub(
        r"unsafe \{ GetLexerName\(0, buffer\.as_mut_ptr\(\), 64\) \};\n    assert_eq!\(cstr\(buffer\.as_ptr\(\)\), \"[A-Za-z]+\"\);\n(?:    unsafe \{ GetLexerName\(\d+, buffer\.as_mut_ptr\(\), 64\) \};\n    assert_eq!\(cstr\(buffer\.as_ptr\(\)\), \"[A-Za-z]+\"\);\n)+",
        "\n".join(abi_lines) + "\n",
        s,
        count=1,
    )
    abi.write_text(s)

    print(f"catalogue regenerated: {n} lexers")


if __name__ == "__main__":
    main()
