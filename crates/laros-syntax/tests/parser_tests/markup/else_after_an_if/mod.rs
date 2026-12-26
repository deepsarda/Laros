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
mod stays_text;
mod without_its_if;

use laros_diagnostics::{NoteId, messages::S020};

use super::braces_in_text::{bare, unmark};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, at, check, diag};

/// The error over `condition`, the one of an `if` behind an `else` that lacks its parentheses. That `if` is
/// code's own, and so is the error.
pub(super) fn if_without_parentheses(input: &str, condition: &str) -> Diag {
    let behind = at(input, "if ", input.matches("if ").count() - 1).end;
    let start = behind + at(&input[behind..], condition, 0).start;
    let found = condition.split([' ', '.', '(']).next().unwrap_or_default();
    diag(
        S020 {
            expected: NoteId::Quoted.with(["("]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::WriteInstead.with([format!("if ({condition}) {{ … }}")]),
        },
        start..start + condition.len(),
        condition,
    )
}

/// The error of an `else` that ends at `behind` and has `found` where its `{` goes.
pub(super) fn no_braces(behind: usize, found: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with(["{"]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::AddHere.with([NoteId::Quoted.with(["{"])]),
        },
        behind..behind,
        "",
    )
}

/// What's wrong with `word` in the `§` of `text`, if anything, where it's text: the tree isn't the one
/// that a word of nothing but `x` has there, or there's another error than those at the bare braces
/// behind it. These stand between `«` and `»`, or for a block with an `if` before it, that word does.
/// With real braces in their place there's none.
pub(super) fn not_text(text: &str, word: &str) -> Option<String> {
    let as_marked = not_text_beside(text, word);
    let mut real = text.replace("«{", "\\{").replace("}»", "\\}");
    if let Some((before, block)) = real.split_once("«if» (c) {") {
        real = format!("{before}if (c) \\{{{}", block.replacen('}', "\\}", 1));
    }
    as_marked.or_else(|| not_text_beside(&real, word))
}

fn not_text_beside(text: &str, word: &str) -> Option<String> {
    let any_word = "x".repeat(word.len());
    let read = |word: &str| {
        let (input, marks) = unmark(&text.replace('§', word));
        let expected: Vec<Diag> = marks
            .into_iter()
            .map(|mark| match input[mark.clone()].strip_prefix("{ ") {
                Some(name) => {
                    let inserted = format!("@{{{}}}", name.trim_end_matches(" }"));
                    bare(&input, mark).not_safe(&inserted)
                }
                None => bare(&input, mark),
            })
            .collect();
        (check(Entry::Content, &input), expected)
    };
    let (written, expected) = read(word);
    let (meant, beside_any_word) = read(&any_word);
    assert_eq!(meant.diags, beside_any_word, "{text:?}");
    let as_text: Vec<String> = without_trivia(&meant.root())
        .iter()
        .map(|line| line.replace(&any_word, word))
        .collect();
    let is_text = written.diags == expected && without_trivia(&written.root()) == as_text;
    (!is_text).then(|| format!("{word} in {text:?}\n  {:?}", written.diags))
}
