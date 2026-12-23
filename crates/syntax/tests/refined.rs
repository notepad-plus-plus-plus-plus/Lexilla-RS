//! Dual tests for refined mode — the enforcement arm of
//! `docs/compatibility.md`: every refined divergence is asserted in BOTH
//! modes on the same input, so classic behaviour can never silently drift
//! toward the refined one (or away from the reference).
//!
//! Classic mode is the compatibility contract: its assertions here mirror
//! the pinned reference behaviour, which the differential, corpus and
//! metadata suites additionally prove byte-for-byte. Refined mode asserts
//! the documented improvement.

use notepadrust_syntax::constants::*;
use notepadrust_syntax::document::Document;
use notepadrust_syntax::lexer_module::Lexer5;
use notepadrust_syntax::test_support::TestDocument;

/// The cpp lexer's documented inactive-style distance (`+64`,
/// `DistanceToSecondaryStyles`).
const INACTIVE_DISTANCE: i32 = 64;

/// Lex `text` with `name` in the given mode, applying `keywords` (slot,
/// words) and `fold=1` first, returning the style bytes.
fn styled(name: &str, refined: bool, keywords: &[(i32, &[u8])], text: &[u8]) -> Vec<u8> {
    let mut lexer = make(name, refined);
    for (slot, words) in keywords {
        assert!(
            lexer.word_list_set(*slot, words) == 0,
            "word list {slot} rejected for {name}"
        );
    }
    assert!(lexer.property_set("fold", b"1") == 0 || lexer.property_set("fold", b"1") == -1);
    let mut doc = TestDocument::new();
    doc.set(text);
    lexer.lex(0, doc.length(), 0, &mut doc);
    doc.styles_text().to_vec()
}

/// A configured lexer instance in the given mode.
fn make(name: &str, refined: bool) -> Box<dyn Lexer5> {
    if refined {
        let mut r = notepadrust_syntax::create_lexer_refined(name)
            .unwrap_or_else(|| panic!("no lexer {name}"));
        r.property_set("fold", b"1");
        Box::new(r)
    } else {
        notepadrust_syntax::create_lexer(name).unwrap_or_else(|| panic!("no lexer {name}"))
    }
}

// ---------------------------------------------------------------------------
// cpp: the digit-separator default that is wrong for Go (issue #401)
// ---------------------------------------------------------------------------

#[test]
fn cpp_digit_separator_go_issue_401() {
    // `1_000` — valid Go (a plain number), invalid C++ (where `'` is the
    // separator and `_` starts a user-defined literal). The reference's
    // default styles it as a user literal; refined mode styles it as a
    // number, and valid C++ is unaffected.
    let text = b"x = 1_000;";
    let classic = styled("cpp", false, &[], text);
    let refined = styled("cpp", true, &[], text);
    for (classic_style, refined_style) in classic[4..9].iter().zip(&refined[4..9]) {
        assert_eq!(
            *classic_style, SCE_C_USERLITERAL as u8,
            "classic styles the invalid-C++ construct as a user literal (reference parity)"
        );
        assert_eq!(
            *refined_style, SCE_C_NUMBER as u8,
            "refined styles the valid-Go construct as a number"
        );
    }
    // The classic `'` separator keeps working in both modes.
    let quote_text = b"x = 1'000;";
    for mode in [false, true] {
        let styles = styled("cpp", mode, &[], quote_text);
        for style in &styles[4..9] {
            assert_eq!(*style, SCE_C_NUMBER as u8, "mode {mode}");
        }
    }
}

#[test]
fn cpp_digit_separator_explicit_value_wins() {
    // An explicit `lexer.cpp.digit.separator=_` is honoured in BOTH modes
    // (it is the upstream-provided mechanism); refined mode adds nothing
    // on top of an explicit configuration.
    for mode in [false, true] {
        let mut lexer = make("cpp", mode);
        assert_eq!(lexer.property_set("lexer.cpp.digit.separator", b"_"), 0);
        let mut doc = TestDocument::new();
        doc.set(b"x = 1_000;");
        lexer.lex(0, doc.length(), 0, &mut doc);
        for pos in 4..9 {
            assert_eq!(
                doc.style_at(pos as isize) as i32,
                SCE_C_NUMBER,
                "explicit `_` separator, mode {mode}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// cpp: named inactive and sub-styles (the reference's own
// `TODO: inactive and substyles`)
// ---------------------------------------------------------------------------

#[test]
fn cpp_inactive_and_substyles_are_named_in_refined_mode() {
    let mut classic = make("cpp", false);
    let mut refined = make("cpp", true);

    let identifier = SCE_C_IDENTIFIER;
    let first = refined.allocate_sub_styles(identifier, 2);
    assert!(first > 0, "sub-style allocation");
    assert_eq!(classic.allocate_sub_styles(identifier, 2), first);
    let sub1 = first;
    let inactive_identifier = identifier + INACTIVE_DISTANCE;
    let inactive_sub1 = sub1 + INACTIVE_DISTANCE;

    let identifier_name = classic.name_of_style(identifier);
    assert!(!identifier_name.is_empty());

    // Classic parity: the reference leaves exactly these unnamed.
    for style in [sub1, inactive_identifier, inactive_sub1] {
        assert_eq!(
            classic.name_of_style(style),
            "",
            "classic mirrors the reference's TODO"
        );
        assert_eq!(classic.description_of_style(style), "");
    }
    // Refined: names and descriptions, mirroring `tags_of_style`'s
    // structure (which the reference implements fully).
    assert_eq!(refined.name_of_style(sub1), format!("{identifier_name} 1"));
    assert_eq!(
        refined.name_of_style(inactive_identifier),
        format!("inactive {identifier_name}")
    );
    assert_eq!(
        refined.name_of_style(inactive_sub1),
        format!("inactive {identifier_name} 1")
    );
    let sub1_description = refined.description_of_style(sub1);
    assert!(sub1_description.contains("sub-style 1"));
    assert!(
        refined
            .description_of_style(inactive_identifier)
            .contains("inactive region")
    );
}

// ---------------------------------------------------------------------------
// erlang: the `char cur[100]` keyword-classification capacity
// ---------------------------------------------------------------------------

#[test]
fn erlang_cur100_capacity() {
    // A 99-byte keyword and a 104-byte atom whose first 99 bytes are that
    // keyword: the reference truncates classification at 99 bytes and
    // styles the whole atom as a keyword (pinned by the
    // `erlang_capacity_clamp_cur100` differential fixture against the
    // compiled reference); refined mode classifies the whole atom.
    let keyword: &[u8] = b"case";
    let long_word: Vec<u8> = keyword
        .iter()
        .copied()
        .chain(std::iter::repeat_n(b'a', 95))
        .collect();
    let long_atom: Vec<u8> = long_word
        .iter()
        .copied()
        .chain(b"tail".iter().copied())
        .collect();
    assert_eq!(long_word.len(), 99);

    let mut text: Vec<u8> = long_atom.clone();
    text.push(b'\n');
    let expected_kw: Vec<u8> =
        std::iter::repeat_n(SCE_ERLANG_KEYWORD as u8, long_atom.len()).collect();

    let classic = styled("erlang", false, &[(0, &long_word)], &text);
    let refined = styled("erlang", true, &[(0, &long_word)], &text);
    assert_eq!(
        &classic[..long_atom.len()],
        &expected_kw[..],
        "classic truncates classification at 99 bytes (reference parity)"
    );
    assert_ne!(
        &refined[..long_atom.len()],
        &expected_kw[..],
        "refined classifies the whole atom"
    );
    assert_eq!(
        &refined[..long_atom.len()],
        &std::iter::repeat_n(SCE_ERLANG_ATOM as u8, long_atom.len()).collect::<Vec<u8>>()[..]
    );

    // Words that fit inside the buffer behave identically in both modes.
    let short = styled("erlang", false, &[(0, b"case")], b"case 1.\n");
    let short_refined = styled("erlang", true, &[(0, b"case")], b"case 1.\n");
    assert_eq!(short, short_refined);
    assert_eq!(short[..4], [SCE_ERLANG_KEYWORD as u8; 4]);
}

#[test]
fn erlang_doc_comment_cur100_capacity() {
    // The doc-comment classification path reads through the same
    // `char cur[100]` buffer in the reference, and its segment restarts
    // AT the `@` (not after it), so the 99-byte truncated token is
    // "@" + 98 tag bytes — exactly the slot-4 list word below. The
    // `erlang_capacity_clamp_cur100` differential fixture pins this
    // against the compiled reference.
    let doc_word: Vec<u8> = b"@".to_vec().into_iter().chain([b'd'; 98]).collect();
    let mut text: Vec<u8> = b"%% @".to_vec();
    text.extend_from_slice(&[b'd'; 120]);
    text.push(b'\n');

    let classic = styled("erlang", false, &[(4, &doc_word)], &text);
    let refined = styled("erlang", true, &[(4, &doc_word)], &text);
    // Positions 4..124 are the 120 tag bytes (`%% @` itself is 4 bytes).
    assert_eq!(
        classic[4..124],
        [SCE_ERLANG_COMMENT_DOC as u8; 120],
        "classic truncates the doc token at 99 bytes and matches (reference parity)"
    );
    assert_ne!(
        refined[4..124],
        [SCE_ERLANG_COMMENT_DOC as u8; 120],
        "refined classifies the whole (unmatched) tag"
    );
}

// ---------------------------------------------------------------------------
// tcmd: the `char lineBuffer[16384]` and `char wordBuffer[260]` clamps
// ---------------------------------------------------------------------------

#[test]
fn tcmd_line_buffer_capacity() {
    // A single-line document whose second `echo` starts beyond the
    // reference's 16,383-byte line-buffer chunk: the clamp makes classic
    // mode re-start line colourising at byte 16,383 (a fresh
    // `continue_processing`), so the trailing `echo` is a keyword there —
    // while refined mode reads the whole line, where the first `echo`
    // already switched keyword checking off.
    let mut text: Vec<u8> = b"echo".to_vec();
    text.extend(std::iter::repeat_n(b' ', 16_383 - 4));
    text.extend_from_slice(b"echo\n");
    assert_eq!(text.len(), 16_388);
    // The second `echo` occupies exactly [16,383 .. 16,387) — the first
    // byte past the reference's 16,383-byte line-buffer chunk.
    let tail = 16_383;

    let classic = styled("tcmd", false, &[(0, b"echo")], &text);
    let refined = styled("tcmd", true, &[(0, b"echo")], &text);
    // Below the clamp boundary both modes agree (leading `echo` keyword).
    assert_eq!(&classic[..4], &[SCE_TCMD_WORD as u8; 4]);
    assert_eq!(&refined[..4], &[SCE_TCMD_WORD as u8; 4]);
    // Classic styles the post-clamp `echo` as a keyword (reference parity);
    // refined styles it as default text.
    assert_eq!(
        &classic[tail..tail + 4],
        &[SCE_TCMD_WORD as u8; 4],
        "classic restarts keyword checking at the line-buffer clamp"
    );
    assert_eq!(
        &refined[tail..tail + 4],
        &[SCE_TCMD_DEFAULT as u8; 4],
        "refined lexes the whole line as one command"
    );
}

#[test]
fn tcmd_word_buffer_capacity() {
    // A 302-byte `%VAR...%` environment variable: the reference's
    // `char wordBuffer[260]` truncates the word at 259 bytes, so classic
    // mode styles only the 259-byte prefix as an environment variable and
    // re-classifies the remainder as default text; refined mode styles
    // the whole variable.
    let mut word: Vec<u8> = vec![b'%'];
    word.extend(std::iter::repeat_n(b'x', 300));
    word.push(b'%');
    let mut text = word.clone();
    text.push(b'\n');
    assert_eq!(word.len(), 302);

    let classic = styled("tcmd", false, &[], &text);
    let refined = styled("tcmd", true, &[], &text);
    // The 259-byte clamped prefix is identical in both modes.
    assert_eq!(&classic[..259], &[SCE_TCMD_ENVIRONMENT as u8; 259]);
    assert_eq!(&refined[..259], &classic[..259]);
    // Classic truncates at the clamp (reference parity): the rest of the
    // word falls out of the variable and becomes default text.
    assert_eq!(
        classic[259..word.len()],
        vec![SCE_TCMD_DEFAULT as u8; word.len() - 259],
        "classic truncates the word buffer at 259 bytes"
    );
    // Refined styles the whole 302-byte variable.
    assert_eq!(
        refined[..word.len()],
        vec![SCE_TCMD_ENVIRONMENT as u8; word.len()],
        "refined lexes the whole variable"
    );
}

// ---------------------------------------------------------------------------
// au3: the `char s[100]`/`sk[100]`/`s_save[100]` send-key buffers
// ---------------------------------------------------------------------------

#[test]
fn au3_send_key_capacity() {
    // A send key of exactly 100 bytes (`{` + 98 bytes + `}`): the
    // reference's `GetCurrentLowered(s, 100)` truncates the token at 99
    // bytes — losing the closing `}` — so classic mode cannot match the
    // key in the send-key table and styles it as a plain string; refined
    // mode classifies the whole key.
    let mut key: Vec<u8> = vec![b'{'];
    key.extend(std::iter::repeat_n(b'a', 98));
    key.push(b'}');
    assert_eq!(key.len(), 100);
    let mut text: Vec<u8> = b"x = \"".to_vec();
    text.extend_from_slice(&key);
    text.extend_from_slice(b"\"\n");
    let key_at = 5; // the '{' of the key inside `x = "..."`

    let classic = styled("au3", false, &[(3, &key)], &text);
    let refined = styled("au3", true, &[(3, &key)], &text);
    assert_eq!(
        classic[key_at..key_at + key.len()],
        vec![SCE_AU3_STRING as u8; key.len()],
        "classic truncates the key at 99 bytes and misses the table entry (reference parity)"
    );
    assert_eq!(
        refined[key_at..key_at + key.len()],
        vec![SCE_AU3_SENT as u8; key.len()],
        "refined classifies the whole send key"
    );
    // A short send key behaves identically in both modes.
    let short = styled("au3", false, &[(3, b"{ENTER}")], b"Send(\"{ENTER}\")\n");
    let short_refined = styled("au3", true, &[(3, b"{ENTER}")], b"Send(\"{ENTER}\")\n");
    assert_eq!(short, short_refined);
}

// ---------------------------------------------------------------------------
// plm: the `char word[1024]` classification cap
// ---------------------------------------------------------------------------

#[test]
fn plm_word_capacity() {
    // A 1,024-byte identifier whose 1,023-byte prefix is a keyword-list
    // member: the reference's `GetRange(..., sizeof(word))` truncates at
    // 1,023 bytes, so classic mode classifies the identifier as a
    // keyword; refined mode classifies the whole identifier.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 1023).collect();
    let mut text = keyword.clone();
    text.extend_from_slice(b"b\n"); // 1,024-byte identifier

    let classic = styled("PL/M", false, &[(0, &keyword)], &text);
    let refined = styled("PL/M", true, &[(0, &keyword)], &text);
    assert_eq!(
        &classic[..1024],
        &[SCE_PLM_KEYWORD as u8; 1024],
        "classic classifies by the truncated 1,023-byte prefix (reference parity)"
    );
    assert_eq!(
        &refined[..1024],
        &[SCE_PLM_IDENTIFIER as u8; 1024],
        "refined classifies the whole identifier"
    );
    // A short keyword behaves identically in both modes.
    let short = styled("PL/M", false, &[(0, b"procedure")], b"procedure x;\n");
    let short_refined = styled("PL/M", true, &[(0, b"procedure")], b"procedure x;\n");
    assert_eq!(short, short_refined);
}

// ---------------------------------------------------------------------------
// progress: the `char s[1000]` classification buffer
// ---------------------------------------------------------------------------

#[test]
fn progress_word_capacity() {
    // A 1,000-byte identifier whose 999-byte prefix is a keyword-list
    // member: the reference's `GetCurrentLowered(s, 1000)` truncates at
    // 999 bytes, so classic mode styles the identifier as a keyword;
    // refined mode leaves it an identifier.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 999).collect();
    let mut text = keyword.clone();
    text.extend_from_slice(b"b \n"); // 1,000-byte identifier

    let classic = styled("abl", false, &[(0, &keyword)], &text);
    let refined = styled("abl", true, &[(0, &keyword)], &text);
    assert_eq!(
        &classic[..1000],
        &[SCE_ABL_WORD as u8; 1000],
        "classic classifies by the truncated 999-byte prefix (reference parity)"
    );
    assert_eq!(
        &refined[..1000],
        &[SCE_ABL_IDENTIFIER as u8; 1000],
        "refined classifies the whole identifier"
    );
}

// ---------------------------------------------------------------------------
// tex: the `char lineBuffer[1024]` interface scan and `char key[100]`
// command classification
// ---------------------------------------------------------------------------

#[test]
fn tex_line_and_key_capacity() {
    let key98: Vec<u8> = std::iter::repeat_n(b'a', 98).collect();
    let mut keywords0: Vec<u8> = b"texcmd".to_vec();
    keywords0.push(b' ');
    keywords0.extend_from_slice(&key98);
    let lists: [(i32, &[u8]); 2] = [(0, &keywords0), (2, b"foo")];

    // Line buffer: a first line with `interface=en` beyond the reference's
    // 1,023-byte scan. Classic mode never sees it and falls back to the
    // default `interface=tex` keyword list; refined mode reads the whole
    // head line and uses the `en` list.
    let mut line1: Vec<u8> = vec![b'%'];
    line1.extend(std::iter::repeat_n(b'x', 1100));
    line1.extend_from_slice(b"interface=en\n");
    let mut text = line1.clone();
    text.extend_from_slice(b"\\foo bar\n");
    let foo_at = line1.len();

    let classic = styled("tex", false, &lists, &text);
    let refined = styled("tex", true, &lists, &text);
    assert_eq!(
        &classic[foo_at..foo_at + 4],
        &[SCE_TEX_TEXT as u8; 4],
        "classic scans only the first 1,023 bytes for `interface=` (reference parity)"
    );
    assert_eq!(
        &refined[foo_at..foo_at + 4],
        &[SCE_TEX_COMMAND as u8; 4],
        "refined reads the whole head line and finds `interface=en`"
    );

    // Key buffer: a 99-byte command name whose 98-byte prefix is in the
    // active keyword list. Classic mode truncates the token at 99 bytes
    // (`\` + 98 bytes) and matches; refined mode classifies the whole
    // 99-byte name and misses.
    let mut text2: Vec<u8> = vec![b'\\'];
    text2.extend(std::iter::repeat_n(b'a', 99));
    text2.push(b'\n');

    let classic = styled("tex", false, &lists, &text2);
    let refined = styled("tex", true, &lists, &text2);
    assert_eq!(
        &classic[..100],
        &[SCE_TEX_COMMAND as u8; 100],
        "classic classifies by the truncated 99-byte token (reference parity)"
    );
    assert_eq!(
        &refined[..100],
        &[SCE_TEX_TEXT as u8; 100],
        "refined classifies the whole command name"
    );
}

// ---------------------------------------------------------------------------
// raku: the 100-byte word buffer in `LengthToNonWordChar`
// ---------------------------------------------------------------------------

#[test]
fn raku_word_capacity() {
    // A 100-byte word whose 99-byte prefix is a keyword-list member: the
    // reference's `char s[100]` in `LengthToNonWordChar` truncates at 99
    // bytes, so classic mode styles the prefix as a keyword; refined
    // mode reads the whole word and styles a bareword identifier.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 99).collect();
    let mut text = keyword.clone();
    text.extend_from_slice(b"b\n"); // 100-byte word

    let classic = styled("raku", false, &[(0, &keyword)], &text);
    let refined = styled("raku", true, &[(0, &keyword)], &text);
    assert_eq!(
        &classic[..99],
        &[SCE_RAKU_WORD as u8; 99],
        "classic classifies by the truncated 99-byte word (reference parity)"
    );
    assert_eq!(
        &refined[..100],
        &[SCE_RAKU_IDENTIFIER as u8; 100],
        "refined classifies the whole word"
    );
}

// ---------------------------------------------------------------------------
// vhdl: the `char s[100]` keyword classification
// ---------------------------------------------------------------------------

#[test]
fn vhdl_word_capacity() {
    // A 100-byte identifier whose 99-byte prefix is a keyword-list
    // member: classic truncation styles it as a keyword, refined mode
    // leaves the identifier.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 99).collect();
    let mut text = keyword.clone();
    text.extend_from_slice(b"b \n");

    let classic = styled("vhdl", false, &[(0, &keyword)], &text);
    let refined = styled("vhdl", true, &[(0, &keyword)], &text);
    assert_eq!(
        &classic[..100],
        &[SCE_VHDL_KEYWORD as u8; 100],
        "classic classifies by the truncated 99-byte identifier (reference parity)"
    );
    assert_eq!(
        &refined[..100],
        &[SCE_VHDL_IDENTIFIER as u8; 100],
        "refined classifies the whole identifier"
    );
}

// ---------------------------------------------------------------------------
// tcl: the `char w[100]` word classification
// ---------------------------------------------------------------------------

#[test]
fn tcl_word_capacity() {
    // A 100-byte command word whose 99-byte prefix is a keyword-list
    // member: classic truncation styles it as a keyword, refined mode
    // leaves the identifier.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 99).collect();
    let mut text = keyword.clone();
    text.extend_from_slice(b"b x\n");

    let classic = styled("tcl", false, &[(0, &keyword)], &text);
    let refined = styled("tcl", true, &[(0, &keyword)], &text);
    assert_eq!(
        &classic[..100],
        &[SCE_TCL_WORD as u8; 100],
        "classic classifies by the truncated 99-byte word (reference parity)"
    );
    assert_eq!(
        &refined[..100],
        &[SCE_TCL_IDENTIFIER as u8; 100],
        "refined classifies the whole word"
    );
}

// ---------------------------------------------------------------------------
// rebol: the `char s[100]` word classification
// ---------------------------------------------------------------------------

#[test]
fn rebol_word_capacity() {
    // A 100-byte word whose 99-byte prefix is a keyword-list member (on
    // the second line, past the `REBOL [...]` header): classic truncation
    // styles it as a keyword, refined mode leaves the identifier.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 99).collect();
    let mut tail = keyword.clone();
    tail.extend_from_slice(b"b \n");
    let mut text = b"REBOL []\n".to_vec();
    text.extend_from_slice(&tail);
    let head = b"REBOL []\n".len();

    let classic = styled("rebol", false, &[(0, &keyword)], &text);
    let refined = styled("rebol", true, &[(0, &keyword)], &text);
    // The header line is identical in both modes.
    assert_eq!(&classic[..head], &refined[..head]);
    assert_eq!(
        &classic[head..head + 100],
        &[SCE_REBOL_WORD as u8; 100],
        "classic classifies by the truncated 99-byte word (reference parity)"
    );
    assert_eq!(
        &refined[head..head + 100],
        &[SCE_REBOL_IDENTIFIER as u8; 100],
        "refined classifies the whole word"
    );
}

// ---------------------------------------------------------------------------
// scriptol: the 30-character scan inside `ClassifyWordSol`
// ---------------------------------------------------------------------------

#[test]
fn scriptol_word_capacity() {
    // A 31-byte word whose 30-byte prefix is a keyword-list member: the
    // reference's `ClassifyWordSol` scans only 30 characters into
    // `char s[100]`, so classic mode styles the word as a keyword;
    // refined mode reads the whole word and leaves the identifier.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 30).collect();
    let mut text = keyword.clone();
    text.extend_from_slice(b"b \n");

    let classic = styled("scriptol", false, &[(0, &keyword)], &text);
    let refined = styled("scriptol", true, &[(0, &keyword)], &text);
    assert_eq!(
        &classic[..31],
        &[SCE_SCRIPTOL_KEYWORD as u8; 31],
        "classic classifies by the truncated 30-character scan (reference parity)"
    );
    assert_eq!(
        &refined[..31],
        &[SCE_SCRIPTOL_IDENTIFIER as u8; 31],
        "refined classifies the whole word"
    );
}

// ---------------------------------------------------------------------------
// sas: the two `char s[1000]` classification buffers
// ---------------------------------------------------------------------------

#[test]
fn sas_word_capacity() {
    // Both `char s[1000]` sites (the `%macro` state and the identifier
    // state) truncate at 999 bytes: a 1,000-byte token whose 999-byte
    // prefix is a list member classifies as that keyword in classic
    // mode, while refined mode reads the whole token.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 999).collect();
    let mut text = keyword.clone();
    text.extend_from_slice(b"b \n");

    let classic = styled("sas", false, &[(3, &keyword)], &text);
    let refined = styled("sas", true, &[(3, &keyword)], &text);
    assert_eq!(
        &classic[..1000],
        &[SCE_SAS_STATEMENT as u8; 1000],
        "classic classifies the identifier by its truncated 999-byte prefix (reference parity)"
    );
    assert_eq!(
        &refined[..1000],
        &[SCE_SAS_IDENTIFIER as u8; 1000],
        "refined classifies the whole identifier"
    );

    // The `%macro` site truncates the same way (the truncated token keeps
    // the leading `%`, so the classic prefix is `%` + 998 bytes).
    let mut macro_keyword: Vec<u8> = vec![b'%'];
    macro_keyword.extend(std::iter::repeat_n(b'a', 998));
    let mut macro_text = macro_keyword.clone();
    macro_text.extend_from_slice(b"b \n");

    let classic = styled("sas", false, &[(0, &macro_keyword)], &macro_text);
    let refined = styled("sas", true, &[(0, &macro_keyword)], &macro_text);
    assert_eq!(
        &classic[..1000],
        &[SCE_SAS_MACRO_KEYWORD as u8; 1000],
        "classic classifies the macro by its truncated 999-byte prefix (reference parity)"
    );
    assert_eq!(
        &refined[..1000],
        &[SCE_SAS_MACRO as u8; 1000],
        "refined classifies the whole macro token"
    );
}

// ---------------------------------------------------------------------------
// tads3: the `char s[250]` word classification
// ---------------------------------------------------------------------------

#[test]
fn tads3_word_capacity() {
    // A 250-byte word whose 249-byte prefix is a keyword-list member:
    // the reference's `char s[250]` truncates at 249 bytes, so classic
    // mode styles the word as a keyword; refined mode leaves the
    // identifier.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 249).collect();
    let mut text = keyword.clone();
    text.extend_from_slice(b"b \n");

    let classic = styled("tads3", false, &[(0, &keyword)], &text);
    let refined = styled("tads3", true, &[(0, &keyword)], &text);
    assert_eq!(
        &classic[..250],
        &[SCE_T3_KEYWORD as u8; 250],
        "classic classifies by the truncated 249-byte word (reference parity)"
    );
    assert_eq!(
        &refined[..250],
        &[SCE_T3_IDENTIFIER as u8; 250],
        "refined classifies the whole word"
    );
}

// ---------------------------------------------------------------------------
// visualprolog: the `char s[1000]` token classification
// ---------------------------------------------------------------------------

#[test]
fn visualprolog_token_capacity() {
    // A 1,000-byte token whose 999-byte prefix is a major-keyword-list
    // member: the reference's `char s[1000]` truncates at 999 bytes, so
    // classic mode styles the token as a major keyword; refined mode
    // leaves the identifier.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 999).collect();
    let mut text = keyword.clone();
    text.extend_from_slice(b"b \n");

    let classic = styled("visualprolog", false, &[(0, &keyword)], &text);
    let refined = styled("visualprolog", true, &[(0, &keyword)], &text);
    assert_eq!(
        &classic[..1000],
        &[SCE_VISUALPROLOG_KEY_MAJOR as u8; 1000],
        "classic classifies by the truncated 999-byte token (reference parity)"
    );
    assert_eq!(
        &refined[..1000],
        &[SCE_VISUALPROLOG_IDENTIFIER as u8; 1000],
        "refined classifies the whole token"
    );
}

// ---------------------------------------------------------------------------
// zig: the 64-byte token classification buffer
// ---------------------------------------------------------------------------

#[test]
fn zig_token_capacity() {
    // A 64-byte identifier whose 63-byte prefix is a keyword-list member:
    // the reference's `char s[64]` truncates at 63 bytes, so classic
    // mode styles the identifier as a keyword; refined mode leaves the
    // identifier.
    let keyword: Vec<u8> = std::iter::repeat_n(b'a', 63).collect();
    let mut text = keyword.clone();
    text.extend_from_slice(b"b \n");

    let classic = styled("zig", false, &[(0, &keyword)], &text);
    let refined = styled("zig", true, &[(0, &keyword)], &text);
    assert_eq!(
        &classic[..64],
        &[SCE_ZIG_KW_PRIMARY as u8; 64],
        "classic classifies by the truncated 63-byte token (reference parity)"
    );
    assert_eq!(
        &refined[..64],
        &[SCE_ZIG_IDENTIFIER as u8; 64],
        "refined classifies the whole token"
    );
}

// ---------------------------------------------------------------------------
// ruby: the `char Delimiter[256]` here-doc delimiter clamp
// ---------------------------------------------------------------------------

#[test]
fn ruby_heredoc_capacity() {
    // A here-doc with a 300-byte delimiter: the reference's
    // `char Delimiter[256]` turns the heredoc into an `SCE_RB_ERROR`
    // once 255 delimiter bytes are collected (classic mode keeps that —
    // and the error state ends the lex), while refined mode collects the
    // whole delimiter, lexes the body as a here-doc and terminates it on
    // the full 300-byte closing delimiter.
    let delim: Vec<u8> = std::iter::repeat_n(b'a', 300).collect();
    let mut text: Vec<u8> = b"<<".to_vec();
    text.extend_from_slice(&delim);
    text.push(b'\n');
    text.extend_from_slice(b"body text\n");
    text.extend_from_slice(&delim);
    text.push(b'\n');
    let delim_at = 2;
    let body_at = delim_at + delim.len() + 1; // start of `body text\n`
    let closing_at = body_at + b"body text\n".len();

    let classic = styled("ruby", false, &[], &text);
    let refined = styled("ruby", true, &[], &text);
    // Below the clamp boundary both modes collect the same delimiter
    // prefix (the `<<` operator and the first 254 delimiter bytes).
    assert_eq!(&classic[..delim_at], &[SCE_RB_OPERATOR as u8; 2]);
    assert_eq!(&refined[..delim_at], &classic[..delim_at]);
    assert_eq!(&classic[delim_at..256], &[SCE_RB_HERE_DELIM as u8; 254]);
    assert_eq!(&refined[delim_at..256], &classic[delim_at..256]);
    // Classic truncates at 255 collected bytes and errors out (the
    // reference's own heredoc-capacity handling); the error state ends
    // the scan, so the rest of the document is unlexed error styling.
    assert_eq!(
        classic[256], SCE_RB_ERROR as u8,
        "classic errors at the 255-byte delimiter clamp (reference parity)"
    );
    assert_eq!(
        classic[256..text.len()],
        vec![SCE_RB_ERROR as u8; text.len() - 256],
        "the classic error state ends the lex run"
    );
    // Refined collects the whole delimiter, lexes the body as here-doc
    // text and terminates it on the full closing delimiter.
    assert_eq!(
        refined[delim_at..delim_at + delim.len()],
        vec![SCE_RB_HERE_DELIM as u8; delim.len()],
        "refined collects the whole 300-byte delimiter"
    );
    assert_eq!(
        refined[body_at..body_at + b"body text\n".len()],
        vec![SCE_RB_HERE_QQ as u8; b"body text\n".len()],
        "refined lexes the body as here-doc text"
    );
    assert_eq!(
        refined[closing_at..closing_at + delim.len()],
        vec![SCE_RB_HERE_DELIM as u8; delim.len()],
        "refined terminates the here-doc on the full closing delimiter"
    );
    // A short-delimiter here-doc behaves identically in both modes.
    let short = b"<<EOF\nbody text\nEOF\n";
    let classic = styled("ruby", false, &[], short);
    let refined = styled("ruby", true, &[], short);
    assert_eq!(classic, refined);
}

// ---------------------------------------------------------------------------
// Cross-cutting: strict property diagnostics (the wrapper)
// ---------------------------------------------------------------------------

#[test]
fn refined_mode_covers_the_whole_catalogue() {
    let catalogue = notepadrust_syntax::catalogue();
    for index in 0..catalogue.count() {
        let name = catalogue.name(index);
        let mut refined = notepadrust_syntax::create_lexer_refined(name)
            .unwrap_or_else(|| panic!("no refined lexer for {name}"));
        let mut expected = notepadrust_syntax::create_lexer(name)
            .unwrap_or_else(|| panic!("no classic lexer for {name}"));
        assert_eq!(refined.name(), name);
        assert_eq!(refined.get_name(), expected.get_name());
        assert_eq!(refined.get_identifier(), expected.get_identifier());
        assert_eq!(refined.property_names(), expected.property_names());
    }
}

#[test]
fn classic_mode_is_untouched_by_the_refined_surface() {
    // The refined constructors must not change what the classic catalogue
    // produces: same document, same keywords, byte-identical styles from
    // `create_lexer` and from `create_lexer_refined(...)`'s INNER lexer
    // for a lexer with no divergence at these inputs.
    let text = b"-module(m).\n";
    let plain = styled("erlang", false, &[(0, b"case")], text);
    let refined = styled("erlang", true, &[(0, b"case")], text);
    assert_eq!(plain, refined);
}
