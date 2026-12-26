//! `is` and the type it tests a value for (Language specification → Expressions → is, rule 1).
//!
//! Python's `is` also compares, and takes a `not` after it. Neither is Laros's, and each is one
//! error that writes the test out (`S149`): `x is not null` is `x != null`, and `x is not Admin` is
//! `!(x is Admin)`. The tree holds what was meant, so nothing after it is read another way. What other
//! languages write [behind the type](read_after_type) is one error too.

use laros_diagnostics::{Arg, Code, NoteId, messages::S149};

use crate::SyntaxKind;
use crate::parser::expr::after_tested_type::{
    AfterType, Tested, at_further_type, read_after_type, test_for_type, test_for_value,
};
use crate::parser::expr::assign_ops::at_assign_op;
use crate::parser::expr::atoms::parse_primary;
use crate::parser::expr::code_to_write::{code_in, quote_code, write_form_in_advice};
use crate::parser::expr::foreign_infix::{
    ForeignInfix, ends_value, foreign_infix_at, parse_membership, parse_unlike, starts_right_side,
    starts_type,
};
use crate::parser::expr::operators::{bump_infix_op, is_infix_op};
use crate::parser::expr::pratt::{ReadExpr, binary, parse_rest_of_operand};
use crate::parser::expr::{at_line_without_type, missing_type_after};
use crate::parser::{Marker, Parser, decls};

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
/// with the type that `tested` is tested for. `min_bp` is how tight the operator before `tested` binds.
pub(super) fn parse_is_test(p: &mut Parser<'_>, tested: ReadExpr, bp: u8, min_bp: u8) -> ReadExpr {
    let to_repeat = Tested::new(p, tested, min_bp);
    if p.at(SyntaxKind::KW_IS) {
        let negated = p.nth_is_contextual_kw(1, "not") && !p.nth_break_before(1);
        let words = 1 + usize::from(negated);
        if at_membership(p, words) {
            return parse_membership(p, tested, negated, words + 1);
        }
        match target_after_is(p, negated) {
            Some(Target::Type) if negated => return parse_negated(p, tested, to_repeat),
            Some(Target::Type) | None => {}
            Some(value) => return parse_comparison(p, (tested, to_repeat), bp, negated, value),
        }
    }
    let test = tested.whole.precede(p);
    let (word, before) = (p.current_range(), p.checkpoint());
    bump_infix_op(p, SyntaxKind::KW_IS);
    // The one of `instanceof`, which is part of a wider mistake.
    let of_word = p.error_since(before, Code::S149, word);
    if refuse_missing_type(p, of_word.is_some()) {
        return parse_rest_without_type(p, test);
    }
    let before_type = p.checkpoint();
    decls::parse_tested_type(p);
    if let Some(after) = read_after_type(p, |p| test_for_type(p, before_type))
        && let Some(written) = p.span_since(before)
    {
        to_repeat.report(p, &after, false, written, of_word);
    }
    let test = test.complete(p, SyntaxKind::IS_EXPR);
    ReadExpr::ending_with_type(test)
}

/// What follows the missing type of `test`. In `a is | Square` that's the type before the `|`, and what
/// the `|` joins to it is part of the one mistake. So is a `|` with nothing to join.
fn parse_rest_without_type(p: &mut Parser<'_>, test: Marker) -> ReadExpr {
    if at_further_type(p) {
        read_after_type(p, |_| String::new());
    }
    let test = test.complete(p, SyntaxKind::IS_EXPR);
    let mut read = ReadExpr::ending_with(test, None);
    while !p.statement_ends_at_line_break(false)
        && let Some(or @ ForeignInfix::Bitwise(1)) = foreign_infix_at(p)
    {
        let (before, bar) = (p.checkpoint(), p.current_range().start());
        read = parse_unlike(p, read, or);
        p.drop_as_said(before, Code::S159, bar);
    }
    read
}

/// Whether the `in` of `a is in list` stands at lookahead token `n`, behind the `is` on its line.
fn at_membership(p: &mut Parser<'_>, n: usize) -> bool {
    if !p.nth_is_contextual_kw(n, "in") || p.nth_break_before(n) {
        return false;
    }
    let next = p.nth(n + 1);
    p.nth_break_before(n + 1) || starts_right_side(next) || ends_value(next)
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
    (tested, to_repeat): (ReadExpr, Tested),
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
    let before_value = p.checkpoint();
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
    let first = |p: &Parser<'_>| match value {
        Target::Named(_, in_laros) => format!("== {in_laros}"),
        _ => test_for_value(p, before_value),
    };
    if at_further_type(p)
        && let Some(after) = read_after_type(p, first)
    {
        if let Some(written) = p.span_since(before) {
            to_repeat.report(p, &after, negated, written, None);
        }
        let comparison = comparison.complete(p, SyntaxKind::BIN_EXPR);
        return ReadExpr::ending_with_type(comparison);
    }
    // The advice is about the literal alone, whatever goes on with it: `x is null ? 1 : 2`.
    let right = match value {
        Target::Named(_, in_laros) => Some(in_laros.to_owned()),
        _ => literal
            .and_then(|literal| literal.span(p))
            .map(|literal| code_in(p, literal)),
    };
    if let (Some(left), Some(right), Some(test)) = (left, right, p.span_since(before)) {
        p.write_in_advice(test, &format!("{written} {right}"));
        let [written, right] = [written, &right].map(|code| Arg::Text(code.into()));
        let sides = [quote_code(p, left), written, right];
        let fix = Arg::Note(NoteId::CompareInstead, sides.into());
        p.error_at(
            S149 {
                word: p.quote(test),
                fix,
            },
            test,
        );
    }
    let right = literal.map(|literal| parse_rest_of_operand(p, literal, bp));
    binary(comparison.complete(p, SyntaxKind::BIN_EXPR), right, None)
}

/// `x is not Admin`: the test of `x is Admin`, with its `not` as the `!` that was meant.
fn parse_negated(p: &mut Parser<'_>, tested: ReadExpr, to_repeat: Tested) -> ReadExpr {
    let value = tested.whole.span(p);
    let test = tested.whole.precede(p);
    let before = p.checkpoint();
    p.bump(); // `is`
    p.bump_remap(Some(SyntaxKind::BANG)); // `not`
    let before_type = p.checkpoint();
    decls::parse_tested_type(p);
    let ty = p.span_since(before_type);
    // The advice leaves what only a pattern has out, so that's part of the one mistake.
    let after = read_after_type(p, |p| test_for_type(p, before_type));
    let written = p.span_since(before);
    if let Some((after, written)) = after.filter(AfterType::has_more_types).zip(written) {
        to_repeat.report(p, &after, true, written, None);
    } else if let (Some(value), Some(ty), Some(written)) = (value, ty, written) {
        let parts = [value, ty].map(|part| quote_code(p, part));
        let fix = Arg::Note(NoteId::NegateTheTest, parts.into());
        p.error_at(
            S149 {
                word: p.quote(written),
                fix,
            },
            written,
        );
        write_form_in_advice(p, value.cover(written), written, |p| {
            let [value, ty] = [value, ty].map(|part| code_in(p, part));
            Some(format!("!({value} is {ty})"))
        });
    }
    let test = test.complete(p, SyntaxKind::IS_EXPR);
    ReadExpr::ending_with_type(test)
}

/// Reports the type that's missing after the `is` just taken, and returns whether it is: the line
/// below has none, or what stands here ends the value or goes on with it. Anything else is there in
/// the type's place, but for one `after_foreign_word`, `instanceof`: that word's own error stands for it.
fn refuse_missing_type(p: &mut Parser<'_>, after_foreign_word: bool) -> bool {
    if at_line_without_type(p) {
        p.error_missing_above("is", NoteId::MissingType);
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
