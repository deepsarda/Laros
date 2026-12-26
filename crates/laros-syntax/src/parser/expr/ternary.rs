//! JavaScript's `c ? a : b`, told from a `?` that passes an error up (Compiler → 10. The
//! front end → The lexers → Errors the lexer finds; Language specification → Expressions → Grammar).
//!
//! `load()?` is a whole value, and a call, an index, a `-` or a `<` may go on after it. So **the `:`
//! tells**: a value stands behind the `?`, and behind that a `:` in the same statement. No value of
//! Laros is followed by one, besides a map's key: `{ c? - a: b }` is a map whose key is `c? - a`. A blank
//! before the `?`, which only JavaScript's is written with, tells there.

use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::ahead::{code_at, is_tag_after_lt};
use crate::parser::expr::misplaced_assign::refuse_assignments;
use crate::parser::expr::operators::is_prefix_op;
use crate::parser::expr::pratt::ReadExpr;
use crate::parser::expr::{
    at_cleanup, at_line_of_its_own, atoms, parse_expr, read_value_before_choice,
};
use crate::parser::parts::end_of_unit;
use crate::parser::tag_starts::opens_element;
use crate::parser::{Nest, Parser};

/// Whether a `?` stands at the cursor, straight after a value, that is JavaScript's.
pub(crate) fn at_ternary(p: &mut Parser<'_>) -> bool {
    let next = p.nth(1);
    let starts_value =
        atoms::is_primary_start(next) || is_prefix_op(next) || next == SyntaxKind::LT;
    // The braces of `mount Chart chart = make()? cleanup { … }` aren't the value's.
    if !p.at(SyntaxKind::QUESTION) || !starts_value || at_cleanup(p, 1) {
        return false;
    }
    let after_blank = p.blank_before_current();
    let is_below = p.nth_break_before(1);
    let around = p.nest.last().map(|open| open.nest);
    let lines_end = !matches!(around, Some(Nest::Paren | Nest::Header | Nest::Bracket));
    if is_below && lines_end {
        // `load()?` at a line's end is a whole value. One written `c ?` there is most likely not, but in a
        // record the next line's `name:` is another field. In a map a `,` would stand before it.
        let is_above_field = around == Some(Nest::Fields)
            && next == SyntaxKind::NAME
            && p.nth(2) == SyntaxKind::COLON;
        if !after_blank || is_above_field {
            return false;
        }
    }
    let after_next = usize::from(p.nth_range(1).end());
    if next == SyntaxKind::LT && !is_below && opens_element(p, after_next) {
        return true; // no value goes on with a tag
    }
    let may_be_key = p.in_map_key() && !after_blank;
    !may_be_key && colon_follows(p, lines_end)
}

/// Whether a `:` stands behind the value after the `?` at the cursor, before the statement or the item around
/// it ends. `lines_end` tells whether a line's end can do that.
fn colon_follows(p: &mut Parser<'_>, lines_end: bool) -> bool {
    /// How many tokens are passed, where brackets with all they hold are one. A chain of `?` has to stay
    /// quick to read, and nobody writes one value of so many.
    const MOST: usize = 200;
    let mut at = p.current_range().end().into();
    let mut last = SyntaxKind::QUESTION_QUESTION; // no line ends after an operator
    // An element over several lines is one value.
    let first = code_at(p, at);
    if first.kind == SyntaxKind::LT
        && is_tag_after_lt(p, first.end)
        && let Some(end) = p.end_of_element(first.start)
    {
        at = end;
        last = SyntaxKind::R_PAREN;
    }
    let mut is_below = false;
    for _ in 0..MOST {
        let token = code_at(p, at);
        is_below |= token.break_before;
        match token.kind {
            SyntaxKind::COLON => return true,
            SyntaxKind::EQ
            | SyntaxKind::COMMA
            | SyntaxKind::SEMI
            | SyntaxKind::R_BRACE
            | SyntaxKind::R_PAREN
            | SyntaxKind::R_BRACKET
            | SyntaxKind::EOF => return false,
            SyntaxKind::FAT_ARROW if is_below => return false, // the next arm's
            _ if lines_end && token.starts_another(last) => return false,
            _ => at = end_of_unit(p, token),
        }
        last = match last {
            _ if at != token.end => SyntaxKind::R_PAREN, // the close of brackets
            SyntaxKind::DOT | SyntaxKind::QUESTION_DOT => SyntaxKind::NAME, // a keyword too
            _ => token.kind,
        };
    }
    false
}

/// Reads JavaScript's conditional after the test `first`, [at the cursor](at_ternary): an error node over all
/// of it, with the next one in it where one follows the `:`, as in `a ? b : c ? d : e`. However many there
/// are, they're one choice, with one error at the first `?`.
pub(super) fn parse_ternary(p: &mut Parser<'_>, first: ReadExpr) -> ReadExpr {
    let mark = p.current_range();
    let mut opened = Vec::new();
    let mut tested = Some(first);
    while let Some(read) = tested {
        opened.push(read.whole.precede(p));
        p.bump(); // `?`
        let before_colon = p.ctx().map_key(p.nest.len());
        p.with_ctx(before_colon, parse_expr);
        tested = parse_other_value(p);
    }
    p.error_of_word("? :", Place::Between, mark);
    let mut whole = first.whole;
    while let Some(outer) = opened.pop() {
        whole = outer.complete(p, SyntaxKind::ERROR);
    }
    if let Some(whole) = whole.span(p) {
        p.write_gap_in_advice(whole);
    }
    ReadExpr::operand(whole)
}

/// Reads the `:` at the cursor and the value after it. Gives that back where it's the test of another
/// choice.
fn parse_other_value(p: &mut Parser<'_>) -> Option<ReadExpr> {
    // Behind a `:` at a line's end, the next statement is no value of it.
    if !p.eat(SyntaxKind::COLON) || at_line_of_its_own(p) {
        return None;
    }
    let read = read_value_before_choice(p)?;
    if at_ternary(p) {
        return Some(read);
    }
    refuse_assignments(p, read);
    None
}
