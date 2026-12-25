//! A test, or a value, in the header of a loop of another language, as Laros writes it.

use std::ops::Range;

use crate::parser::Parser;

use super::MAX_LIST_CHARS;
use super::membership::{InLaros, both_ways_in_laros};
use super::numbers::{UNKNOWN, bound};
use super::operators::{operator_in_laros, operators_in_laros};
use super::pieces::{Kind, Tokens};

/// The operators that compare two values.
const COMPARES: [&str; 9] = ["<=", ">=", "==", "!=", "===", "!==", "<>", "<", ">"];

/// `while (n < 3) { … }` for Go's `for n < 3 { … }`, whose `header` tests a value. `None` for one that
/// shows no test, or that Laros may write some other way, and for one that has a loop's words.
pub(crate) fn while_instead(p: &Parser<'_>, header: Tokens<'_, '_>) -> Option<String> {
    const JOINS: [&str; 6] = ["!", "&&", "||", "not", "and", "or"];
    let is_test = header.holds(&COMPARES) || header.holds(&JOINS) || header.is(&["true"]);
    if !is_test || header.find(&["of", "in", "as"]).is_some() {
        return None;
    }
    test_in_laros(p, header).map(|test| while_line(&test))
}

/// The loop that goes on while `test` is true.
pub(super) fn while_line(test: &str) -> String {
    format!("while ({test}) {{ … }}")
}

/// [`test_in_laros`] of the code at `written`.
pub(crate) fn test_at(p: &mut Parser<'_>, written: Range<usize>) -> Option<String> {
    let pieces = p.pieces_in(written);
    test_in_laros(p, Tokens::of(&pieces))
}

/// [`both_ways_in_laros`] of the code at `written`.
pub(crate) fn test_both_ways_at(p: &mut Parser<'_>, written: Range<usize>) -> Option<[InLaros; 2]> {
    let both = both_ways_in_laros(Tokens::of(&p.pieces_in(written)))?;
    both.iter()
        .all(|test| is_shown(p, &test.code))
        .then_some(both)
}

/// `written`, a test, as Laros writes it: `i < todos.length` for Go's `i < len(todos)`. `None` when
/// Laros may write it some other way.
pub(super) fn test_in_laros(p: &Parser<'_>, written: Tokens<'_, '_>) -> Option<String> {
    if opens_type_args(written) {
        return None;
    }
    let test = of_bounds(written).or_else(|| operators_in_laros(written))?;
    is_shown(p, &test).then_some(test)
}

/// `written` when it compares two values that a loop [counts](bound) from or to.
fn of_bounds(written: Tokens<'_, '_>) -> Option<String> {
    let at = written.find(&COMPARES)?;
    let (left, right) = written.around(at);
    let (left, right) = (bound(left), bound(right));
    if left == UNKNOWN || right == UNKNOWN {
        return None;
    }
    let is_null = matches!(right.as_str(), "undefined" | "nil" | "nullptr" | "NULL");
    let right = if is_null { "null" } else { &right };
    let compare = operator_in_laros(&written.0[at]);
    Some(format!("{left} {compare} {right}"))
}

/// `written`, a value that a counter starts at or changes by, as Laros writes it. `…` when Laros may
/// write it some other way.
pub(super) fn value_in_laros(p: &Parser<'_>, written: Tokens<'_, '_>) -> String {
    let number = bound(written);
    if number != UNKNOWN && is_shown(p, &number) {
        return number;
    }
    let value = written.written();
    if is_shown(p, &value) {
        value
    } else {
        UNKNOWN.to_owned()
    }
}

/// Whether a message shows `code`: it's short, and right in Laros.
fn is_shown(p: &Parser<'_>, code: &str) -> bool {
    code.chars().count() <= MAX_LIST_CHARS && p.kind_of_inserted(code).is_some()
}

/// Whether `test` starts with a type and what it holds, `List<string>`, or what's written of that so
/// far, `(List<string`: a comparison has a space before its `<`. A constant may have none, as in
/// `MAX<3`, but no type holds a number. A type behind an `is` is part of a test.
fn opens_type_args(test: Tokens<'_, '_>) -> bool {
    let Some(open) = test.0.iter().position(|piece| piece.text() == "<") else {
        return false;
    };
    let text_at = |back: usize| Some(test.0[open.checked_sub(back)?].text());
    let is_type = text_at(1).is_some_and(|ty| ty.starts_with(|c: char| c.is_ascii_uppercase()));
    if matches!(text_at(2), Some("is" | "instanceof")) {
        return false;
    }
    let is_number = |text: &str| text.starts_with(|c: char| c.is_ascii_digit());
    let held = test.0.get(open + 1);
    is_type
        && test.0[open].blanks().is_empty()
        && held.is_none_or(|held| held.kind != Kind::Word || !is_number(held.text()))
}
