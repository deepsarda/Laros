//! Chains of `else if`s: the `if` an `else` leads to, and whether an `if` lacks its `else`.

use std::collections::HashMap;

use crate::ast::{AstNode, Expr, IfExpr, IfStmt};
use crate::parser::is_left_open;
use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

impl IfExpr {
    /// The `if` this one's `else` leads to, when its `else` is an `else if`.
    #[must_use]
    pub fn else_if(&self) -> Option<Self> {
        let Expr::IfExpr(next) = self.else_branch()?.expr()? else {
            return None;
        };
        Some(next)
    }
}

impl IfStmt {
    /// The `if` this one's `else` leads to, when its `else` is an `else if`.
    #[must_use]
    pub fn else_if(&self) -> Option<Self> {
        self.else_branch()?.if_stmt()
    }

    /// Whether this `if` has no `else`, as [`MissingElses::lacks_else`] says of one used as a value.
    #[must_use]
    pub fn lacks_else(&self) -> bool {
        self.else_branch().is_none()
            && self.then_branch().is_some()
            && MissingElses::default().ends_whole(self.syntax())
    }
}

/// Tells which `if`s of one tree have no `else`.
///
/// It keeps what it found of each node it passed, so asking about every one of thousands of `if`s
/// inside each other reads no part of the tree again.
#[derive(Debug, Default)]
pub(crate) struct MissingElses {
    /// Whether a node ends inside a construct left open.
    left_open: HashMap<SyntaxNode, bool>,
    /// Whether a node ends with a `a ? b : c` of JavaScript's.
    conditional: HashMap<SyntaxNode, bool>,
    /// Whether a node ends where a hole around it broke off.
    cut: HashMap<SyntaxNode, bool>,
}

impl MissingElses {
    /// Whether the `if` used as a value has no `else`: none is written after its branch, and its
    /// branch is whole. `false` when the branch is missing, or ends inside a bracket or a quote
    /// left open, or where a one-line hole broke off before its `}`: the parser reported that,
    /// and an `else` may stand past where it could read. Nor does an `if` lack one when its value
    /// ends with JavaScript's `a ? b : c`, whose own error writes the `else`.
    pub(crate) fn lacks_else(&mut self, if_expr: &IfExpr) -> bool {
        let value = if_expr.then_value();
        if_expr.else_branch().is_none()
            && (if_expr.then_block().is_some() || value.is_some())
            && value.is_none_or(|value| !self.ends_with_a_conditional(value.syntax()))
            && self.ends_whole(if_expr.syntax())
    }

    /// Whether `node` ends inside no construct left open and no hole broken off.
    fn ends_whole(&mut self, node: &SyntaxNode) -> bool {
        !self.ends_left_open(node) && !self.ends_with_a_cut_hole(node)
    }

    /// Whether `node` ends inside a construct left open: down its last children, one whose last
    /// opening bracket or quote has no close after it.
    fn ends_left_open(&mut self, node: &SyntaxNode) -> bool {
        down_the_last(&mut self.left_open, node, |node| {
            waits_for_a_close(node).then_some(true)
        })
    }

    /// Whether `node` ends with a `a ? b : c`, an error node. In brackets or a block, it ends with
    /// what closes those.
    fn ends_with_a_conditional(&mut self, node: &SyntaxNode) -> bool {
        down_the_last(&mut self.conditional, node, |node| {
            let ends_with_a_token =
                matches!(node.last_child_or_token(), Some(SyntaxElement::Token(_)));
            if is_conditional(node) {
                Some(true)
            } else {
                ends_with_a_token.then_some(false)
            }
        })
    }

    /// Whether `node` is the last thing in a one-line hole that broke off before its `}`: a
    /// string's `${ }`, or the `@{ }` of a quoted attribute value.
    fn ends_with_a_cut_hole(&mut self, node: &SyntaxNode) -> bool {
        let end = node.text_range().end();
        let mut passed = Vec::new();
        let mut current = node.clone();
        let found = loop {
            if let Some(&known) = self.cut.get(&current) {
                break known;
            }
            let around = current.parent();
            passed.push(current);
            match around {
                Some(around) if around.text_range().end() == end => {
                    if is_cut_hole(&around) {
                        break true;
                    }
                    current = around;
                }
                _ => break false,
            }
        };
        self.cut
            .extend(passed.into_iter().map(|node| (node, found)));
        found
    }
}

/// What `told` says of the first node it knows, from `node` down its last children, or `false` when
/// it knows none. It's kept in `known` for each node passed.
fn down_the_last(
    known: &mut HashMap<SyntaxNode, bool>,
    node: &SyntaxNode,
    told: impl Fn(&SyntaxNode) -> Option<bool>,
) -> bool {
    let mut passed = Vec::new();
    let mut current = Some(node.clone());
    let found = loop {
        let Some(node) = current else {
            break false;
        };
        if let Some(&found) = known.get(&node) {
            break found;
        }
        let found = told(&node);
        current = node.last_child();
        passed.push(node);
        if let Some(found) = found {
            break found;
        }
    };
    known.extend(passed.into_iter().map(|node| (node, found)));
    found
}

/// Whether `node` is the error node of a `a ? b : c`: its `:` stands after the condition in it.
fn is_conditional(node: &SyntaxNode) -> bool {
    let mut parts = node.children_with_tokens();
    node.kind() == SyntaxKind::ERROR
        && matches!(parts.next(), Some(SyntaxElement::Node(_)))
        && parts.any(|part| part.kind() == SyntaxKind::COLON)
}

/// Whether the last opening bracket or quote directly in `node` has no close after it.
fn waits_for_a_close(node: &SyntaxNode) -> bool {
    let mut awaited = None;
    for token in node
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        let kind = token.kind();
        if kind == SyntaxKind::BAD_STRING {
            // One in quotes that Laros doesn't use is a token already, its own close included.
            awaited = is_left_open(token.text()).then_some(kind);
        } else if let Some(close) = close_of(kind) {
            awaited = Some(close);
        } else if awaited == Some(kind) {
            awaited = None;
        }
    }
    awaited.is_some()
}

/// Whether `node` is a one-line hole with no `}`.
fn is_cut_hole(node: &SyntaxNode) -> bool {
    let one_line = node.kind() == SyntaxKind::STRING_INTERP
        || (node.kind() == SyntaxKind::INSERTION_EXPR
            && node
                .parent()
                .is_some_and(|value| value.kind() == SyntaxKind::ATTR_VALUE_STR));
    one_line
        && !node
            .children_with_tokens()
            .any(|child| child.kind() == SyntaxKind::R_BRACE)
}

/// The token that closes the opening `open`, if it's a bracket or a quote.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "six kinds open a bracket or a quote; no other does"
)]
const fn close_of(open: SyntaxKind) -> Option<SyntaxKind> {
    match open {
        SyntaxKind::L_PAREN => Some(SyntaxKind::R_PAREN),
        SyntaxKind::L_BRACKET => Some(SyntaxKind::R_BRACKET),
        SyntaxKind::L_BRACE | SyntaxKind::AT_BRACE | SyntaxKind::DOLLAR_L_BRACE => {
            Some(SyntaxKind::R_BRACE)
        }
        SyntaxKind::STRING_OPEN => Some(SyntaxKind::STRING_CLOSE),
        SyntaxKind::MULTILINE_STRING_OPEN => Some(SyntaxKind::MULTILINE_STRING_CLOSE),
        _ => None,
    }
}
