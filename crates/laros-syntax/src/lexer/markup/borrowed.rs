//! Words that start a construct in other template languages, like `@foreach (…) {` and `@switch (…)
//! {` (Language specification → Markup → Modes → Back to code with @, rule 3). Each is one error,
//! which says what Laros has, and is read as that.
//!
//! Any word may follow an `@` in text, so it's one of these only with parentheses and a `{` after
//! it on its line.

use laros_diagnostics::{Arg, Code, Diagnostic, NoteId};

use crate::SyntaxKind;
use crate::lexer::Src;
use crate::loop_text::{
    InLaros, LoopStart, advice_for, is_path, operators_in_laros, opposite_search,
};

use super::at_keyword::{ends_at_keyword, header_before_block, own_or, test_or};

/// Each word, and the token it's read as.
const WORDS: [(&str, SyntaxKind); 4] = [
    ("foreach", SyntaxKind::AT_FOR),
    ("while", SyntaxKind::AT_IF),
    ("switch", SyntaxKind::AT_MATCH),
    ("unless", SyntaxKind::AT_IF),
];

/// `else if` as other languages write it, in one word.
const ELSE_IFS: [&str; 3] = ["elseif", "elsif", "elif"];

/// The token of the word at the `@` at `offset`, its length, and its error.
pub(super) fn check_borrowed(
    src: Src<'_>,
    offset: usize,
) -> Option<(SyntaxKind, usize, Option<Diagnostic>)> {
    let rest = &src.text[offset + 1..];
    let (word, kind, instead) = if let Some(else_if) = one_word_else_if(rest) {
        (else_if.word, SyntaxKind::AT_IF, else_if.instead())
    } else {
        let whole_word =
            |&(word, _): &(&str, SyntaxKind)| rest.strip_prefix(word).is_some_and(ends_at_keyword);
        let (word, kind) = WORDS.into_iter().find(whole_word)?;
        let own = header_before_block(&rest[word.len()..])?;
        (word, kind, instead_of(word, own))
    };
    let end = offset + 1 + word.len();
    let error = src.error(Code::S159, offset, end, [src.quote(offset, end), instead]);
    Some((kind, 1 + word.len(), Some(error)))
}

/// The advice to write what Laros has in place of `word` with the header `own`.
fn instead_of(word: &str, own: &str) -> Arg {
    if word == "foreach"
        && let Some(advice) = advice_for(LoopStart::MARKUP, own)
    {
        return advice;
    }
    match word {
        // Markup repeats what it shows for the items of a list alone.
        "foreach" | "while" => {
            let example = Arg::Text(LoopStart::MARKUP.example().into());
            Arg::Note(NoteId::WriteInstead, [example].into())
        }
        "switch" => test_or("@match", own, "x").write_instead("@match"),
        _ => negated(own).write_instead("@if"),
    }
}

/// The test that's true where `own` isn't.
fn negated(own: &str) -> InLaros {
    if let Some(opposite) = opposite_search(own) {
        return opposite;
    }
    let Some(own) = operators_in_laros(own) else {
        return InLaros::unknown();
    };
    let own = own.as_str();
    let opposite = if own.is_empty() {
        "!a".to_owned()
    } else if is_path(own) {
        format!("!{own}")
    } else if let Some(own) = own.strip_prefix('!').filter(|own| is_path(own)) {
        own.to_owned()
    } else {
        format!("!({})", own_or(own, "a"))
    };
    opposite.into()
}

/// An `elseif (b) {`, with an `@` before it or, after an `@if`'s block, without.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ElseIf<'a> {
    pub(crate) word: &'static str,
    /// What its parentheses hold, as the advice shows it.
    pub(crate) own: &'a str,
}

impl ElseIf<'_> {
    /// The advice to write what Laros has instead.
    pub(crate) fn instead(self) -> Arg {
        test_or("if", self.own, "b").write_instead("else if")
    }
}

/// The `elseif`, `elsif` or `elif` that `text` starts with, as a word of its own.
pub(crate) fn else_if_word(text: &str) -> Option<&'static str> {
    let whole_word = |word: &&str| text.strip_prefix(*word).is_some_and(ends_at_keyword);
    ELSE_IFS.into_iter().find(whole_word)
}

/// The `elseif (b) {` that `text` starts with, on one line.
pub(crate) fn one_word_else_if(text: &str) -> Option<ElseIf<'_>> {
    let word = else_if_word(text)?;
    let own = header_before_block(&text[word.len()..])?;
    Some(ElseIf { word, own })
}
