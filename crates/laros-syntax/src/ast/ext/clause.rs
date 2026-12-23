//! The word a clause starts with: a name token, since the words are contextual keywords, so no
//! generated accessor reads it. It's decoded here once, and later stages match on the enum.

use crate::ast::{AstNode, Clause};
use crate::{SyntaxElement, SyntaxToken};

/// The word a clause of a declaration's signature starts with: `requires`, `uses` and
/// `reports` list types, and `where` bounds type parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ClauseKeyword {
    Requires,
    Uses,
    Reports,
    Where,
}

impl ClauseKeyword {
    /// The clause word `text` is, if it's one, in exact letter case.
    #[must_use]
    pub fn from_text(text: &str) -> Option<Self> {
        match text {
            "requires" => Some(Self::Requires),
            "uses" => Some(Self::Uses),
            "reports" => Some(Self::Reports),
            "where" => Some(Self::Where),
            _ => None,
        }
    }

    /// The word, as it's written.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Requires => "requires",
            Self::Uses => "uses",
            Self::Reports => "reports",
            Self::Where => "where",
        }
    }
}

impl Clause {
    /// The clause's first token, its word.
    #[must_use]
    pub fn keyword_token(&self) -> Option<SyntaxToken> {
        self.syntax()
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .find(|token| !token.kind().is_trivia())
    }

    /// The word the clause starts with. The parser starts a clause only at one of the four
    /// words, so this is `None` only for a node it didn't make.
    #[must_use]
    pub fn keyword(&self) -> Option<ClauseKeyword> {
        ClauseKeyword::from_text(self.keyword_token()?.text())
    }
}
