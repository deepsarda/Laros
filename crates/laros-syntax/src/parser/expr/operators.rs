//! The operators between two values and before one, one that only JavaScript has included: how tight each
//! binds (Language specification → Expressions → Precedence), and how it's taken.

use crate::SyntaxKind;
use crate::parser::expr::foreign_infix::{bump_as_counterpart, foreign_infix_at};
use crate::parser::{CompletedMarker, Parser};

/// The binding power of `==` and `!=`.
pub(super) const COMPARISON: u8 = 9;

/// The infix operator at the cursor and its binding power. `>` `=` that touch are `>=`, one token
/// once bumped. Another language's that has the same meaning is the operator it stands for.
pub(super) fn peek_infix_op(p: &mut Parser<'_>) -> Option<(SyntaxKind, u8)> {
    let foreign = foreign_infix_at(p);
    let kind = match foreign {
        Some(foreign) => foreign.counterpart()?,
        None => p.current(),
    };
    let kind = match kind {
        SyntaxKind::LT if p.at_tag_after_tag() || p.at_any_closing_tag() => return None,
        SyntaxKind::GT if p.nth(1) == SyntaxKind::EQ && p.nth_is_contiguous_with_prev(1) => {
            SyntaxKind::GT_EQ
        }
        kind => kind,
    };
    Some((kind, binding_power(kind)?))
}

/// How tight the infix operator `kind` binds, or `None` for a token that is none.
pub(super) const fn binding_power(kind: SyntaxKind) -> Option<u8> {
    Some(match kind {
        SyntaxKind::REFUSED_STAR_STAR => 16,
        SyntaxKind::STAR | SyntaxKind::SLASH | SyntaxKind::PERCENT => 15,
        SyntaxKind::PLUS | SyntaxKind::MINUS => 13,
        SyntaxKind::LT
        | SyntaxKind::LT_EQ
        | SyntaxKind::GT
        | SyntaxKind::GT_EQ
        | SyntaxKind::KW_IS => 11,
        SyntaxKind::EQ_EQ
        | SyntaxKind::BANG_EQ
        | SyntaxKind::REFUSED_EQ_EQ_EQ
        | SyntaxKind::REFUSED_BANG_EQ_EQ => COMPARISON,
        SyntaxKind::REFUSED_BIT_AND => 8,
        SyntaxKind::REFUSED_BIT_XOR => 7,
        SyntaxKind::AMP_AMP => 5,
        SyntaxKind::PIPE_PIPE => 3,
        SyntaxKind::QUESTION_QUESTION => 1,
        _ => return None,
    })
}

/// Whether `kind` is an operator between two values.
pub(super) const fn is_infix_op(kind: SyntaxKind) -> bool {
    binding_power(kind).is_some()
}

/// The Laros operator a refused JavaScript one is read as in the tree, where there's one
/// with the same meaning: `===` is `==`, `!==` is `!=`, and `x++` is `x +` with its operand
/// missing (Compiler → 10. The front end → The lexers → Errors the lexer finds). Later stages see
/// the Laros operator, so the line gives no second error. The others (`**`, `&`, `^`, `~`) have
/// none and stay as they are, an operator no type has.
pub(super) fn laros_counterpart(kind: SyntaxKind) -> Option<SyntaxKind> {
    match kind {
        SyntaxKind::REFUSED_EQ_EQ_EQ => Some(SyntaxKind::EQ_EQ),
        SyntaxKind::REFUSED_BANG_EQ_EQ => Some(SyntaxKind::BANG_EQ),
        SyntaxKind::REFUSED_PLUS_PLUS => Some(SyntaxKind::PLUS),
        SyntaxKind::REFUSED_MINUS_MINUS => Some(SyntaxKind::MINUS),
        _ => None,
    }
}

/// Whether the lexer's operator `kind` is another language's that Laros has nothing alike for, a function
/// of `math` at most: `**`, `&`, `^` and `~`.
pub(super) const fn is_unlike(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::REFUSED_STAR_STAR
            | SyntaxKind::REFUSED_BIT_AND
            | SyntaxKind::REFUSED_BIT_XOR
            | SyntaxKind::REFUSED_BIT_NOT
    )
}

/// Has all advice write a `…` for `whole`, which was just read, and whose operator Laros has nothing alike
/// for.
pub(super) fn leave_out_operation(p: &mut Parser<'_>, whole: CompletedMarker) {
    if let Some(at) = whole.span(p) {
        p.write_gap_in_advice(at);
    }
}

/// Bumps the operator [`peek_infix_op`] found as the one token the tree holds for it.
pub(super) fn bump_infix_op(p: &mut Parser<'_>, kind: SyntaxKind) {
    if kind == SyntaxKind::GT_EQ {
        p.bump_joined(SyntaxKind::GT_EQ, 2);
    } else if foreign_infix_at(p).is_some() {
        bump_as_counterpart(p, kind);
    } else {
        p.bump_remap(laros_counterpart(kind));
    }
}

/// The text of the infix operator `kind`.
pub(super) fn op_display(kind: SyntaxKind) -> &'static str {
    match kind {
        SyntaxKind::PLUS => "+",
        SyntaxKind::MINUS => "-",
        SyntaxKind::STAR => "*",
        SyntaxKind::SLASH => "/",
        SyntaxKind::PERCENT => "%",
        SyntaxKind::LT => "<",
        SyntaxKind::LT_EQ => "<=",
        SyntaxKind::GT => ">",
        SyntaxKind::GT_EQ => ">=",
        SyntaxKind::EQ_EQ | SyntaxKind::REFUSED_EQ_EQ_EQ => "==",
        SyntaxKind::BANG_EQ | SyntaxKind::REFUSED_BANG_EQ_EQ => "!=",
        SyntaxKind::AMP_AMP => "&&",
        SyntaxKind::PIPE_PIPE => "||",
        SyntaxKind::QUESTION_QUESTION => "??",
        _ => "operator",
    }
}

/// Whether `kind` is an operator that stands before its value, one that only another language has included.
pub(in crate::parser) const fn is_prefix_op(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::BANG
            | SyntaxKind::MINUS
            | SyntaxKind::KW_AWAIT
            | SyntaxKind::REFUSED_BIT_AND
            | SyntaxKind::REFUSED_BIT_NOT
            | SyntaxKind::REFUSED_PLUS_PLUS
            | SyntaxKind::REFUSED_MINUS_MINUS
    )
}
