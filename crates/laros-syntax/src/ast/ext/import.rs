//! The `*` of an import specifier, a token no position-based accessor can find.

use crate::ast::{AstNode, ImportSpec};
use crate::{SyntaxElement, SyntaxKind, SyntaxToken};

impl ImportSpec {
    /// The `*` of `* as name`, which imports the whole module under the alias's name; `None`
    /// for a name or a string.
    #[must_use]
    pub fn star_token(&self) -> Option<SyntaxToken> {
        self.syntax()
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .find(|token| token.kind() == SyntaxKind::STAR)
    }
}
