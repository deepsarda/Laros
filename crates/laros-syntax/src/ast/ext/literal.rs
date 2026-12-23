//! Literal tokens: a number, maybe with a unit, or `true` or `false`, read through the one
//! unit table the lexer sorts them with.

use crate::ast::{AstNode, LiteralExpr, LiteralPat, RateExpr};
use crate::lexer::Unit;
use crate::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

/// What a literal token is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LiteralKind {
    /// A number, with its unit if it has one: `42`, `0xFF`, `500ms`, `2kB`, `40pct`.
    Number(Option<Unit>),
    Bool(bool),
}

/// A literal's token, with what it is.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LiteralToken {
    token: SyntaxToken,
    kind: LiteralKind,
}

impl LiteralToken {
    /// The token as a literal, if it is one. A unit literal's unit is the one its kind
    /// names, since the lexer gave it that kind from the same table.
    #[must_use]
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other kind is no literal"
    )]
    pub fn cast(token: SyntaxToken) -> Option<Self> {
        let kind = match token.kind() {
            SyntaxKind::NUMBER => LiteralKind::Number(None),
            SyntaxKind::KW_TRUE => LiteralKind::Bool(true),
            SyntaxKind::KW_FALSE => LiteralKind::Bool(false),
            SyntaxKind::DURATION_LIT | SyntaxKind::SIZE_LIT | SyntaxKind::PERCENT_LIT => {
                let (_, unit) = Unit::split(token.text())?;
                if unit.token_kind() != token.kind() {
                    return None;
                }
                LiteralKind::Number(Some(unit))
            }
            _ => return None,
        };
        Some(Self { token, kind })
    }

    #[must_use]
    pub fn syntax(&self) -> &SyntaxToken {
        &self.token
    }

    #[must_use]
    pub fn kind(&self) -> LiteralKind {
        self.kind
    }

    /// A number's text without its unit, as written: `1_500` of `1_500ms`. `None` for
    /// `true` and `false`.
    #[must_use]
    pub fn digits(&self) -> Option<&str> {
        let text = self.token.text();
        match self.kind {
            LiteralKind::Number(None) => Some(text),
            LiteralKind::Number(Some(unit)) => text.strip_suffix(unit.suffix()),
            LiteralKind::Bool(_) => None,
        }
    }
}

/// The first token directly under `node` that is a literal.
fn literal_in(node: &SyntaxNode) -> Option<LiteralToken> {
    node.children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .find_map(LiteralToken::cast)
}

impl LiteralExpr {
    /// The literal. `None` for a `...` placeholder, which stands where a value goes.
    #[must_use]
    pub fn literal(&self) -> Option<LiteralToken> {
        literal_in(self.syntax())
    }
}

impl LiteralPat {
    /// The literal of a number or boolean pattern; `None` for a string pattern, whose
    /// value is its [`string_expr`](Self::string_expr).
    #[must_use]
    pub fn literal(&self) -> Option<LiteralToken> {
        literal_in(self.syntax())
    }

    /// Whether a `-` stands before the number: `-1`.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.syntax()
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|token| token.kind() == SyntaxKind::MINUS)
    }
}

impl RateExpr {
    /// The count before `per`: `10` of `10 per 1m`.
    #[must_use]
    pub fn count(&self) -> Option<LiteralToken> {
        literal_in(self.syntax()).filter(|literal| literal.kind() == LiteralKind::Number(None))
    }

    /// The duration after `per`: `1m` of `10 per 1m`.
    #[must_use]
    pub fn period(&self) -> Option<LiteralToken> {
        self.syntax()
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .filter_map(LiteralToken::cast)
            .find(|literal| matches!(literal.kind(), LiteralKind::Number(Some(Unit::Duration(_)))))
    }
}
