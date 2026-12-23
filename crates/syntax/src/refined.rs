//! The refined-mode lexer surface.
//!
//! Refined mode is the same lexer implementations as the classic catalogue
//! with the reference's documented bugs and quirks engineered out — the
//! opt-in counterpart of classic mode, which reproduces them by contract.
//! Every refined divergence is a branch point inside the shared
//! implementation, dual-tested (classic == pinned reference bytes, refined
//! == the documented improvement), and listed with rationale in
//! `docs/compatibility.md`. Nothing a host can observe in classic mode
//! changes; refined mode is never the default and is not exposed through
//! the frozen classic C ABI (an additive v2 surface is a Phase 7 decision).
//!
//! This module contributes the cross-cutting divergence: **strict property
//! diagnostics**. The reference's lexers accept and silently store unknown
//! property names; refined mode keeps that storage behaviour (lexers that
//! read arbitrary properties keep working) but records each unknown name
//! as a [`PropertyDiagnostic`] the host can inspect.

use crate::lexer_module::Lexer5;

/// A property diagnostic recorded by a refined lexer.
///
/// Recording one does not change behaviour: the value is still stored
/// exactly as the reference stores it; the host only gains the ability to
/// see that the lexer never declared (and will never read) that name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyDiagnostic {
    /// The property name that the lexer does not declare.
    pub key: String,
    /// The value that was set for it (and stored anyway).
    pub value: Vec<u8>,
    /// The lexer the property was set on.
    pub lexer: String,
}

impl std::fmt::Display for PropertyDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "lexer {}: unknown property {:?} (value stored but never read)",
            self.lexer, self.key
        )
    }
}

/// A lexer created in refined mode: [`Lexer5`] by delegation, plus the
/// property-diagnostics surface.
///
/// Created with [`crate::create_lexer_refined`]. The wrapper type carries
/// the diagnostics; `Box::new(refined)` still works wherever a
/// `Box<dyn Lexer5>` is expected (the diagnostics surface is then simply
/// inaccessible, not gone).
pub struct RefinedLexer {
    inner: Box<dyn Lexer5>,
    known_properties: Vec<String>,
    lexer_name: String,
    diagnostics: Vec<PropertyDiagnostic>,
}

impl RefinedLexer {
    /// Wrap a freshly created (classic-constructed) instance, capturing
    /// its declared property names for the diagnostics check.
    pub fn new(mut inner: Box<dyn Lexer5>) -> Self {
        let lexer_name = inner.get_name();
        let known_properties = inner
            .property_names()
            .split('\n')
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .collect();
        Self {
            inner,
            known_properties,
            lexer_name,
            diagnostics: Vec::new(),
        }
    }

    /// Take the diagnostics recorded since the last call.
    ///
    /// The reference's `SetProperty` returns only whether a name was known;
    /// a host wanting the unknown names had to diff `PropertyNames`
    /// against its own configuration by hand. Refined mode collects them.
    pub fn take_diagnostics(&mut self) -> Vec<PropertyDiagnostic> {
        std::mem::take(&mut self.diagnostics)
    }

    /// The wrapped lexer's name.
    pub fn name(&self) -> &str {
        &self.lexer_name
    }
}

impl Lexer5 for RefinedLexer {
    fn property_names(&mut self) -> String {
        self.inner.property_names()
    }

    fn property_type(&mut self, name: &str) -> i32 {
        self.inner.property_type(name)
    }

    fn describe_property(&mut self, name: &str) -> String {
        self.inner.describe_property(name)
    }

    fn property_set(&mut self, key: &str, val: &[u8]) -> isize {
        let result = self.inner.property_set(key, val);
        if !self.known_properties.iter().any(|k| k == key) {
            self.diagnostics.push(PropertyDiagnostic {
                key: key.to_string(),
                value: val.to_vec(),
                lexer: self.lexer_name.clone(),
            });
        }
        result
    }

    fn property_get(&mut self, key: &str) -> Vec<u8> {
        self.inner.property_get(key)
    }

    fn describe_word_list_sets(&mut self) -> String {
        self.inner.describe_word_list_sets()
    }

    fn word_list_set(&mut self, n: i32, wl: &[u8]) -> isize {
        self.inner.word_list_set(n, wl)
    }

    fn lex(
        &mut self,
        start_pos: usize,
        length_doc: isize,
        init_style: i32,
        doc: &mut dyn crate::document::Document,
    ) {
        self.inner.lex(start_pos, length_doc, init_style, doc)
    }

    fn fold(
        &mut self,
        start_pos: usize,
        length_doc: isize,
        init_style: i32,
        doc: &mut dyn crate::document::Document,
    ) {
        self.inner.fold(start_pos, length_doc, init_style, doc)
    }

    fn private_call(&mut self, operation: i32, pointer: usize) -> usize {
        self.inner.private_call(operation, pointer)
    }

    fn line_end_types_supported(&mut self) -> i32 {
        self.inner.line_end_types_supported()
    }

    fn allocate_sub_styles(&mut self, style_base: i32, number_styles: i32) -> i32 {
        self.inner.allocate_sub_styles(style_base, number_styles)
    }

    fn sub_styles_start(&mut self, style_base: i32) -> i32 {
        self.inner.sub_styles_start(style_base)
    }

    fn sub_styles_length(&mut self, style_base: i32) -> i32 {
        self.inner.sub_styles_length(style_base)
    }

    fn style_from_sub_style(&mut self, sub_style: i32) -> i32 {
        self.inner.style_from_sub_style(sub_style)
    }

    fn primary_style_from_style(&mut self, style: i32) -> i32 {
        self.inner.primary_style_from_style(style)
    }

    fn free_sub_styles(&mut self) {
        self.inner.free_sub_styles();
    }

    fn set_identifiers(&mut self, style: i32, identifiers: &str) {
        self.inner.set_identifiers(style, identifiers);
    }

    fn distance_to_secondary_styles(&mut self) -> i32 {
        self.inner.distance_to_secondary_styles()
    }

    fn get_sub_style_bases(&mut self) -> Vec<u8> {
        self.inner.get_sub_style_bases()
    }

    fn named_styles(&mut self) -> i32 {
        self.inner.named_styles()
    }

    fn name_of_style(&mut self, style: i32) -> String {
        self.inner.name_of_style(style)
    }

    fn tags_of_style(&mut self, style: i32) -> String {
        self.inner.tags_of_style(style)
    }

    fn description_of_style(&mut self, style: i32) -> String {
        self.inner.description_of_style(style)
    }

    fn get_name(&mut self) -> String {
        self.lexer_name.clone()
    }

    fn get_identifier(&mut self) -> i32 {
        self.inner.get_identifier()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_record_unknown_but_still_store() {
        // cpp is OptionSet-backed exactly like the reference: unknown
        // names are reported (-1) and not stored; refined mode also
        // diagnoses them.
        let mut cpp = crate::create_lexer_refined("cpp").unwrap();
        assert_eq!(cpp.property_set("fold", b"1"), 0);
        assert!(cpp.take_diagnostics().is_empty());
        assert_eq!(cpp.property_set("definitely.not.a.property", b"42"), -1);
        assert_eq!(cpp.property_get("definitely.not.a.property"), b"");
        let diagnostics = cpp.take_diagnostics();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].key, "definitely.not.a.property");
        assert_eq!(diagnostics[0].value, b"42");
        assert_eq!(diagnostics[0].lexer, "cpp");
        assert!(cpp.take_diagnostics().is_empty());

        // A LexerBase-style (PropSet-backed) lexer stores every property
        // like the reference; refined mode keeps the storage and adds the
        // diagnostic.
        let mut indent = crate::create_lexer_refined("indent").unwrap();
        assert_eq!(indent.property_set("totally.unknown", b"7"), 0);
        assert_eq!(indent.property_get("totally.unknown"), b"7");
        let diagnostics = indent.take_diagnostics();
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].key, "totally.unknown");
        assert!(indent.take_diagnostics().is_empty());
    }
}
