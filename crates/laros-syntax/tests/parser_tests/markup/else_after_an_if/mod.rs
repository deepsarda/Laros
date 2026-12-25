//! What `else` means in markup: "The word `else` after the `}` of an `@if`'s block, with nothing
//! but spaces, line breaks and comments between, is always this `else`, so one without its
//! braces, or with an `if` whose condition has no parentheses, is an error, never text on the
//! page. To show the word there, write `@{"else"}`. Anywhere else in markup, `else` is text.
//! `@else` is an error" (Language specification → Markup → Modes → Back to code with @).

mod after_the_last_else;
mod at_else;
mod broken;
mod continues;
mod correct_words;
mod if_before_a_comment_of_another_language;
mod misspelled;
mod stays_text;
mod without_its_if;

use crate::reads_as::without_trivia;
use crate::{Entry, check};

/// What's wrong with `word` in the `§` of `text`, if anything, where it's text: there's an error, or
/// the tree isn't the one that a word of nothing but `x` has there.
pub(super) fn not_text(text: &str, word: &str) -> Option<String> {
    let any_word = "x".repeat(word.len());
    let written = check(Entry::Content, &text.replace('§', word));
    let meant = check(Entry::Content, &text.replace('§', &any_word));
    assert_eq!(meant.diags, [], "{text:?}");
    let as_text: Vec<String> = without_trivia(&meant.root())
        .iter()
        .map(|line| line.replace(&any_word, word))
        .collect();
    let is_text = written.diags.is_empty() && without_trivia(&written.root()) == as_text;
    (!is_text).then(|| format!("{word} in {text:?}\n  {:?}", written.diags))
}
