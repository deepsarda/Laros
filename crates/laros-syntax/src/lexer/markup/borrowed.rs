//! Words that start a construct in other template languages, like `@foreach (…) {` and `@switch (…)
//! {` (Language specification → Markup → Modes → Back to code with @, rule 3). Each is read as what
//! Laros has for it, and the parser says so in one error.
//!
//! Any word may follow an `@` in text, so it's one of these only with parentheses and a `{` after
//! it on its line.

use crate::SyntaxKind;

use super::at_keyword::{ends_at_keyword, has_header_and_block};

/// Each word, and the token it's read as.
const WORDS: [(&str, SyntaxKind); 4] = [
    ("foreach", SyntaxKind::AT_FOR),
    ("while", SyntaxKind::AT_IF),
    ("switch", SyntaxKind::AT_MATCH),
    ("unless", SyntaxKind::AT_IF),
];

/// `else if` as other languages write it, in one word.
pub(crate) const ELSE_IFS: [&str; 3] = ["elseif", "elsif", "elif"];

/// The word of another language that starts a construct in `rest`, the text after an `@`, and the
/// token that word is read as.
pub(super) fn borrowed_word(rest: &str) -> Option<(&'static str, SyntaxKind)> {
    if let Some(word) = one_word_else_if(rest) {
        return Some((word, SyntaxKind::AT_IF));
    }
    let whole_word =
        |&(word, _): &(&str, SyntaxKind)| rest.strip_prefix(word).is_some_and(ends_at_keyword);
    let (word, kind) = WORDS.into_iter().find(whole_word)?;
    has_header_and_block(&rest[word.len()..]).then_some((word, kind))
}

/// The `elseif`, `elsif` or `elif` that `text` starts with, as a word of its own.
pub(crate) fn else_if_word(text: &str) -> Option<&'static str> {
    let whole_word = |word: &&str| text.strip_prefix(*word).is_some_and(ends_at_keyword);
    ELSE_IFS.into_iter().find(whole_word)
}

/// The same, with its parentheses and its `{` after it on one line: `elseif (b) {`.
pub(crate) fn one_word_else_if(text: &str) -> Option<&'static str> {
    let word = else_if_word(text)?;
    has_header_and_block(&text[word.len()..]).then_some(word)
}
