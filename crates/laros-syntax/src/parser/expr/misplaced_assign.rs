//! A `=` or a `+=` after a value, where no assignment can stand (`S173`). An assignment is a
//! statement, so it's never a value (Language specification → Expressions → Precedence, rule 2).
//!
//! What was meant depends on where it stands: `==` in a condition, a `:` after the name of an
//! argument or a field and after a map's key, and an assignment of its own anywhere else. Where
//! Laros has a token for what was meant, the tree holds that one, so both sides read as they would
//! in the right text. A `=!` there is a `!=` with its signs the wrong way round. A `:=` of Go and Python
//! stands for a `=` in all of these places, but after a name alone it [declares that name](parse_declared).

use laros_diagnostics::{Message, messages::S173, words::Place};

use crate::SyntaxKind;
use crate::parser::expr::assign_ops::{AssignOp, at_assign_op, bump_assign_op};
use crate::parser::expr::operators::COMPARISON;
use crate::parser::expr::pratt::{ReadExpr, binary, parse_expr_bp, parse_right_side};
use crate::parser::expr::{
    at_line_of_its_own, expect_after, expect_expr_after, missing_value_after, read_expr, read_value,
};
use crate::parser::foreign::at_colon_eq;
use crate::parser::{CompletedMarker, Missing, Parser};

/// What takes a `:` and a value after its name or its key.
#[derive(Debug, Clone, Copy)]
pub(super) enum Named {
    Argument,
    Field,
    MapEntry,
}

impl Named {
    /// What's said about a `=` in the place of the `:`.
    fn with_equals(self) -> Message {
        let kind = match self {
            Self::Argument => "named value",
            Self::Field => "field",
            Self::MapEntry => return S173::Key {}.into(),
        };
        S173::Field { kind }.into()
    }
}

/// The assignments after `value`, a whole expression, each an operand of the next: `y = z = 1`. The
/// last one is the one error, since it's the first to write above. Gives back all of it as one
/// value, or `value` itself when no assignment follows.
pub(super) fn refuse_assignments(p: &mut Parser<'_>, value: ReadExpr) -> CompletedMarker {
    let mut whole = value.whole;
    let mut left = value.last;
    let mut misplaced = None;
    while at_misplaced(p) {
        // In `if = a` nothing tells what was meant.
        let has_left = left.is_some_and(|left| can_be_assigned(p, left) || !left.has_mistake(p));
        let assignment = whole.precede(p);
        let op = if at_colon_eq(p, 0) {
            take_colon_eq(p)
        } else {
            bump_assign_op(p)
        };
        let right = expect_after(p, op.text, read_value);
        // In `x = y := 1` the declaration has the error, and so has another language's operator, like `??=`.
        let is_mistake = has_left && !op.is_refused && right.is_some_and(|right| !right.declares);
        misplaced = op.range.filter(|_| is_mistake);
        whole = assignment.complete(p, SyntaxKind::BIN_EXPR);
        left = right.and_then(ReadExpr::before_assignment);
    }
    if let Some(op) = misplaced {
        p.error_at(S173::InsideAValue {}, op);
    }
    whole
}

/// Takes the `:=` at the cursor.
fn take_colon_eq(p: &mut Parser<'_>) -> AssignOp<'static> {
    let before = p.checkpoint();
    p.bump_joined(SyntaxKind::REFUSED_ASSIGN, 2);
    AssignOp::colon_eq(p.span_since(before))
}

/// Whether a name with a `:=` after it stands at the cursor, where a value is wanted: in Go and
/// Python that declares the name.
pub(super) fn at_declared(p: &mut Parser<'_>) -> bool {
    p.at(SyntaxKind::NAME) && at_colon_eq(p, 1)
}

/// The declaration [at the cursor](at_declared), through its value, which goes on as far as an
/// expression can. In `y := z := 1` each one's value is the next.
///
/// It's a binary node with the name in an error node, as a `NAME_DEF`: so the name counts as
/// declared, and the value's own mistakes still show. The last one is the one error, in
/// `y := a && z := 1` too, unless a `=` comes after it, which [has it](refuse_assignments).
pub(super) fn parse_declared(p: &mut Parser<'_>) -> ReadExpr {
    let mut opened = Vec::new();
    let op = loop {
        opened.push(p.start());
        bump_declared_name(p);
        let before = p.checkpoint();
        p.bump_joined(SyntaxKind::REFUSED_ASSIGN, 2);
        if at_line_of_its_own(p) || !at_declared(p) {
            break p.span_since(before);
        }
    };
    let read = expect_after(p, ":=", read_expr);
    let is_last = read.is_some_and(|read| !read.declares) && !at_misplaced(p);
    if let Some(op) = op.filter(|_| is_last) {
        p.error_at(S173::InsideAValue {}, op);
    }
    let innermost = opened.pop().expect("the first declaration was opened");
    let mut whole = innermost.complete(p, SyntaxKind::BIN_EXPR);
    while let Some(outer) = opened.pop() {
        whole = outer.complete(p, SyntaxKind::BIN_EXPR);
    }
    ReadExpr::declaration(whole, read)
}

/// Takes the name at the cursor, which no place in a value declares.
fn bump_declared_name(p: &mut Parser<'_>) {
    let refused = p.start();
    let name = p.start();
    p.bump();
    name.complete(p, SyntaxKind::NAME_DEF);
    refused.complete(p, SyntaxKind::ERROR);
}

/// Whether a `=`, a `+=` or a `:=` goes on with the value above the cursor.
fn at_misplaced(p: &mut Parser<'_>) -> bool {
    (at_assign_op(p, 0) || at_colon_eq(p, 0)) && !p.statement_ends_at_line_break(false)
}

/// Whether an assignment may give `target` a value: a variable, or a member or an item of one, as
/// `a.b[0]` is. None can step through a value that may be missing, as `a?.b` does (Language
/// specification → Statements → Assignment, rule 6).
pub(super) fn can_be_assigned(p: &Parser<'_>, target: CompletedMarker) -> bool {
    target.is_chain_of(p, |kind, own_token| match kind {
        SyntaxKind::PATH_EXPR | SyntaxKind::INDEX_EXPR => true,
        SyntaxKind::FIELD_EXPR => own_token == SyntaxKind::DOT,
        _ => false,
    })
}

/// Whether a `=!` at the cursor goes on with the value in front of it: a `!=` with its signs the wrong way
/// round. **Only where no assignment can stand**, since `open =!ready` is one.
pub(super) fn at_swapped_unequal(p: &mut Parser<'_>) -> bool {
    is_swapped_unequal(p, 0) && !p.statement_ends_at_line_break(false)
}

/// Whether the token at lookahead `n` is the `=` of a `=!`.
pub(super) fn is_swapped_unequal(p: &mut Parser<'_>, n: usize) -> bool {
    p.nth(n) == SyntaxKind::EQ
        && p.nth(n + 1) == SyntaxKind::BANG
        && p.nth_is_contiguous_with_prev(n + 1)
}

/// The [`=!`](at_swapped_unequal) at the cursor and its right side, after `left`: read as the `!=` that was
/// most likely meant.
pub(super) fn parse_swapped_unequal(p: &mut Parser<'_>, left: ReadExpr) -> ReadExpr {
    let comparison = left.whole.precede(p);
    let before = p.checkpoint();
    p.bump_joined(SyntaxKind::BANG_EQ, 2);
    if let Some(at) = p.span_since(before) {
        p.error_of_word("=!", Place::Between, at);
        p.write_in_advice(at, "!=");
    }
    let right = parse_right_side(p, "=!", COMPARISON);
    binary(comparison.complete(p, SyntaxKind::BIN_EXPR), right, None)
}

/// The `=` at the cursor and its right side, after `left`, in a condition: read as the `==` that
/// was meant. `reported` says whether the condition has this error already, as in `a = b = c`.
pub(super) fn parse_as_comparison(p: &mut Parser<'_>, left: ReadExpr, reported: bool) -> ReadExpr {
    let comparison = left.whole.precede(p);
    let op = p.current_range();
    p.bump_remap(Some(SyntaxKind::EQ_EQ));
    let right = parse_expr_bp(p, COMPARISON);
    match right {
        None => missing_value_after(p, "="),
        // In `a && = 1` the missing value is the error.
        Some(right) if left.last.is_some() && !reported && !right.declares => {
            let calls = right.whole.kind(p) == SyntaxKind::CALL_EXPR;
            let message: Message = if calls {
                S173::TestWithACall {}.into()
            } else {
                S173::Test {}.into()
            };
            p.error_with_unsafe_fix(message, op, op, "==");
        }
        Some(_) => {}
    }
    binary(comparison.complete(p, SyntaxKind::BIN_EXPR), right, None)
}

/// The `:` and the value after the name or the key of one of `named`. A `=` in place of the `:`, or
/// after it, is one error.
pub(super) fn parse_named_value(p: &mut Parser<'_>, named: Named) {
    let colon_and_eq = at_colon_eq(p, 0);
    if !colon_and_eq && !at_assign_op(p, 0) {
        if p.eat(SyntaxKind::COLON) {
            let _ = expect_expr_after(p, ":");
        } else {
            p.error_expected(Missing::Colon);
        }
        return;
    }
    if !colon_and_eq && !p.at(SyntaxKind::EQ) {
        let wrong = p.start();
        let op = bump_assign_op(p);
        wrong.complete(p, SyntaxKind::ERROR);
        let value = expect_expr_after(p, op.text);
        if let Some(at) = op.range.filter(|_| value.is_some() && !op.is_refused) {
            p.error_at(S173::InsideAValue {}, at);
        }
        return;
    }
    let before = p.checkpoint();
    let written = if colon_and_eq {
        p.bump(); // `:`
        let wrong = p.start();
        p.bump(); // `=`
        wrong.complete(p, SyntaxKind::ERROR);
        ":="
    } else {
        p.bump_remap(Some(SyntaxKind::COLON));
        "="
    };
    let sign = p.span_since(before);
    let value = expect_expr_after(p, written);
    if let Some(sign) = sign.filter(|_| value.is_some()) {
        p.error_with_fix(named.with_equals(), sign, ":");
    }
}
