//! Token-to-HIR operator and literal extraction helpers for body lowering.

use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use crate::literal::{
    Literal, NumberBits, decode_duration_token, decode_number_token, decode_percent_token,
    decode_size_token,
};

use super::model::{AssignOp, BinaryOp, UnaryOp, ValueKind};

pub(super) fn lower_literal_expr(node: &SyntaxNode) -> Literal {
    let mut negated = false;
    for tok in node
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        match tok.kind() {
            SyntaxKind::MINUS => negated = true,
            SyntaxKind::NUMBER => {
                let n = decode_number_token(tok.text());
                let val = if negated {
                    NumberBits::from_f64(-n.to_f64())
                } else {
                    n
                };
                return Literal::Number(val);
            }
            SyntaxKind::KW_TRUE => return Literal::Bool(true),
            SyntaxKind::KW_FALSE => return Literal::Bool(false),
            SyntaxKind::DURATION_LIT => {
                let (value, unit) = decode_duration_token(tok.text());
                return Literal::Duration { value, unit };
            }
            SyntaxKind::SIZE_LIT => {
                let (value, unit) = decode_size_token(tok.text());
                return Literal::Size { value, unit };
            }
            SyntaxKind::PERCENT_LIT => {
                return Literal::Percent(decode_percent_token(tok.text()));
            }
            _ => {}
        }
    }
    Literal::Number(decode_number_token("0"))
}

pub(super) fn extract_value_kind(node: &SyntaxNode) -> ValueKind {
    let mut has_mut = false;
    let mut has_url = false;
    let mut has_local = false;
    for tok in node
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        match tok.kind() {
            SyntaxKind::KW_MUT => has_mut = true,
            SyntaxKind::NAME if tok.text() == "derived" => return ValueKind::Derived,
            SyntaxKind::NAME if tok.text() == "source" => return ValueKind::Source,
            SyntaxKind::NAME if tok.text() == "url" => has_url = true,
            SyntaxKind::NAME if tok.text() == "local" => has_local = true,
            _ => {}
        }
    }
    if has_url {
        ValueKind::UrlMut
    } else if has_local {
        ValueKind::LocalMut
    } else if has_mut {
        ValueKind::Mut
    } else {
        ValueKind::Const
    }
}

pub(super) fn extract_assign_op_opt(node: &SyntaxNode) -> Option<AssignOp> {
    for tok in node
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        match tok.kind() {
            SyntaxKind::EQ => return Some(AssignOp::Assign),
            SyntaxKind::PLUS_EQ => return Some(AssignOp::AddAssign),
            SyntaxKind::MINUS_EQ => return Some(AssignOp::SubAssign),
            SyntaxKind::STAR_EQ => return Some(AssignOp::MulAssign),
            SyntaxKind::SLASH_EQ => return Some(AssignOp::DivAssign),
            SyntaxKind::PERCENT_EQ => return Some(AssignOp::RemAssign),
            _ => {}
        }
    }
    None
}

pub(super) fn extract_assign_op(node: &SyntaxNode) -> AssignOp {
    extract_assign_op_opt(node).unwrap_or(AssignOp::Assign)
}

pub(super) fn extract_unary_op(node: &SyntaxNode) -> UnaryOp {
    for tok in node
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        match tok.kind() {
            SyntaxKind::BANG => return UnaryOp::Not,
            SyntaxKind::MINUS => return UnaryOp::Neg,
            SyntaxKind::KW_AWAIT => return UnaryOp::Await,
            _ => {}
        }
    }
    UnaryOp::Not
}

pub(super) fn extract_binary_op(node: &SyntaxNode) -> BinaryOp {
    let mut saw_lt = 0usize;
    let mut saw_gt = 0usize;
    let mut saw_eq = false;
    for tok in node
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        match tok.kind() {
            SyntaxKind::STAR => return BinaryOp::Mul,
            SyntaxKind::SLASH => return BinaryOp::Div,
            SyntaxKind::PERCENT => return BinaryOp::Rem,
            SyntaxKind::PLUS => return BinaryOp::Add,
            SyntaxKind::MINUS => return BinaryOp::Sub,
            SyntaxKind::LT => saw_lt += 1,
            SyntaxKind::LT_EQ => return BinaryOp::Le,
            SyntaxKind::GT => saw_gt += 1,
            SyntaxKind::EQ => saw_eq = true,
            SyntaxKind::EQ_EQ => return BinaryOp::Eq,
            SyntaxKind::BANG_EQ => return BinaryOp::Ne,
            SyntaxKind::AMP_AMP => return BinaryOp::And,
            SyntaxKind::PIPE_PIPE => return BinaryOp::Or,
            SyntaxKind::QUESTION_QUESTION => return BinaryOp::Nullish,
            SyntaxKind::REFUSED_STAR_STAR
            | SyntaxKind::REFUSED_EQ_EQ_EQ
            | SyntaxKind::REFUSED_BANG_EQ_EQ
            | SyntaxKind::REFUSED_PLUS_PLUS
            | SyntaxKind::REFUSED_MINUS_MINUS
            | SyntaxKind::PIPE => return BinaryOp::Invalid,
            _ => {}
        }
    }
    if saw_lt == 1 && saw_gt == 0 {
        BinaryOp::Lt
    } else if saw_gt == 1 && saw_lt == 0 && saw_eq {
        BinaryOp::Ge
    } else if saw_gt == 1 && saw_lt == 0 {
        BinaryOp::Gt
    } else {
        BinaryOp::Invalid
    }
}
