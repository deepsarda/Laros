//! JavaScript's `c ? a : b`, told from a `?` that passes an error up (Compiler → 10. The
//! front end → The lexers → Errors the lexer finds; Language specification → Expressions → Grammar).
//!
//! **The `?` is read as Laros's wherever Laros can go on behind it**: `load()?` is a whole value at its line's
//! end, and a call, an index, a `-` or a `<` may follow it. JavaScript's shows where Laros can't: at a value on
//! the same line, as in `open ? "a" : "b"`, or at a `:` straight behind the one text, number, element or pair of
//! brackets after the `?`, as in `open ? (<p>a</p>) : null`. No value of Laros has a `:` behind it, besides a
//! map's key.

use laros_diagnostics::words::Place;

use crate::SyntaxKind;
use crate::parser::ahead::code_at;
use crate::parser::expr::atoms::is_primary_start;
use crate::parser::expr::misplaced_assign::refuse_assignments;
use crate::parser::expr::pratt::ReadExpr;
use crate::parser::expr::{
    at_line_of_its_own, at_word_after_value, parse_expr, read_value_before_choice,
};
use crate::parser::tag_starts::TagStarts;
use crate::parser::{Nest, Parser};

/// Whether a `?` stands at the cursor, straight after a value, that is JavaScript's.
pub(crate) fn at_ternary(p: &mut Parser<'_>) -> bool {
    // The word of `mount Chart chart = make()? cleanup { … }` goes on with the statement.
    if !p.at(SyntaxKind::QUESTION) || at_word_after_value(p, 1) {
        return false;
    }
    let (next, after_blank) = (p.nth(1), p.blank_before_current());
    let around = p.nest.last().map(|open| open.nest);
    let in_brackets = matches!(around, Some(Nest::Paren | Nest::Header | Nest::Bracket));
    if p.nth_break_before(1) && !(in_brackets && after_blank) {
        // Below `load()?` stands the next statement or field, which may start with `name:` or `(name):`.
        let may_be_next =
            around == Some(Nest::Fields) || matches!(next, SyntaxKind::NAME | SyntaxKind::L_PAREN);
        return after_blank && !may_be_next && colon_follows(p);
    }
    match next {
        SyntaxKind::LT
        | SyntaxKind::L_PAREN
        | SyntaxKind::L_BRACKET
        | SyntaxKind::L_BRACE
        | SyntaxKind::MINUS => !p.in_map_key() && colon_follows(p),
        SyntaxKind::BANG | SyntaxKind::KW_AWAIT => true,
        _ => is_primary_start(next),
    }
}

/// Whether a `:` stands straight behind the text, the number, the element or the pair of brackets after the `?`
/// at the cursor, which may have a `-` before it.
fn colon_follows(p: &mut Parser<'_>) -> bool {
    let sign = p.current_range();
    let mut value = code_at(p, sign.end().into());
    if value.kind == SyntaxKind::MINUS {
        value = code_at(p, value.end);
    }
    let end = p.pass_unit(value, &mut TagStarts::default());
    code_at(p, end).kind == SyntaxKind::COLON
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
