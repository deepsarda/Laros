//! `is` and the type it tests a value for (Language specification → Expressions → is, rule 1).
//!
//! Python's `is` also compares, and takes a `not` or an `in` behind it. Each of these is one error, by its
//! row of the table of words. So are the `( … )` of a pattern behind the type (`S170`).

use laros_diagnostics::{NoteId, messages::S170, words::Place};

use crate::SyntaxKind;
use crate::parser::expr::args::parse_arg_list;
use crate::parser::expr::assign_ops::at_assign_op;
use crate::parser::expr::atoms::parse_primary;
use crate::parser::expr::foreign_infix::{
    ends_value, parse_membership, starts_right_side, starts_type,
};
use crate::parser::expr::operators::{bump_infix_op, is_infix_op};
use crate::parser::expr::pratt::ReadExpr;
use crate::parser::expr::{at_line_without_type, missing_type_after};
use crate::parser::{Parser, decls};

/// The `is` at the cursor, or the `instanceof` that stands for one, with the type that `tested` is tested
/// for.
pub(super) fn parse_is_test(p: &mut Parser<'_>, tested: ReadExpr) -> ReadExpr {
    let of_laros = p.at(SyntaxKind::KW_IS);
    let negated = of_laros && p.nth_is_contextual_kw(1, "not") && !p.nth_break_before(1);
    let words = 1 + usize::from(negated);
    if of_laros && at_membership(p, words) {
        return parse_membership(p, tested, negated, words + 1);
    }
    let test = tested.whole.precede(p);
    let word = p.current_range();
    bump_infix_op(p, SyntaxKind::KW_IS);
    if negated {
        let not = p.start();
        let both = word.cover(p.current_range());
        p.error_of_word("is not", Place::Between, both);
        p.bump();
        not.complete(p, SyntaxKind::ERROR);
    }
    if at_literal(p) {
        bump_literal(p, negated);
    } else if !refuse_missing_type(p, !of_laros) {
        decls::parse_tested_type(p);
        refuse_fields(p);
    }
    ReadExpr::operand(test.complete(p, SyntaxKind::IS_EXPR))
}

/// Whether the `in` of `a is in list` stands at lookahead token `n`, behind the `is` on its line.
fn at_membership(p: &mut Parser<'_>, n: usize) -> bool {
    if !p.nth_is_contextual_kw(n, "in") || p.nth_break_before(n) {
        return false;
    }
    let next = p.nth(n + 1);
    p.nth_break_before(n + 1) || starts_right_side(next) || ends_value(next)
}

/// Whether a literal stands at the cursor, on the line of the `is` before it.
fn at_literal(p: &mut Parser<'_>) -> bool {
    !p.current_break_before()
        && matches!(
            p.current(),
            SyntaxKind::KW_NULL
                | SyntaxKind::KW_TRUE
                | SyntaxKind::KW_FALSE
                | SyntaxKind::NUMBER
                | SyntaxKind::DURATION_LIT
                | SyntaxKind::SIZE_LIT
                | SyntaxKind::PERCENT_LIT
                | SyntaxKind::STRING_OPEN
                | SyntaxKind::MULTILINE_STRING_OPEN
                | SyntaxKind::BAD_STRING
        )
}

/// Takes the literal at the cursor, which stands where a type goes. It has its error, but behind an `is
/// not`, whose own has the `!=` already.
fn bump_literal(p: &mut Parser<'_>, negated: bool) {
    let word = if p.at(SyntaxKind::KW_NULL) {
        "null"
    } else {
        "\"…\""
    };
    let before = p.checkpoint();
    let literal = p.start();
    let _ = parse_primary(p);
    literal.complete(p, SyntaxKind::ERROR);
    if let Some(at) = p.span_since(before).filter(|_| !negated) {
        p.error_of_word(word, Place::BehindIs, at);
    }
}

/// Takes the `( … )` of a case's fields at the cursor, behind the tested type on its line. The names in it
/// stay in an error node, so whoever reads the tree doesn't miss them in the lines below.
fn refuse_fields(p: &mut Parser<'_>) {
    if !p.at(SyntaxKind::L_PAREN) || p.current_break_before() {
        return;
    }
    let before = p.checkpoint();
    let fields = p.start();
    parse_arg_list(p);
    fields.complete(p, SyntaxKind::ERROR);
    if let Some(at) = p.span_since(before) {
        p.error_with_unsafe_fix(S170 {}, at, at, "");
    }
}

/// Reports the type that's missing after the `is` just taken, and returns whether it is: the line
/// below has none, or what stands here ends the value or goes on with it. Anything else is there in
/// the type's place, but for one `after_foreign_word`, `instanceof`: that word's own error stands for it.
fn refuse_missing_type(p: &mut Parser<'_>, after_foreign_word: bool) -> bool {
    if at_line_without_type(p) {
        p.error_missing_above("is", NoteId::MissingType);
        p.fix_by_taking_out_joint();
        return true;
    }
    let next = p.current();
    if after_foreign_word {
        let missing = !starts_type(next);
        if missing {
            p.error_missing("is", NoteId::MissingType);
        }
        return missing;
    }
    let missing = ends_value(next)
        || matches!(next, SyntaxKind::COLON | SyntaxKind::PIPE)
        || is_infix_op(next)
        || at_assign_op(p, 0);
    if missing {
        missing_type_after(p, "is");
    }
    missing
}
