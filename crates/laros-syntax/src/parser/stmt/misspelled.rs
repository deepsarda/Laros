//! A keyword spelled wrong where it starts a statement or a declaration: `retrun a`, `whlie (a) {
//! … }`, `recrod Todo { … }` (Language specification → Statements → Statements of other
//! languages).
//!
//! Any other word is a name, and a person's own may be a letter away from a keyword. So a word is looked
//! up **only where Laros can't read the line on from a name**, which [`shape_behind`] tells. It's
//! one error at the word, which is then read as the keyword, so what the statement holds has only
//! the mistakes of its own.

use laros_diagnostics::words;
use laros_diagnostics::{messages::S189, nearest_name};

use crate::SyntaxKind;
use crate::parser::closes::continues_value;
use crate::parser::foreign::{laros_name_of, type_in_code_at};
use crate::parser::stmt::block_below::has_block;
use crate::parser::stmt::{StmtList, ends_line, junk, parens};
use crate::parser::{Parser, expr};

/// Where a misspelled keyword may stand, which says what keywords it can be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KeywordPlace {
    /// At the start of a statement in such a list.
    Statement(StmtList),
    /// At the start of a declaration of a file or a store.
    Declaration,
    /// Where only functions stand.
    Function,
    /// Where a value starts.
    Value,
}

/// What stands behind a word on its line that Laros can't read on with from a name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    /// Parentheses and a block: `while (a) { … }`.
    Header,
    /// Braces: `effect { … }`, `import { a } from "…"`.
    Braces,
    /// A word, or what else starts a value or a type: `return a`, `record Todo { … }`.
    Word,
}

/// The keywords that something follows, and what. One that stands alone, like `break`, reads as a
/// name, so only name lookup can tell a misspelling of it.
const KEYWORDS: [(&str, Shape); 50] = [
    ("if", Shape::Header),
    ("while", Shape::Header),
    ("match", Shape::Header),
    ("for", Shape::Header),
    ("every", Shape::Header),
    ("after", Shape::Header),
    ("everyFrame", Shape::Header),
    ("else", Shape::Braces),
    ("effect", Shape::Braces),
    ("head", Shape::Braces),
    ("style", Shape::Braces),
    ("config", Shape::Braces),
    ("tokens", Shape::Braces),
    ("messages", Shape::Braces),
    ("import", Shape::Braces),
    ("return", Shape::Braces),
    ("return", Shape::Word),
    ("raise", Shape::Word),
    ("await", Shape::Word),
    ("assert", Shape::Word),
    ("provide", Shape::Word),
    ("mock", Shape::Word),
    ("after", Shape::Word),
    ("mut", Shape::Word),
    ("derived", Shape::Word),
    ("source", Shape::Word),
    ("mount", Shape::Word),
    ("url", Shape::Word),
    ("local", Shape::Word),
    ("ref", Shape::Word),
    ("function", Shape::Word),
    ("import", Shape::Word),
    ("export", Shape::Word),
    ("expose", Shape::Word),
    ("component", Shape::Word),
    ("page", Shape::Word),
    ("layout", Shape::Word),
    ("newtype", Shape::Word),
    ("record", Shape::Word),
    ("interface", Shape::Word),
    ("store", Shape::Word),
    ("theme", Shape::Word),
    ("union", Shape::Word),
    ("impl", Shape::Word),
    ("collection", Shape::Word),
    ("session", Shape::Word),
    ("tag", Shape::Word),
    ("cookie", Shape::Word),
    ("metric", Shape::Word),
    ("test", Shape::Word),
];

/// Reads the word at the cursor as the keyword it misspells, with its one error, if it stands at
/// `place` where Laros can't read the line on from a name.
pub(crate) fn read_misspelled_keyword(p: &mut Parser<'_>, place: KeywordPlace) {
    let written = p.current_text();
    let all = KEYWORDS.iter().map(|&(keyword, _)| keyword);
    // Nearly every other word stops here, before the text after it is read.
    if !p.at(SyntaxKind::NAME) || misspelled(written, all).is_none() {
        return;
    }
    let Some(shape) = shape_behind(p, place) else {
        return;
    };
    let in_test = p.test_stmts();
    let possible = KEYWORDS.iter().filter(|&&(keyword, has)| {
        has == shape
            && match keyword {
                "assert" | "provide" | "mock" => in_test,
                "if" | "match" | "every" | "after" | "everyFrame" => {
                    place != KeywordPlace::Function
                }
                "function" => place != KeywordPlace::Value,
                _ => !matches!(place, KeywordPlace::Function | KeywordPlace::Value),
            }
    });
    if let Some(keyword) = nearest(written, possible.map(|&(keyword, _)| keyword)) {
        read_as(p, keyword);
    }
}

/// What stands behind the word at the cursor, where Laros can't read the line on with it: `a(b) {`, `a {`
/// and `a b`, and not `a(b)`, `a.b` or `a = b`. In a list of statements that produce markup, a line of
/// words is text.
fn shape_behind(p: &mut Parser<'_>, place: KeywordPlace) -> Option<Shape> {
    if p.nth_break_before(1) || !is_apart_from_next(p, 0) {
        return None;
    }
    let next = p.nth(1);
    if next == SyntaxKind::L_PAREN && has_block(p, 0) {
        return Some(Shape::Header);
    }
    // `Todo { … }` makes a record, and `Todo a` declares one. In `Page Home() {` only the case is wrong.
    let names_one = place == KeywordPlace::Declaration && starts_uppercase(p.nth_text(1));
    if starts_uppercase(p.current_text()) && !names_one {
        return None;
    }
    if next == SyntaxKind::L_BRACE {
        return Some(Shape::Braces);
    }
    let is_word =
        next.is_reserved_keyword() && !matches!(next, SyntaxKind::KW_IS | SyntaxKind::KW_ELSE);
    let is_star = next == SyntaxKind::STAR && place == KeywordPlace::Declaration; // `import * as a`
    if !is_word && !is_star && next != SyntaxKind::NAME && !starts_value_after_word(p, 1) {
        return None;
    }
    let is_text = place == KeywordPlace::Statement(StmtList::UiBody)
        && junk::at_text_line(p)
        && (ends_line(p, 2) || !starts_uppercase(p.nth_text(1)));
    (!is_text).then_some(Shape::Word)
}

/// Reads the word at the cursor, after the block of an `if` or the value of one, as the `else` it
/// misspells, with its one error.
pub(crate) fn read_misspelled_else(p: &mut Parser<'_>) {
    let goes_on = matches!(p.nth(1), SyntaxKind::L_BRACE | SyntaxKind::KW_IF)
        || starts_value_after_word(p, 1);
    if goes_on && !p.nth_break_before(1) {
        read_misspelled_word(p, "else");
    }
}

/// Reads the word at the cursor as the `keyword` that must stand there, if it's one of its
/// misspellings, with its one error.
pub(crate) fn read_misspelled_word(p: &mut Parser<'_>, keyword: &'static str) {
    if p.at(SyntaxKind::NAME) && misspelled(p.current_text(), [keyword]).is_some() {
        read_as(p, keyword);
    }
}

/// Reads the word at the cursor as the `keyword` it misspells, with its one error. It may be the name of
/// something that's missing, so the quick fix isn't safe.
fn read_as(p: &mut Parser<'_>, keyword: &'static str) {
    let word = p.current_range();
    let message = S189 {
        found: p.current_text(),
        near: keyword,
    };
    p.error_with_unsafe_fix(message, word, word, keyword);
    p.read_word_as(keyword);
}

/// The one of `keywords` that `written` is a misspelling of. A keyword itself is none, nor is a word
/// of another language: that has an error of its own. `Record` is a type there, and no type stands where
/// only its case is wrong.
fn misspelled(
    written: &str,
    keywords: impl IntoIterator<Item = &'static str>,
) -> Option<&'static str> {
    let near = nearest(written, keywords)?;
    let is_known = is_keyword(written)
        || laros_name_of(written).is_some()
        || (!starts_uppercase(written)
            && words::all().any(|(_, row)| row.words.contains(&written)));
    (!is_known).then_some(near)
}

/// Whether `word` is a keyword that something follows.
pub(super) fn is_keyword(word: &str) -> bool {
    KEYWORDS.iter().any(|&(keyword, _)| keyword == word)
}

/// The one of `keywords` that `written` is a misspelling of. A name that starts uppercase is a
/// type, unless only its case is wrong.
pub(super) fn nearest(
    written: &str,
    keywords: impl IntoIterator<Item = &'static str>,
) -> Option<&'static str> {
    if starts_uppercase(written) {
        return keywords
            .into_iter()
            .find(|keyword| keyword.eq_ignore_ascii_case(written));
    }
    nearest_name(written, keywords)
}

fn starts_uppercase(word: &str) -> bool {
    word.starts_with(|c: char| c.is_ascii_uppercase())
}

/// Whether only blanks and comments stand between the word at lookahead token `n` and the next token. A
/// character that no code holds, like a zero-width space, cuts a word in two, and has its own error.
fn is_apart_from_next(p: &mut Parser<'_>, n: usize) -> bool {
    let between = p.nth_range(n).end()..p.nth_range(n + 1).start();
    let between = &p.text()[usize::from(between.start)..usize::from(between.end)];
    between.is_empty() || between.contains([' ', '\t', '<'])
}

/// Whether lookahead token `n`, straight after a word on its line, starts a value, and goes on from
/// that word as it would from no name.
pub(crate) fn starts_value_after_word(p: &mut Parser<'_>, n: usize) -> bool {
    let kind = p.nth(n);
    match kind {
        // `a b = 1` declares a `b`, and `a and b` has an operator of another language.
        SyntaxKind::NAME => {
            (p.nth(n + 1) != SyntaxKind::EQ || p.nth_break_before(n + 1))
                && !expr::is_infix_word(p, n)
        }
        SyntaxKind::LT => junk::at_tag_after_word(p, n) || junk::at_component_after_word(p, n),
        SyntaxKind::BANG | SyntaxKind::BAD_STRING => !p.nth_is_contiguous_with_prev(n),
        SyntaxKind::KW_AWAIT => true,
        // `number.parse(a)`
        SyntaxKind::KW_STRING | SyntaxKind::KW_NUMBER | SyntaxKind::KW_BOOLEAN => {
            p.nth(n + 1) == SyntaxKind::DOT
        }
        // A call goes on from a name, and a lambda from none.
        SyntaxKind::L_PAREN => {
            parens::after_parens(p, n).is_some_and(|after| after.kind == SyntaxKind::FAT_ARROW)
        }
        SyntaxKind::L_BRACE
        | SyntaxKind::AT_BRACE
        | SyntaxKind::PLACEHOLDER
        | SyntaxKind::KW_FUNCTION => false,
        _ => expr::is_primary_start(kind) && !continues_value(kind, false),
    }
}

/// Whether the parentheses after the word at the cursor hold a function's parameter: `(string a)`.
pub(super) fn holds_parameter(p: &mut Parser<'_>) -> bool {
    type_in_code_at(p, 2).is_some_and(|ty| {
        p.nth(ty.end) == SyntaxKind::NAME
            && matches!(p.nth(ty.end + 1), SyntaxKind::COMMA | SyntaxKind::R_PAREN)
    })
}

#[cfg(test)]
mod tests;
