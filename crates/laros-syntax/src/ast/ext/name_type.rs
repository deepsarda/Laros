//! The parts of a type's name, which are tokens, not nodes, so no generated accessor finds them.

use crate::ast::{AstNode, NameType};
use crate::{SyntaxElement, SyntaxKind, SyntaxToken};

impl NameType {
    /// The parts of the name, in written order: `Stripe`, `Checkout` and `Session` in
    /// `Stripe.Checkout.Session`, or the one word of `number` or `void`. They are the type's
    /// own tokens without trivia and the `.` between them; the type arguments are a node of
    /// their own, so none of theirs is among them.
    pub fn segments(&self) -> impl Iterator<Item = SyntaxToken> + use<> {
        self.syntax()
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .filter(|token| !token.kind().is_trivia() && token.kind() != SyntaxKind::DOT)
    }
}
