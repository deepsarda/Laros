//! The space that an edit writes where the code beside it would join what it writes (Compiler → 12.
//! Diagnostics → What a diagnostic is): `x<>=1` becomes `x!= =1`, since `!==` would be another
//! operator, and `1@if` becomes `1 if`.
//!
//! An error is found, with its edit, before all that stands beside it is read. So [this](keep_edits_apart)
//! goes over the edits once, when the text is parsed, whoever wrote them.

use laros_base::{FilePath, TextRange, TextSize};
use laros_diagnostics::{Change, Code, Diagnostic, Place, words};

use crate::SyntaxKind;
use crate::lexer::{Mode, lex};
use crate::parser::words::row_of;

/// Writes a space into each edit of the `errors` of `text`, `file`'s, where one is needed: before what it
/// writes, or behind it.
pub(super) fn keep_edits_apart(file: &FilePath, text: &str, errors: &mut [Diagnostic]) {
    let mut changes: Vec<(TextRange, &mut String)> = errors
        .iter_mut()
        .filter(|error| !is_of_markup(error))
        .filter_map(|error| error.edit.as_mut())
        .flat_map(|edit| edit.changes.iter_mut())
        .filter_map(|change| match change {
            Change::Text {
                at,
                place: Place::Replace,
                text,
            } => Some((at.direct_range()?, text)),
            Change::Text { .. } | Change::Rename { .. } => None,
        })
        .collect();
    changes.sort_by_key(|(at, _)| (at.start(), at.end()));
    // Where the edit before ends, and what it writes there.
    let mut last: Option<(TextSize, String)> = None;
    for (at, written) in changes {
        let before = &text[..usize::from(at.start())];
        let after = first_part(&text[usize::from(at.end())..]);
        // Two edits may touch, and either may be applied alone.
        let beside = last.filter(|&(end, _)| end == at.start());
        let beside = beside.as_ref().map(|(_, written)| written.as_str());
        // A name straight before a string in backticks is its tag, as it is before one in quotes.
        let is_tagged = text[at].starts_with('`') && before.ends_with(is_in_name);
        let mut befores = [Some(before), beside].into_iter().flatten();
        let joins_before = |before| joins(file, last_part(before), first_part(written));
        let needs_space = if written == "!" {
            // The lexer reads a `!` for a `not` alike behind any value, and `""!f()` says that it's of the `""`.
            before.ends_with(may_end_value)
        } else {
            !is_tagged && befores.any(joins_before)
        };
        if needs_space {
            written.insert(0, ' ');
        }
        let before = format!("{}{written}", last_part(before));
        if joins(file, last_part(&before), after) {
            written.push(' ');
        }
        last = Some((at.end(), written.clone()));
    }
}

/// Whether the edit of `error` writes text of markup, which has no words and no operators to join: an
/// `&lt;`, an `@{name}`, a closing tag.
fn is_of_markup(error: &Diagnostic) -> bool {
    let row = row_of(error);
    row.is_some_and(|row| matches!(row.place, words::Place::MarkupWord | words::Place::PageText))
        || matches!(
            error.code(),
            Code::S015
                | Code::S061
                | Code::S075
                | Code::S082
                | Code::S083
                | Code::S122
                | Code::S123
                | Code::S191
                | Code::S193
        )
}

fn is_in_name(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether a value may end with `c`.
fn may_end_value(c: char) -> bool {
    is_in_name(c) || matches!(c, '"' | '\'' | '`' | ')' | ']' | '}' | '?')
}

/// Whether `left` and `right` are other tokens together than apart, or [one sign](are_one_sign).
fn joins(file: &FilePath, left: &str, right: &str) -> bool {
    if left.is_empty() || right.is_empty() {
        return false;
    }
    let mut apart = tokens(file, left);
    let behind = tokens(file, right);
    if are_one_sign(&apart, &behind) {
        return true;
    }
    apart.extend(behind);
    apart != tokens(file, &format!("{left}{right}"))
}

/// Whether the parser takes the last of the tokens `left` and the first of `right` as one sign where they
/// touch, as it does with `>` and `=`. The lexer keeps those apart, since a `>` may close type arguments.
/// Only the parser can tell whether it does: `f<string>=1` has some, and `f<t>=1` is two comparisons. So
/// every `>` counts as a sign here, and a space behind one that closes some is right too.
fn are_one_sign(left: &[Lexed], right: &[Lexed]) -> bool {
    let (Some(&(last, _)), Some(&(first, _))) = (left.last(), right.first()) else {
        return false;
    };
    matches!(
        (last, first),
        (SyntaxKind::GT, SyntaxKind::EQ | SyntaxKind::GT)
            | (SyntaxKind::LT, SyntaxKind::LT)
            | (SyntaxKind::MINUS, SyntaxKind::GT)
            | (SyntaxKind::COLON, SyntaxKind::EQ)
    )
}

/// The end of `text` that what's written behind it may join.
fn last_part(text: &str) -> &str {
    let is_part = part_from(text.chars().next_back());
    let part = text.chars().rev().take(LONGEST_PART);
    let len: usize = part.take_while(|&c| is_part(c)).map(char::len_utf8).sum();
    &text[text.len() - len..]
}

/// The start of `text` that what's written before it may join.
fn first_part(text: &str) -> &str {
    let is_part = part_from(text.chars().next());
    let part = text.chars().take(LONGEST_PART);
    let len: usize = part.take_while(|&c| is_part(c)).map(char::len_utf8).sum();
    &text[..len]
}

/// More characters than an operator has, and enough of a word to tell that it's one.
const LONGEST_PART: usize = 64;

/// Which characters belong to a part whose character beside the edit is `edge`: all up to a blank or a
/// quote, whose text is no code. Quotes themselves make a part too, since three of them are another sign.
fn part_from(edge: Option<char>) -> impl Fn(char) -> bool {
    let at_quote = edge == Some('"');
    move |c| {
        if at_quote {
            c == '"'
        } else {
            !c.is_whitespace() && !matches!(c, '"' | '\'' | '`')
        }
    }
}

/// A token, or a piece of what stands between two, and how long it is.
type Lexed = (SyntaxKind, TextSize);

/// What the lexer reads in the code `text`.
fn tokens(file: &FilePath, text: &str) -> Vec<Lexed> {
    let mut found = Vec::new();
    let mut at = TextSize::from(0);
    while usize::from(at) < text.len() {
        let lexed = lex(file, Mode::Code, text, at);
        let len = lexed.total_len();
        if len == TextSize::from(0) {
            break;
        }
        found.extend(lexed.trivia.iter().map(|piece| (piece.kind, piece.len)));
        if lexed.token.kind != SyntaxKind::EOF {
            found.push((lexed.token.kind, lexed.token.len));
        }
        at += len;
    }
    found
}
