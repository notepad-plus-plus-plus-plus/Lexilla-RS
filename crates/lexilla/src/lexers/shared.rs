//! Helpers shared between lexer implementations.

use crate::character_set::CharacterSet;
use crate::lex_accessor::LexAccessor;
use crate::word_list::WordList;

/// Whether the word starting at `current_pos` is in `keyword_list`
/// (`IsNextWordInList` in LexJSON): collects up to `max_len` word characters
/// then tests membership.
pub(crate) fn is_next_word_in_list(
    keyword_list: &WordList,
    word_set: &CharacterSet,
    current_pos: usize,
    styler: &mut LexAccessor<'_>,
    max_len: usize,
) -> bool {
    let curr_pos = current_pos as isize;
    let mut word = Vec::with_capacity(max_len);
    for i in 0..max_len {
        let ch = styler.safe_get_char_at(curr_pos + i as isize, b' ');
        if !word_set.contains_byte(ch) {
            break;
        }
        word.push(ch);
    }
    keyword_list.in_list(&word)
}
