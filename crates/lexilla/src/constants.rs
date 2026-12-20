//! Scintilla/Lexilla interface constants.
//!
//! Values are fixed by the Scintilla/Lexilla protocol and must not change:
//! the Notepad++++ application and any Notepad++-compatible host configure
//! lexers through these numeric identifiers.

/// Lexer interface version returned by [`crate::lexer::Lexer5::version`]
/// (`Scintilla::lvRelease5`).
pub const LV_RELEASE_5: i32 = 3;

/// Document interface version used by hosts of `IDocument` (`Scintilla::dvRelease4`).
pub const DV_RELEASE_4: i32 = 2;

/// Sentinel lexer identifier: container-managed styling (`SCLEX_CONTAINER`).
pub const SCLEX_CONTAINER: i32 = 0;
/// Sentinel lexer identifier: no lexer (`SCLEX_NULL`).
pub const SCLEX_NULL: i32 = 1;
/// First automatic (dynamic) lexer identifier (`SCLEX_AUTOMATIC`).
pub const SCLEX_AUTOMATIC: i32 = 1000;

// SCLEX identifiers for the lexers implemented in this crate.
// The remaining upstream SCLEX_* identifiers are added as their lexers are ported.

/// `SCLEX_CPP` — C, C++, C#, Java, JavaScript, IDL.
pub const SCLEX_CPP: i32 = 3;
/// `SCLEX_CPPNOCASE` — case insensitive variant of [`SCLEX_CPP`].
pub const SCLEX_CPPNOCASE: i32 = 35;
/// `SCLEX_PYTHON` — Python.
pub const SCLEX_PYTHON: i32 = 2;
/// `SCLEX_JSON` — JSON and JSON-LD.
pub const SCLEX_JSON: i32 = 120;

// ---------------------------------------------------------------------------
// Property types (`SC_TYPE_*`)
// ---------------------------------------------------------------------------

/// Property type: boolean (`SC_TYPE_BOOLEAN`).
pub const SC_TYPE_BOOLEAN: i32 = 0;
/// Property type: integer (`SC_TYPE_INTEGER`).
pub const SC_TYPE_INTEGER: i32 = 1;
/// Property type: string (`SC_TYPE_STRING`).
pub const SC_TYPE_STRING: i32 = 2;

// ---------------------------------------------------------------------------
// Folding levels (`SC_FOLDLEVEL*`)
// ---------------------------------------------------------------------------

/// Base folding level (`SC_FOLDLEVELBASE`).
pub const SC_FOLDLEVELBASE: i32 = 0x400;
/// Fold level flag marking whitespace-only lines (`SC_FOLDLEVELWHITEFLAG`).
pub const SC_FOLDLEVELWHITEFLAG: i32 = 0x1000;
/// Fold level flag marking header lines (`SC_FOLDLEVELHEADERFLAG`).
pub const SC_FOLDLEVELHEADERFLAG: i32 = 0x2000;
/// Mask extracting the numeric fold level (`SC_FOLDLEVELNUMBERMASK`).
pub const SC_FOLDLEVELNUMBERMASK: i32 = 0x0FFF;
/// Fold level meaning "no fold level recorded" (`SC_FOLDLEVELNONE`).
pub const SC_FOLDLEVELNONE: i32 = 0x0;

// ---------------------------------------------------------------------------
// Line end types (`SC_LINE_END_TYPE*`)
// ---------------------------------------------------------------------------

/// Only CRLF, CR and LF treated as line ends (`SC_LINE_END_TYPE_DEFAULT`).
pub const SC_LINE_END_TYPE_DEFAULT: i32 = 0;
/// Unicode line ends such as NEL, LS and PS also treated as line ends
/// (`SC_LINE_END_TYPE_UNICODE`).
pub const SC_LINE_END_TYPE_UNICODE: i32 = 1;

// ---------------------------------------------------------------------------
// C++ lexer styles (`SCE_C_*`)
// ---------------------------------------------------------------------------

/// White space.
pub const SCE_C_DEFAULT: i32 = 0;
/// Comment: `/* */`.
pub const SCE_C_COMMENT: i32 = 1;
/// Line comment: `//`.
pub const SCE_C_COMMENTLINE: i32 = 2;
/// Doc comment: block comments beginning with `/**` or `/*!`.
pub const SCE_C_COMMENTDOC: i32 = 3;
/// Number.
pub const SCE_C_NUMBER: i32 = 4;
/// Keyword.
pub const SCE_C_WORD: i32 = 5;
/// Double quoted string.
pub const SCE_C_STRING: i32 = 6;
/// Single quoted string.
pub const SCE_C_CHARACTER: i32 = 7;
/// UUIDs (only in IDL).
pub const SCE_C_UUID: i32 = 8;
/// Preprocessor.
pub const SCE_C_PREPROCESSOR: i32 = 9;
/// Operators.
pub const SCE_C_OPERATOR: i32 = 10;
/// Identifiers.
pub const SCE_C_IDENTIFIER: i32 = 11;
/// End of line where string is not closed.
pub const SCE_C_STRINGEOL: i32 = 12;
/// Verbatim strings for C#.
pub const SCE_C_VERBATIM: i32 = 13;
/// Regular expressions for JavaScript.
pub const SCE_C_REGEX: i32 = 14;
/// Doc comment line: line comments beginning with `///` or `//!`.
pub const SCE_C_COMMENTLINEDOC: i32 = 15;
/// Keywords2.
pub const SCE_C_WORD2: i32 = 16;
/// Comment keyword.
pub const SCE_C_COMMENTDOCKEYWORD: i32 = 17;
/// Comment keyword error.
pub const SCE_C_COMMENTDOCKEYWORDERROR: i32 = 18;
/// Global class.
pub const SCE_C_GLOBALCLASS: i32 = 19;
/// Raw strings for C++0x.
pub const SCE_C_STRINGRAW: i32 = 20;
/// Triple-quoted strings for Vala.
pub const SCE_C_TRIPLEVERBATIM: i32 = 21;
/// Hash-quoted strings for Pike.
pub const SCE_C_HASHQUOTEDSTRING: i32 = 22;
/// Preprocessor stream comment.
pub const SCE_C_PREPROCESSORCOMMENT: i32 = 23;
/// Preprocessor stream doc comment.
pub const SCE_C_PREPROCESSORCOMMENTDOC: i32 = 24;
/// User defined literals.
pub const SCE_C_USERLITERAL: i32 = 25;
/// Task marker.
pub const SCE_C_TASKMARKER: i32 = 26;
/// Escape sequence.
pub const SCE_C_ESCAPESEQUENCE: i32 = 27;

// ---------------------------------------------------------------------------
// Python lexer styles (`SCE_P_*`)
// ---------------------------------------------------------------------------

/// White space.
pub const SCE_P_DEFAULT: i32 = 0;
/// Comment.
pub const SCE_P_COMMENTLINE: i32 = 1;
/// Number.
pub const SCE_P_NUMBER: i32 = 2;
/// String.
pub const SCE_P_STRING: i32 = 3;
/// Single quoted string.
pub const SCE_P_CHARACTER: i32 = 4;
/// Keyword.
pub const SCE_P_WORD: i32 = 5;
/// Triple quotes.
pub const SCE_P_TRIPLE: i32 = 6;
/// Triple double quotes.
pub const SCE_P_TRIPLEDOUBLE: i32 = 7;
/// Class name definition.
pub const SCE_P_CLASSNAME: i32 = 8;
/// Function or method name definition.
pub const SCE_P_DEFNAME: i32 = 9;
/// Operators.
pub const SCE_P_OPERATOR: i32 = 10;
/// Identifiers.
pub const SCE_P_IDENTIFIER: i32 = 11;
/// Comment-blocks.
pub const SCE_P_COMMENTBLOCK: i32 = 12;
/// End of line where string is not closed.
pub const SCE_P_STRINGEOL: i32 = 13;
/// Highlighted identifiers.
pub const SCE_P_WORD2: i32 = 14;
/// Decorators.
pub const SCE_P_DECORATOR: i32 = 15;
/// F-string.
pub const SCE_P_FSTRING: i32 = 16;
/// Single quoted f-string.
pub const SCE_P_FCHARACTER: i32 = 17;
/// Triple quoted f-string.
pub const SCE_P_FTRIPLE: i32 = 18;
/// Triple double quoted f-string.
pub const SCE_P_FTRIPLEDOUBLE: i32 = 19;
/// Attribute of identifier.
pub const SCE_P_ATTRIBUTE: i32 = 20;

// ---------------------------------------------------------------------------
// JSON lexer styles (`SCE_JSON_*`)
// ---------------------------------------------------------------------------

/// White space.
pub const SCE_JSON_DEFAULT: i32 = 0;
/// Number.
pub const SCE_JSON_NUMBER: i32 = 1;
/// String.
pub const SCE_JSON_STRING: i32 = 2;
/// End of line where string is not closed.
pub const SCE_JSON_STRINGEOL: i32 = 3;
/// Property name.
pub const SCE_JSON_PROPERTYNAME: i32 = 4;
/// Escape sequence.
pub const SCE_JSON_ESCAPESEQUENCE: i32 = 5;
/// Line comment.
pub const SCE_JSON_LINECOMMENT: i32 = 6;
/// Block comment.
pub const SCE_JSON_BLOCKCOMMENT: i32 = 7;
/// Operator.
pub const SCE_JSON_OPERATOR: i32 = 8;
/// URI.
pub const SCE_JSON_URI: i32 = 9;
/// Compact IRI.
pub const SCE_JSON_COMPACTIRI: i32 = 10;
/// JSON keyword.
pub const SCE_JSON_KEYWORD: i32 = 11;
/// JSON-LD keyword.
pub const SCE_JSON_LDKEYWORD: i32 = 12;
/// Error.
pub const SCE_JSON_ERROR: i32 = 13;
