# Compatibility — classic parity and the refined-mode divergence ledger

This engine has **two modes**:

- **Classic mode** is the compatibility contract. Its observable behaviour
  is identical to the pinned reference revision (Lexilla 5.6.0), byte for
  byte — proven continuously by the differential fixtures (compiled
  reference as oracle), the vendored corpus, the metadata snapshot and
  the C ABI suites. That includes the reference's quirks: where the
  reference truncates, clamps or mis-defaults, classic mode does too.
- **Refined mode** (opt-in, `create_lexer_refined`; never the default,
  not exposed through the frozen classic C ABI) is the same
  implementation with the reference's documented bugs and quirks
  engineered out. Every divergence is a branch point inside the shared
  code, asserted in **both** modes by `tests/refined.rs` — classic keeps
  the pinned reference behaviour, refined gets the improvement — so
  neither can drift.

Rule: a divergence exists only with a row in the ledger below and a dual
test pair. Anything not listed here is identical in both modes.

## Ledger

| # | Lexer(s) | Reference behaviour (pinned) | Refined behaviour | Rationale | Dual test |
| --- | --- | --- | --- | --- | --- |
| 1 | all | `SetProperty` accepts any name; OptionSet-backed lexers (cpp family) do not store unknown names, PropSet-backed lexers store them silently | identical storage; unknown names are additionally recorded as retrievable diagnostics | the reference offers no way to see that a configured name is never read; hosts get typo detection without behaviour change | `refined.rs::diagnostics_record_unknown_but_still_store`, `refined_mode_covers_the_whole_catalogue` |
| 2 | cpp, cppnocase | `lexer.cpp.digit.separator` defaults to `'`; a `_` inside a number starts a user-defined literal — correct C++, wrong for the Go sources hosts lex through this module (upstream issue #401) | while the option is at its default, `_` is also a digit separator (valid Go numbers lex as numbers); an explicitly set option is honoured exactly in both modes | valid C++ is unaffected (`1_000` is invalid C++), valid Go becomes correct; the reference's own answer (make it configurable) still requires Go hosts to change settings they cannot know they need | `cpp_digit_separator_go_issue_401`, `cpp_digit_separator_explicit_value_wins` |
| 3 | cpp, cppnocase | `NameOfStyle`/`DescriptionOfStyle` return "" for inactive (+64) and sub-style ids — the reference's own `TODO: inactive and substyles` | inactive and sub-styles are named/described, mirroring the structure the reference itself implements for tags (`TagsOfStyle`): sub-style *n* of base → "Base *n*"; inactive → "inactive Base" | hosts that display style names (SCI_GETSTYLENAMES) get a complete surface instead of empty strings | `cpp_inactive_and_substyles_are_named_in_refined_mode` |
| 4 | erlang | keyword classification goes through a `char cur[100]` buffer: tokens longer than 99 bytes are classified by their truncated prefix (pinned by the `erlang_capacity_clamp_cur100` fixture against the compiled reference, on both the atom and the doc-comment paths — the doc segment restarts *at* the `@`, so its truncated token is `@` + 98 tag bytes) | the capacity limit is removed: the whole token is classified | classification stops depending on an arbitrary buffer size; a buffer that can never be the specification | `erlang_cur100_capacity`, `erlang_doc_comment_cur100_capacity` |
| 5 | tcmd | line buffer 16,384 bytes; word/special-keyword buffers 260 bytes (`char lineBuffer[16384]`, `char wordBuffer[260]`) — long lines and words are truncated at those sizes | the buffers grow instead: full lines and words are lexed | capacity artifacts (styles changing because a buffer ran out) are the reference's documented fragility class #1 | `tcmd_line_buffer_capacity`, `tcmd_word_buffer_capacity` |
| 6 | au3 | send-key/special-key buffers of 100 bytes (`char szSpecial[100]`, `s`, `sk`, `s_save` in LexAU3) | the buffers grow instead | as row 5 | `au3_send_key_capacity` |
| 7 | plm | `get_range(..., 1024)` word cap (`char word[1024]` in LexPLM) | the cap is removed | as row 5 | `plm_word_capacity` |
| 8 | progress | `char s[1000]` word-classification buffer | the buffer grows instead | as row 5 | `progress_word_capacity` |
| 9 | tex | line buffer 1024 bytes, key buffer 100 bytes (`char lineBuffer[1024]`, `key[100]` in LexTeX) | the buffers grow instead | as row 5 | `tex_line_and_key_capacity` |
| 10 | raku | 100-byte word buffer in `LengthToNonWordChar` (LexRaku) | the buffer grows instead | as row 5 | `raku_word_capacity` |
| 11 | vhdl | `char buffer[100]` name/keyword classification | the buffer grows instead | as row 5 | `vhdl_word_capacity` |
| 12 | tcl | `char s[100]` word classification | the buffer grows instead | as row 5 | `tcl_word_capacity` |
| 13 | rebol | `char s[100]` word classification | the buffer grows instead | as row 5 | `rebol_word_capacity` |
| 14 | scriptol | `char s[100]` word classification | the buffer grows instead | as row 5 | `scriptol_word_capacity` |
| 15 | sas | two `char s[1000]` word-classification buffers | the buffers grow instead | as row 5 | `sas_word_capacity` |
| 16 | tads3 | `char s[250]` word classification | the buffer grows instead | as row 5 | `tads3_word_capacity` |
| 17 | visualprolog | `char s[1000]` token buffer | the buffer grows instead | as row 5 | `visualprolog_token_capacity` |
| 18 | zig | 64-byte token buffer | the buffer grows instead | as row 5 | `zig_token_capacity` |
| 19 | ruby | heredoc delimiter storage capped at `HERE_DELIM_MAX` entries | grows without the entry cap | as row 5 | `ruby_heredoc_capacity` |

### Audited, no divergence needed

- **toml** (`[u8; 8]` keyword buffer): the check compares the current
  token through an 8-byte buffer, but every keyword (`true`, `false`)
  is shorter than the truncation boundary can ever reach — a 7-byte
  prefix can never equal a 4-byte keyword. Unobservable; identical in
  both modes.
- **x12** (`[u8; 1]`): a character-read helper, not a capacity limit.
- **The LexAccessor window** (4 KB buffer, 3,500-byte `RangeView`
  truncation): a document-access-layer protocol property of the
  reference, shared by all lexers, not a lexer capacity clamp; kept in
  both modes and documented in `docs/roadmap-strongest.md` §3.1.
  (Lexer-side classification clamps like erlang's `cur[100]` bind well
  before 3,500 on every path that uses them, so no lexer can observe
  the window truncation through those sites.)

### Resolved parity items (classic fixes, not divergences)

These are cases where the port had drifted from the reference and were
**fixed toward the reference** (classic parity), each now pinned:

- **erlang `cur[100]`** (2026-12-23): the port classified keywords through
  the unclamped `current_view()`; the reference truncates at 99 bytes.
  Classic now truncates identically — pinned by the
  `erlang_capacity_clamp_cur100` differential fixture generated from the
  compiled reference (row 4). Refined mode is where the unclamped
  behaviour lives.
- **verilog `PrimaryStyleFromStyle`** (Phase 0): the reference masks the
  inactive bit; the port returned identity. Fixed to the reference and
  covered by the metadata/verbatim suites.

## Classic-mode guarantees (unchanged by refined mode)

- The differential fixtures (559 pairs), the vendored corpus
  (whole-file, per-line restart, CRLF), the metadata snapshot, the ABI
  suites and the C++ host round-trip all construct **classic** lexers
  and are unaffected by the refined surface.
- `create_lexer` (and every classic path) is byte-identical before and
  after the refined work: `classic_mode_is_untouched_by_the_refined_surface`
  pins this on a shared input, and the fixture/corpus suites prove it on
  everything they cover.
- The refined constructors are additive: a lexer with no divergence is
  exactly its classic self (proven for the whole catalogue by
  `refined_mode_covers_the_whole_catalogue`, which also asserts names,
  ids and property surfaces match).
