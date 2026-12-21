//! Lexilla-RS: Rust implementation of the Lexilla lexer library.
//!
//! Lexilla is the lexer library of the Scintilla editor ecosystem: it turns
//! document text into styled tokens through language lexers. This crate is
//! the Notepad++++ project's Rust implementation of that library, ported
//! from the C++ Lexilla reference with behavioural parity as the goal.
//!
//! # Structure
//!
//! - [`constants`] — fixed `SCLEX_*` identifiers, `SCE_*` style numbers and
//!   other protocol constants.
//! - [`document`] — the [`Document`](document::Document) trait hosts
//!   implement to expose text, styling and per-line state to lexers.
//! - [`lex_accessor`] / [`style_context`] — the lexer-side infrastructure
//!   (ports of `LexAccessor`, `StyleContext`, and `Accessor::IndentAmount`).
//! - [`word_list`] / [`prop_set`] / [`option_set`] / [`sub_styles`] /
//!   [`sparse_state`] / [`character_set`] / [`character_category`] —
//!   supporting data structures.
//! - [`lexer_module`] — the [`Lexer5`](lexer_module::Lexer5) interface,
//!   [`LexerModule`](lexer_module::LexerModule) descriptors and the
//!   [`catalogue`].
//! - [`lexers`] — the language lexers.
//! - [`test_support`] — a [`TestDocument`](test_support::TestDocument) used
//!   by the behaviour tests, mirroring upstream `TestDocument.cxx`.
//!
//! # Compatibility
//!
//! Lexer names, `SCLEX_*` identifiers, style numbers, word list slots,
//! property names and their semantics are identical to upstream Lexilla so
//! the Notepad++++ application (and Notepad++-compatible hosts) can configure
//! lexers exactly as they do with the C++ library. The `lexilla-cabi` crate
//! additionally exposes the C ABI entry points of `Lexilla.h`.

pub mod character_category;
pub mod character_set;
pub mod constants;
pub mod document;
pub mod in_list;
pub mod lex_accessor;
pub mod lexer_module;
pub mod lexers;
pub mod option_set;
pub mod prop_set;
pub mod sparse_state;
pub mod style_context;
pub mod sub_styles;
pub mod test_support;
pub mod word_list;

/// The catalogue of lexers implemented by this crate, in upstream
/// registration order (`bash`, `batch`, `cpp`, `cppnocase`, `css`, `diff`,
/// `hypertext`, `json`, `lua`, `makefile`, `markdown`, `pascal`, `phpscript`,
/// `powershell`, `props`, `python`, `sql`, `toml`, `vb`, `vbscript`, `xml`, `yaml`).
///
/// As further lexers are ported they are added here so `LexerNameFromID`,
/// `GetLexerCount`/`GetLexerName` and `CreateLexer` behave like the C++
/// library.
pub fn catalogue() -> &'static lexer_module::Catalogue {
    static CATALOGUE: std::sync::OnceLock<lexer_module::Catalogue> = std::sync::OnceLock::new();
    CATALOGUE.get_or_init(|| {
        let mut catalogue = lexer_module::Catalogue::default();
        catalogue.add(&lexers::a68k::LM_A68K);
        catalogue.add(&lexers::ada::LM_ADA);
        catalogue.add(&lexers::apdl::LM_APDL);
        catalogue.add(&lexers::asm::LM_AS);
        catalogue.add(&lexers::asm::LM_ASM);
        catalogue.add(&lexers::asn1::LM_ASN1);
        catalogue.add(&lexers::asy::LM_ASY);
        catalogue.add(&lexers::ave::LM_AVE);
        catalogue.add(&lexers::avs::LM_AVS);
        catalogue.add(&lexers::bash::LM_BASH);
        catalogue.add(&lexers::batch::LM_BATCH);
        catalogue.add(&lexers::basic::LM_BLITZBASIC);
        catalogue.add(&lexers::bullant::LM_BULLANT);
        catalogue.add(&lexers::caml::LM_CAML);
        catalogue.add(&lexers::cil::LM_CIL);
        catalogue.add(&lexers::cmake::LM_CMAKE);
        catalogue.add(&lexers::cobol::LM_COBOL);
        catalogue.add(&lexers::conf::LM_CONF);
        catalogue.add(&lexers::cpp::LM_CPP);
        catalogue.add(&lexers::cpp::LM_CPP_NOCASE);
        catalogue.add(&lexers::csound::LM_CSOUND);
        catalogue.add(&lexers::css::LM_CSS);
        catalogue.add(&lexers::d::LM_D);
        catalogue.add(&lexers::dmap::LM_DMAP);
        catalogue.add(&lexers::dmis::LM_DMIS);
        catalogue.add(&lexers::diff::LM_DIFF);
        catalogue.add(&lexers::edifact::LM_EDIFACT);
        catalogue.add(&lexers::eiffel::LM_EIFFEL);
        catalogue.add(&lexers::eiffel::LM_EIFFELKW);
        catalogue.add(&lexers::erlang::LM_ERLANG);
        catalogue.add(&lexers::escript::LM_ESCRIPT);
        catalogue.add(&lexers::fortran::LM_F77);
        catalogue.add(&lexers::flagship::LM_FLAGSHIP);
        catalogue.add(&lexers::forth::LM_FORTH);
        catalogue.add(&lexers::basic::LM_FREEBASIC);
        catalogue.add(&lexers::fortran::LM_FORTRAN);
        catalogue.add(&lexers::gap::LM_GAP);
        catalogue.add(&lexers::gui4cli::LM_GUI4CLI);
        catalogue.add(&lexers::html::LM_HYPERTEXT);
        catalogue.add(&lexers::hex::LM_IHEX);
        catalogue.add(&lexers::indent::LM_INDENT);
        catalogue.add(&lexers::inno::LM_INNO);
        catalogue.add(&lexers::json::LM_JSON);
        catalogue.add(&lexers::kix::LM_KIX);
        catalogue.add(&lexers::lisp::LM_LISP);
        catalogue.add(&lexers::metapost::LM_LOT);
        catalogue.add(&lexers::lout::LM_LOUT);
        catalogue.add(&lexers::lua::LM_LUA);
        catalogue.add(&lexers::makefile::LM_MAKE);
        catalogue.add(&lexers::markdown::LM_MARKDOWN);
        catalogue.add(&lexers::matlab::LM_MATLAB);
        catalogue.add(&lexers::maxima::LM_MAXIMA);
        catalogue.add(&lexers::metapost::LM_METAPOST);
        catalogue.add(&lexers::mmixal::LM_MMIXAL);
        catalogue.add(&lexers::nncrontab::LM_NNCRONTAB);
        catalogue.add(&lexers::nsis::LM_NSIS);
        catalogue.add(&lexers::null::LM_NULL);
        catalogue.add(&lexers::matlab::LM_OCTAVE);
        catalogue.add(&lexers::pascal::LM_PASCAL);
        catalogue.add(&lexers::pb::LM_PB);
        catalogue.add(&lexers::perl::LM_PERL);
        catalogue.add(&lexers::html::LM_PHPSCRIPT);
        catalogue.add(&lexers::plm::LM_PLM);
        catalogue.add(&lexers::po::LM_PO);
        catalogue.add(&lexers::pov::LM_POV);
        catalogue.add(&lexers::powershell::LM_POWERSHELL);
        catalogue.add(&lexers::props::LM_PROPS);
        catalogue.add(&lexers::ps::LM_PS);
        catalogue.add(&lexers::basic::LM_PUREBASIC);
        catalogue.add(&lexers::python::LM_PYTHON);
        catalogue.add(&lexers::r::LM_R);
        catalogue.add(&lexers::registry::LM_REGISTRY);
        catalogue.add(&lexers::ruby::LM_RUBY);
        catalogue.add(&lexers::rust::LM_RUST);
        catalogue.add(&lexers::sas::LM_SAS);
        catalogue.add(&lexers::sinex::LM_SINEX);
        catalogue.add(&lexers::smalltalk::LM_SMALLTALK);
        catalogue.add(&lexers::sml::LM_SML);
        catalogue.add(&lexers::sorcus::LM_SORC);
        catalogue.add(&lexers::specman::LM_SPECMAN);
        catalogue.add(&lexers::spice::LM_SPICE);
        catalogue.add(&lexers::sql::LM_SQL);
        catalogue.add(&lexers::hex::LM_SREC);
        catalogue.add(&lexers::stata::LM_STATA);
        catalogue.add(&lexers::sttxt::LM_STTXT);
        catalogue.add(&lexers::tacl::LM_TACL);
        catalogue.add(&lexers::tal::LM_TAL);
        catalogue.add(&lexers::tcl::LM_TCL);
        catalogue.add(&lexers::hex::LM_TEHEX);
        catalogue.add(&lexers::tex::LM_TEX);
        catalogue.add(&lexers::toml::LM_TOML);
        catalogue.add(&lexers::vb::LM_VB);
        catalogue.add(&lexers::vb::LM_VBSCRIPT);
        catalogue.add(&lexers::verilog::LM_VERILOG);
        catalogue.add(&lexers::vhdl::LM_VHDL);
        catalogue.add(&lexers::x12::LM_X12);
        catalogue.add(&lexers::html::LM_XML);
        catalogue.add(&lexers::yaml::LM_YAML);
        catalogue
    })
}

/// Create a lexer instance by name (`CreateLexer`).
///
/// Returns `None` when no lexer with that name exists.
#[must_use]
pub fn create_lexer(name: &str) -> Option<Box<dyn lexer_module::Lexer5>> {
    let cat = catalogue();
    let index = (0..cat.count()).find(|i| cat.name(*i) == name)?;
    cat.create(index)
}

/// Name of the lexer with `SCLEX_*` identifier `identifier`
/// (`LexerNameFromID`), or `None` when unknown.
#[must_use]
pub fn lexer_name_from_id(identifier: i32) -> Option<&'static str> {
    catalogue()
        .find_by_id(identifier)
        .map(|lm| lm.language_name)
}

/// Default namespace of the library (`GetNameSpace`).
pub const NAMESPACE: &str = "lexilla";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_registration_and_ids() {
        let cat = catalogue();
        assert_eq!(cat.count(), 98);
        assert_eq!(cat.name(0), "a68k");
        assert_eq!(cat.name(1), "ada");
        assert_eq!(cat.name(2), "apdl");
        assert_eq!(cat.name(3), "as");
        assert_eq!(cat.name(4), "asm");
        assert_eq!(cat.name(5), "asn1");
        assert_eq!(cat.name(6), "asy");
        assert_eq!(cat.name(7), "ave");
        assert_eq!(cat.name(8), "avs");
        assert_eq!(cat.name(9), "bash");
        assert_eq!(cat.name(10), "batch");
        assert_eq!(cat.name(11), "blitzbasic");
        assert_eq!(cat.name(12), "bullant");
        assert_eq!(cat.name(13), "caml");
        assert_eq!(cat.name(14), "cil");
        assert_eq!(cat.name(15), "cmake");
        assert_eq!(cat.name(16), "COBOL");
        assert_eq!(cat.name(17), "conf");
        assert_eq!(cat.name(18), "cpp");
        assert_eq!(cat.name(19), "cppnocase");
        assert_eq!(cat.name(20), "csound");
        assert_eq!(cat.name(21), "css");
        assert_eq!(cat.name(22), "d");
        assert_eq!(cat.name(23), "DMAP");
        assert_eq!(cat.name(24), "DMIS");
        assert_eq!(cat.name(25), "diff");
        assert_eq!(cat.name(26), "edifact");
        assert_eq!(cat.name(27), "eiffel");
        assert_eq!(cat.name(28), "eiffelkw");
        assert_eq!(cat.name(29), "erlang");
        assert_eq!(cat.name(30), "escript");
        assert_eq!(cat.name(31), "f77");
        assert_eq!(cat.name(32), "flagship");
        assert_eq!(cat.name(33), "forth");
        assert_eq!(cat.name(34), "freebasic");
        assert_eq!(cat.name(35), "fortran");
        assert_eq!(cat.name(36), "gap");
        assert_eq!(cat.name(37), "gui4cli");
        assert_eq!(cat.name(38), "hypertext");
        assert_eq!(cat.name(39), "ihex");
        assert_eq!(cat.name(40), "indent");
        assert_eq!(cat.name(41), "inno");
        assert_eq!(cat.name(42), "json");
        assert_eq!(cat.name(43), "kix");
        assert_eq!(cat.name(44), "lisp");
        assert_eq!(cat.name(45), "lot");
        assert_eq!(cat.name(46), "lout");
        assert_eq!(cat.name(47), "lua");
        assert_eq!(cat.name(48), "makefile");
        assert_eq!(cat.name(49), "markdown");
        assert_eq!(cat.name(50), "matlab");
        assert_eq!(cat.name(51), "maxima");
        assert_eq!(cat.name(52), "metapost");
        assert_eq!(cat.name(53), "mmixal");
        assert_eq!(cat.name(54), "nncrontab");
        assert_eq!(cat.name(55), "nsis");
        assert_eq!(cat.name(56), "null");
        assert_eq!(cat.name(57), "octave");
        assert_eq!(cat.name(58), "pascal");
        assert_eq!(cat.name(59), "powerbasic");
        assert_eq!(cat.name(60), "perl");
        assert_eq!(cat.name(61), "phpscript");
        assert_eq!(cat.name(62), "PL/M");
        assert_eq!(cat.name(63), "po");
        assert_eq!(cat.name(64), "pov");
        assert_eq!(cat.name(65), "powershell");
        assert_eq!(cat.name(66), "props");
        assert_eq!(cat.name(67), "ps");
        assert_eq!(cat.name(68), "purebasic");
        assert_eq!(cat.name(69), "python");
        assert_eq!(cat.name(70), "r");
        assert_eq!(cat.name(71), "registry");
        assert_eq!(cat.name(72), "ruby");
        assert_eq!(cat.name(73), "rust");
        assert_eq!(cat.name(74), "sas");
        assert_eq!(cat.name(75), "sinex");
        assert_eq!(cat.name(76), "smalltalk");
        assert_eq!(cat.name(77), "SML");
        assert_eq!(cat.name(78), "sorcins");
        assert_eq!(cat.name(79), "specman");
        assert_eq!(cat.name(80), "spice");
        assert_eq!(cat.name(81), "sql");
        assert_eq!(cat.name(82), "srec");
        assert_eq!(cat.name(83), "stata");
        assert_eq!(cat.name(84), "fcST");
        assert_eq!(cat.name(85), "TACL");
        assert_eq!(cat.name(86), "TAL");
        assert_eq!(cat.name(87), "tcl");
        assert_eq!(cat.name(88), "tehex");
        assert_eq!(cat.name(89), "tex");
        assert_eq!(cat.name(90), "toml");
        assert_eq!(cat.name(91), "vb");
        assert_eq!(cat.name(92), "vbscript");
        assert_eq!(cat.name(93), "verilog");
        assert_eq!(cat.name(94), "vhdl");
        assert_eq!(cat.name(95), "x12");
        assert_eq!(cat.name(96), "xml");
        assert_eq!(cat.name(97), "yaml");
        assert_eq!(
            cat.find_by_id(constants::SCLEX_BASH)
                .map(|lm| lm.language_name),
            Some("bash")
        );
        assert_eq!(
            cat.find_by_id(constants::SCLEX_BATCH)
                .map(|lm| lm.language_name),
            Some("batch")
        );
        assert_eq!(
            cat.find_by_id(constants::SCLEX_CPP)
                .map(|lm| lm.language_name),
            Some("cpp")
        );
        assert_eq!(
            cat.find_by_id(constants::SCLEX_CPPNOCASE)
                .map(|lm| lm.language_name),
            Some("cppnocase")
        );
        assert_eq!(
            cat.find_by_id(constants::SCLEX_JSON)
                .map(|lm| lm.language_name),
            Some("json")
        );
        assert_eq!(
            cat.find_by_id(constants::SCLEX_PYTHON)
                .map(|lm| lm.language_name),
            Some("python")
        );
        assert_eq!(
            cat.find_by_id(constants::SCLEX_SQL)
                .map(|lm| lm.language_name),
            Some("sql")
        );
        assert!(cat.find_by_id(9999).is_none());
    }

    #[test]
    fn create_lexer_by_name_and_id() {
        assert!(create_lexer("cpp").is_some());
        assert!(create_lexer("python").is_some());
        assert!(create_lexer("json").is_some());
        assert!(create_lexer("bash").is_some());
        assert!(create_lexer("batch").is_some());
        assert!(create_lexer("pascal").is_some());
        assert!(create_lexer("powershell").is_some());
        assert!(create_lexer("vb").is_some());
        assert!(create_lexer("vbscript").is_some());
        assert!(create_lexer("sql").is_some());
        assert!(create_lexer("toml").is_some());
        assert!(create_lexer("nosuchlexer").is_none());
        assert_eq!(lexer_name_from_id(constants::SCLEX_PYTHON), Some("python"));
        assert_eq!(lexer_name_from_id(5555), None);
    }
}
