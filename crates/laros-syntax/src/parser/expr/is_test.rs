//! `is` and the type it tests a value for (Language specification → Expressions → is, rule 1).
//!
//! Python's `is` also compares, and takes a `not` after it. Neither is Laros's, and each is one
//! error that writes the test out (`S149`): `x is not null` is `x != null`, and `x is not Admin` is
//! `!(x is Admin)`. The tree holds what was meant, so nothing after it is read another way.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code, NoteId};

use crate::SyntaxKind;
use crate::parser::cursor::Swallowed;
use crate::parser::expr::atoms::parse_primary;
use crate::parser::expr::foreign_infix::{at_type_after_word, ends_value};
use crate::parser::expr::foreign_ops::at_assign_op;
use crate::parser::expr::pratt::{
    ReadExpr, binary, bump_infix_op, is_infix_op, parse_rest_of_operand,
};
use crate::parser::expr::ternary::parse_ternary_after_type;
use crate::parser::expr::{line_end_before_no_type, missing_type_after, parse_arg_list};
use crate::parser::{Parser, decls};

/// What stands after an `is`, or an `is not`, on its line.
#[derive(Debug, Clone, Copy)]
enum Target {
    /// A literal, which has no type to test for.
    Literal,
    /// Another language's name for one of Laros's literals: its keyword, and how that's written.
    Named(SyntaxKind, &'static str),
    Type,
}

/// The `is` at the cursor, or the `instanceof` that stands for one, which binds as tight as `bp`,
/// with the type that `tested` is tested for.
pub(super) fn parse_is_test(p: &mut Parser<'_>, tested: ReadExpr, bp: u8) -> ReadExpr {
    if p.at(SyntaxKind::KW_IS) {
        let negated = p.nth_is_contextual_kw(1, "not") && !p.nth_break_before(1);
        match target_after_is(p, negated) {
            Some(Target::Type) if negated => return parse_negated(p, tested),
            Some(Target::Type) | None => {}
            Some(value) => return parse_comparison(p, tested, bp, negated, value),
        }
    }
    let test = tested.whole.precede(p);
    bump_infix_op(p, SyntaxKind::KW_IS);
    // A type missing after `instanceof` is part of that word's mistake.
    let has_type = if p.after_refused_operator() {
        at_type_after_word(p)
    } else {
        !refuse_missing_type(p)
    };
    if has_type {
        decls::parse_tested_type(p);
        refuse_fields(p);
    }
    let test = test.complete(p, SyntaxKind::IS_EXPR);
    if has_type {
        parse_ternary_after_type(p, test)
    } else {
        ReadExpr::ending_with(test, None)
    }
}

/// What the `is` at the cursor tests for, after its `not` if it's `negated`. `None` is a value only
/// then: alone it may be a case of a union, so what `x is None` means isn't known here.
fn target_after_is(p: &mut Parser<'_>, negated: bool) -> Option<Target> {
    let n = if negated { 2 } else { 1 };
    if p.nth_break_before(n) {
        return None;
    }
    match p.nth(n) {
        SyntaxKind::NAME if negated => Some(match p.nth_text(n) {
            "None" | "undefined" | "nil" => Target::Named(SyntaxKind::KW_NULL, "null"),
            "True" => Target::Named(SyntaxKind::KW_TRUE, "true"),
            "False" => Target::Named(SyntaxKind::KW_FALSE, "false"),
            _ => Target::Type,
        }),
        SyntaxKind::NAME
        | SyntaxKind::KW_STRING
        | SyntaxKind::KW_NUMBER
        | SyntaxKind::KW_BOOLEAN
        | SyntaxKind::KW_NEVER
        | SyntaxKind::KW_SELF_TYPE => Some(Target::Type),
        SyntaxKind::KW_NULL
        | SyntaxKind::KW_TRUE
        | SyntaxKind::KW_FALSE
        | SyntaxKind::NUMBER
        | SyntaxKind::DURATION_LIT
        | SyntaxKind::SIZE_LIT
        | SyntaxKind::PERCENT_LIT
        | SyntaxKind::STRING_OPEN
        | SyntaxKind::MULTILINE_STRING_OPEN
        | SyntaxKind::BAD_STRING => Some(Target::Literal),
        _ => None,
    }
}

/// `x is null` and `x is not null`, read as the comparison that was meant, with `value`.
fn parse_comparison(
    p: &mut Parser<'_>,
    tested: ReadExpr,
    bp: u8,
    negated: bool,
    value: Target,
) -> ReadExpr {
    let left = tested.whole.span(p);
    let comparison = tested.whole.precede(p);
    let before = p.checkpoint();
    let (operator, written) = if negated {
        (SyntaxKind::BANG_EQ, "!=")
    } else {
        (SyntaxKind::EQ_EQ, "==")
    };
    p.bump_remap(Some(operator));
    if negated {
        let not = p.start();
        p.bump();
        not.complete(p, SyntaxKind::ERROR);
    }
    let literal = if let Target::Named(keyword, _) = value {
        let m = p.start();
        p.bump_remap(Some(keyword));
        let kind = if keyword == SyntaxKind::KW_NULL {
            SyntaxKind::NULL_EXPR
        } else {
            SyntaxKind::LITERAL_EXPR
        };
        Some(m.complete(p, kind))
    } else {
        parse_primary(p)
    };
    // The advice is about the literal alone, whatever goes on with it: `x is null ? 1 : 2`.
    let right = match value {
        Target::Named(_, in_laros) => Some(Arg::Text(in_laros.into())),
        _ => literal
            .and_then(|literal| literal.span(p))
            .map(|literal| p.quote(literal)),
    };
    if let (Some(left), Some(right), Some(test)) = (left, right, p.span_since(before)) {
        let sides = [p.quote(left), Arg::Text(written.into()), right];
        let fix = Arg::Note(NoteId::CompareInstead, sides.into());
        p.error_at(Code::S149, test, [p.quote(test), fix]);
    }
    let right = literal.map(|literal| parse_rest_of_operand(p, literal, bp));
    binary(comparison.complete(p, SyntaxKind::BIN_EXPR), right, None)
}

/// `x is not Admin`: the test of `x is Admin`, with its `not` as the `!` that was meant.
fn parse_negated(p: &mut Parser<'_>, tested: ReadExpr) -> ReadExpr {
    let value = tested.whole.span(p);
    let test = tested.whole.precede(p);
    let before = p.checkpoint();
    p.bump(); // `is`
    p.bump_remap(Some(SyntaxKind::BANG)); // `not`
    let before_type = p.checkpoint();
    decls::parse_tested_type(p);
    let ty = p.span_since(before_type);
    // The advice leaves the fields of a pattern out, so they're part of the one mistake.
    let fields = bump_fields(p);
    let written = p.span_since(before);
    if let (Some(value), Some(ty), Some(written)) = (value, ty, written) {
        let fix = Arg::Note(NoteId::NegateTheTest, [p.quote(value), p.quote(ty)].into());
        p.error_at(Code::S149, written, [p.quote(written), fix]);
    }
    if let Some((_, swallowed)) = fields {
        p.report_unless_said(swallowed, written.is_some());
    }
    let test = test.complete(p, SyntaxKind::IS_EXPR);
    parse_ternary_after_type(p, test)
}

/// `is Circle(r)`: the fields after a case, which only a pattern has, are one error.
fn refuse_fields(p: &mut Parser<'_>) {
    if let Some((fields, swallowed)) = bump_fields(p) {
        if let Some(fields) = fields {
            p.error_at(Code::S170, fields, []);
        }
        p.report_unless_said(swallowed, fields.is_some());
    }
}

/// Takes the fields after the case at the cursor, if it has any, as one error node: where they
/// stand, and what else is wrong in them.
fn bump_fields(p: &mut Parser<'_>) -> Option<(Option<TextRange>, Swallowed)> {
    if !p.at(SyntaxKind::L_PAREN) || p.current_break_before() {
        return None;
    }
    let before = p.checkpoint();
    let m = p.start();
    let ((), swallowed) = p.quietly(parse_arg_list);
    m.complete(p, SyntaxKind::ERROR);
    Some((p.span_since(before), swallowed))
}

/// Reports the type that's missing after the `is` just taken, and returns whether it is: the line
/// below has none, or what stands here ends the value or goes on with it. Anything else is there in
/// the type's place.
fn refuse_missing_type(p: &mut Parser<'_>) -> bool {
    if let Some(end) = line_end_before_no_type(p) {
        p.error_missing_type(end, "is");
        return true;
    }
    let next = p.current();
    let missing =
        ends_value(next) || next == SyntaxKind::COLON || is_infix_op(next) || at_assign_op(p, 0);
    if missing {
        missing_type_after(p, "is");
    }
    missing
}
