//! Small list membership helpers.
//!
//! Port of Lexilla's `InList.cxx` for checking values against inline lists.

use crate::character_set::equal_case_insensitive;

/// Whether `value` equals one of the elements of `list`.
#[must_use]
pub fn in_list(value: &str, list: &[&str]) -> bool {
    list.contains(&value)
}

/// Whether `value` equals one of the elements of `list`, ASCII case-insensitively.
#[must_use]
pub fn in_list_case_insensitive(value: &str, list: &[&str]) -> bool {
    list.iter()
        .any(|element| equal_case_insensitive(value, element))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic() {
        assert!(in_list("dog", &["cat", "dog", "frog"]));
        assert!(!in_list("fly", &["cat", "dog", "frog"]));
        assert!(in_list_case_insensitive("DOG", &["cat", "dog", "frog"]));
        assert!(!in_list_case_insensitive("fly", &["cat", "dog", "frog"]));
    }
}
