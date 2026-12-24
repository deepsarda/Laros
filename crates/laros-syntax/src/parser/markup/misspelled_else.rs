//! A misspelling of the `else` after an `@if`'s block, or another language's word for it: `esle { … }`,
//! `Else { … }`, `elif { … }` (Language specification → Markup → Modes → Back to code with @, rule 2).
//!
//! What stands there may be text, so it's one of these only with a block after it, which may start on
//! a later line, as an `else`'s may: `also { this }` and `esle` alone are text.

use crate::SyntaxKind;
use crate::lexer::{ELSE_IFS, ends_at_keyword};
use crate::parser::Parser;
use crate::parser::stmt::{misspells_else, misspells_else_if};

use super::borrowed::parens_before_block;
use super::if_chain::ElseWord;

/// The word at byte `start` of the text after an `@if`'s block, or after an `@` there, when it's meant
/// for an `else` and goes on as one: with a block, or with an `if` or parentheses and then a block.
///
/// Only its text is looked at until it is one: the code lexer would read far into text like a `/*`.
pub(super) fn misspelled_else_at(p: &mut Parser<'_>, start: usize) -> Option<ElseWord> {
    let text = p.text_in_reach();
    let has_at = text[start..].starts_with('@');
    let word_at = start + usize::from(has_at);
    let letters = text[word_at..].bytes().take_while(u8::is_ascii_alphabetic);
    let after = word_at + letters.count();
    let is_whole =
        ends_at_keyword(&text[after..]) && !text[after..].starts_with(char::is_alphanumeric);
    if !is_whole {
        return None;
    }
    let word = &text[word_at..after];
    let is_else = misspells_else(word);
    let is_else_if = ELSE_IFS.contains(&word);
    if !is_else && !is_else_if && !misspells_else_if(word) {
        return None;
    }
    let next = p.blanks_end(after);
    let rest = &text[next..];
    let found = if rest.starts_with('(') {
        // Whatever it's a misspelling of, its condition says that an `else if` is meant.
        let header = Some(parens_before_block(p, next)?);
        ElseWord::ElseIf { header }
    } else if rest.starts_with('{') && is_else_if {
        ElseWord::ElseIfAlone
    } else if is_else && (rest.starts_with('{') || has_if_with_block(p, next, has_at)) {
        ElseWord::Misspelled
    } else {
        return None;
    };
    (p.raw_token(usize::from(has_at)).0 == SyntaxKind::NAME).then_some(found)
}

/// Whether an `if` with parentheses and a block stands at byte `at`. After a word with an `@` of its
/// own, an `@if` does too, and its `@` has its own error. After any other word it starts the next
/// `@if` of the markup, and the word is text: `ease @if (b) { … }`.
fn has_if_with_block(p: &Parser<'_>, at: usize, after_at: bool) -> bool {
    let rest = &p.text_in_reach()[at..];
    let keyword = rest.strip_prefix('@').filter(|_| after_at).unwrap_or(rest);
    let after = keyword
        .strip_prefix("if")
        .filter(|after| ends_at_keyword(after));
    after.is_some_and(|after| parens_before_block(p, at + rest.len() - after.len()).is_some())
}
