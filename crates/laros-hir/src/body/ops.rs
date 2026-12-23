//! The HIR operators, modifiers and literals of the syntax tree's typed views: each
//! syntax enum maps here by an exhaustive match, so nothing re-reads tokens.

use laros_syntax::ast;
use laros_syntax::lexer::Unit;

use crate::literal::{Literal, decode_number_token};

use super::model::{AssignOp, BinaryOp, UnaryOp, ValueKind};

/// A literal's value; `-` before it, in a pattern like `case -1`, negates it.
pub(super) fn lower_literal(literal: &ast::LiteralToken, negative: bool) -> Literal {
    let number = |digits: Option<&str>| {
        let value = decode_number_token(digits.unwrap_or_default());
        if negative { value.negated() } else { value }
    };
    match literal.kind() {
        ast::LiteralKind::Bool(value) => Literal::Bool(value),
        ast::LiteralKind::Number(None) => Literal::Number(number(literal.digits())),
        ast::LiteralKind::Number(Some(Unit::Duration(unit))) => Literal::Duration {
            value: number(literal.digits()),
            unit,
        },
        ast::LiteralKind::Number(Some(Unit::Size(unit))) => Literal::Size {
            value: number(literal.digits()),
            unit,
        },
        ast::LiteralKind::Number(Some(Unit::Percent)) => Literal::Percent(number(literal.digits())),
    }
}

pub(super) fn value_kind(modifier: Option<ast::ValueModifier>) -> ValueKind {
    match modifier {
        None => ValueKind::Const,
        Some(ast::ValueModifier::Mut) => ValueKind::Mut,
        Some(ast::ValueModifier::UrlMut) => ValueKind::UrlMut,
        Some(ast::ValueModifier::LocalMut) => ValueKind::LocalMut,
        Some(ast::ValueModifier::Derived) => ValueKind::Derived,
        Some(ast::ValueModifier::Source) => ValueKind::Source,
    }
}

pub(super) fn assign_op(op: ast::AssignOp) -> AssignOp {
    match op {
        ast::AssignOp::Assign => AssignOp::Assign,
        ast::AssignOp::Add => AssignOp::AddAssign,
        ast::AssignOp::Sub => AssignOp::SubAssign,
        ast::AssignOp::Mul => AssignOp::MulAssign,
        ast::AssignOp::Div => AssignOp::DivAssign,
        ast::AssignOp::Rem => AssignOp::RemAssign,
    }
}

/// A prefix operator; one a broken tree left out is `Invalid`, like a refused one.
pub(super) fn unary_op(op: Option<ast::PrefixOp>) -> UnaryOp {
    match op {
        Some(ast::PrefixOp::Not) => UnaryOp::Not,
        Some(ast::PrefixOp::Neg) => UnaryOp::Neg,
        Some(ast::PrefixOp::Await) => UnaryOp::Await,
        Some(ast::PrefixOp::Refused) | None => UnaryOp::Invalid,
    }
}

/// A binary operator; one a broken tree left out is `Invalid`, like a refused one.
pub(super) fn binary_op(op: Option<ast::BinOp>) -> BinaryOp {
    match op {
        Some(ast::BinOp::Mul) => BinaryOp::Mul,
        Some(ast::BinOp::Div) => BinaryOp::Div,
        Some(ast::BinOp::Rem) => BinaryOp::Rem,
        Some(ast::BinOp::Add) => BinaryOp::Add,
        Some(ast::BinOp::Sub) => BinaryOp::Sub,
        Some(ast::BinOp::Lt) => BinaryOp::Lt,
        Some(ast::BinOp::Le) => BinaryOp::Le,
        Some(ast::BinOp::Gt) => BinaryOp::Gt,
        Some(ast::BinOp::Ge) => BinaryOp::Ge,
        Some(ast::BinOp::Eq) => BinaryOp::Eq,
        Some(ast::BinOp::Ne) => BinaryOp::Ne,
        Some(ast::BinOp::And) => BinaryOp::And,
        Some(ast::BinOp::Or) => BinaryOp::Or,
        Some(ast::BinOp::Nullish) => BinaryOp::Nullish,
        Some(ast::BinOp::Refused) | None => BinaryOp::Invalid,
    }
}
