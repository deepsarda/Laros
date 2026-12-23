//! The operator of an expression or a statement, and the modifier of a value declaration,
//! each read from its one token into a typed enum.

use crate::ast::{AssignStmt, AstNode, BinExpr, IsExpr, PrefixExpr, SetupStmt, ValueDecl};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

/// A binary operator (Language specification → Expressions → Precedence).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BinOp {
    Mul,
    Div,
    Rem,
    Add,
    Sub,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
    /// `??`.
    Nullish,
    /// A JavaScript operator Laros doesn't have (`**`, `<<`, `>>`, `>>>`, `&`, `|`, `^`),
    /// already reported where it stands. `===` and `!==` are read as `==` and `!=`.
    Refused,
}

/// A prefix operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PrefixOp {
    /// `!`.
    Not,
    /// `-`.
    Neg,
    Await,
    /// A JavaScript operator Laros doesn't have (`~`, `++`, `--`), already reported.
    Refused,
}

/// The operator of an assignment: `=` or a compound one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssignOp {
    /// `=`.
    Assign,
    /// `+=`.
    Add,
    /// `-=`.
    Sub,
    /// `*=`.
    Mul,
    /// `/=`.
    Div,
    /// `%=`.
    Rem,
}

/// What a value declaration's leading words make it. A declaration with none is a
/// constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueModifier {
    /// `mut`.
    Mut,
    /// `url mut`.
    UrlMut,
    /// `local mut`.
    LocalMut,
    /// `derived`.
    Derived,
    /// `source`.
    Source,
}

impl BinOp {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other kind is no binary operator"
    )]
    fn of(kind: SyntaxKind) -> Option<Self> {
        Some(match kind {
            SyntaxKind::STAR => Self::Mul,
            SyntaxKind::SLASH => Self::Div,
            SyntaxKind::PERCENT => Self::Rem,
            SyntaxKind::PLUS => Self::Add,
            SyntaxKind::MINUS => Self::Sub,
            SyntaxKind::LT => Self::Lt,
            SyntaxKind::LT_EQ => Self::Le,
            SyntaxKind::GT => Self::Gt,
            SyntaxKind::GT_EQ => Self::Ge,
            SyntaxKind::EQ_EQ => Self::Eq,
            SyntaxKind::BANG_EQ => Self::Ne,
            SyntaxKind::AMP_AMP => Self::And,
            SyntaxKind::PIPE_PIPE => Self::Or,
            SyntaxKind::QUESTION_QUESTION => Self::Nullish,
            SyntaxKind::REFUSED_STAR_STAR
            | SyntaxKind::REFUSED_SHL
            | SyntaxKind::REFUSED_SHR
            | SyntaxKind::REFUSED_USHR
            | SyntaxKind::REFUSED_BIT_AND
            | SyntaxKind::REFUSED_BIT_XOR
            | SyntaxKind::PIPE => Self::Refused,
            _ => return None,
        })
    }
}

impl PrefixOp {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other kind is no prefix operator"
    )]
    fn of(kind: SyntaxKind) -> Option<Self> {
        Some(match kind {
            SyntaxKind::BANG => Self::Not,
            SyntaxKind::MINUS => Self::Neg,
            SyntaxKind::KW_AWAIT => Self::Await,
            SyntaxKind::REFUSED_BIT_NOT
            | SyntaxKind::REFUSED_PLUS_PLUS
            | SyntaxKind::REFUSED_MINUS_MINUS => Self::Refused,
            _ => return None,
        })
    }
}

impl AssignOp {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other kind is no assignment operator"
    )]
    fn of(kind: SyntaxKind) -> Option<Self> {
        Some(match kind {
            SyntaxKind::EQ => Self::Assign,
            SyntaxKind::PLUS_EQ => Self::Add,
            SyntaxKind::MINUS_EQ => Self::Sub,
            SyntaxKind::STAR_EQ => Self::Mul,
            SyntaxKind::SLASH_EQ => Self::Div,
            SyntaxKind::PERCENT_EQ => Self::Rem,
            _ => return None,
        })
    }
}

impl ValueModifier {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other kind is no value modifier"
    )]
    fn of(kind: SyntaxKind) -> Option<Self> {
        Some(match kind {
            SyntaxKind::KW_MUT => Self::Mut,
            SyntaxKind::URL_KW => Self::UrlMut,
            SyntaxKind::LOCAL_KW => Self::LocalMut,
            SyntaxKind::DERIVED_KW => Self::Derived,
            SyntaxKind::SOURCE_KW => Self::Source,
            _ => return None,
        })
    }
}

/// The tokens directly under `node`, trivia left out.
fn own_tokens(node: &SyntaxNode) -> impl Iterator<Item = SyntaxToken> + use<> {
    node.children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter(|token| !token.kind().is_trivia())
}

impl BinExpr {
    /// The operator's token: `>=` and a refused `<<` are one token each.
    #[must_use]
    pub fn op_token(&self) -> Option<SyntaxToken> {
        own_tokens(self.syntax()).next()
    }

    #[must_use]
    pub fn op(&self) -> Option<BinOp> {
        self.op_token().and_then(|token| BinOp::of(token.kind()))
    }
}

impl IsExpr {
    /// Whether it's Python's `x is not Admin`, whose `not` is already reported: it's true where
    /// `x is Admin` isn't.
    #[must_use]
    pub fn is_negated(&self) -> bool {
        own_tokens(self.syntax()).any(|token| token.kind() == SyntaxKind::BANG)
    }
}

impl PrefixExpr {
    #[must_use]
    pub fn op_token(&self) -> Option<SyntaxToken> {
        own_tokens(self.syntax()).next()
    }

    #[must_use]
    pub fn op(&self) -> Option<PrefixOp> {
        self.op_token().and_then(|token| PrefixOp::of(token.kind()))
    }
}

impl AssignStmt {
    #[must_use]
    pub fn op_token(&self) -> Option<SyntaxToken> {
        own_tokens(self.syntax()).find(|token| AssignOp::of(token.kind()).is_some())
    }

    #[must_use]
    pub fn op(&self) -> Option<AssignOp> {
        self.op_token().and_then(|token| AssignOp::of(token.kind()))
    }
}

impl SetupStmt {
    /// The operator of a setup statement that assigns (`page.title = "x"`); `None` for one
    /// that's a single value (`log("ready")`).
    #[must_use]
    pub fn assign_op(&self) -> Option<AssignOp> {
        own_tokens(self.syntax()).find_map(|token| AssignOp::of(token.kind()))
    }
}

impl ValueDecl {
    /// The declaration's leading words: `None` for a constant.
    #[must_use]
    pub fn modifier(&self) -> Option<ValueModifier> {
        // `url mut` and `local mut` start with the word that names them.
        own_tokens(self.syntax()).find_map(|token| ValueModifier::of(token.kind()))
    }
}
