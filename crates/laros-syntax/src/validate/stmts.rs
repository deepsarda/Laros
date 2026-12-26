//! Statements' rules that the tree shows and the parser accepts.

use laros_diagnostics::messages::{S154, S155};

use super::Errors;
use crate::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

/// The target of `assign`, a statement's or a lambda's body: a name, then its fields and items,
/// `Target = identifier { "." identifier | "[" Expression "]" }` (Language specification →
/// Statements → Grammar). Any other value is an error (`S154`), and so is a `?.` on the way
/// (`S155`): a target can't step through a nullable (Statements → Assignment, rule 6).
///
/// The parser reads any expression before the `=`, so what stands in one still resolves. Where it found a
/// mistake in it, that's the one error.
pub(super) fn validate_assignment(
    assign: &SyntaxNode,
    is_in_an_impl: bool,
    errors: &mut Errors<'_>,
) {
    let Some(target) = assign.children().next() else {
        return;
    };
    // An assignment in an `@{ }` has its own error (`S031`).
    let is_in_text = |parent: SyntaxNode| parent.kind() == SyntaxKind::INSERTION_EXPR;
    let mut parts = std::iter::once(target.clone()).chain(target.children());
    if assign.parent().is_some_and(is_in_text) || parts.any(|part| part.kind() == SyntaxKind::ERROR)
    {
        return;
    }
    let whole = target.text_range();
    let mut part = target;
    loop {
        match part.kind() {
            SyntaxKind::FIELD_EXPR => {
                let Some(owner) = part.children().next() else {
                    return;
                };
                if tokens(&part).any(|token| token.kind() == SyntaxKind::QUESTION_DOT) {
                    errors.push(S155 {}, whole);
                    return;
                }
                part = owner;
            }
            SyntaxKind::INDEX_EXPR => {
                let Some(owner) = part.children().next() else {
                    return;
                };
                part = owner;
            }
            // `...` stands for the code an example leaves out.
            SyntaxKind::PATH_EXPR | SyntaxKind::LITERAL_EXPR
                if tokens(&part).any(|token| {
                    matches!(token.kind(), SyntaxKind::NAME | SyntaxKind::PLACEHOLDER)
                }) =>
            {
                return;
            }
            // Name lookup says that there's no `self` here (`F039`).
            SyntaxKind::SELF_EXPR if !is_in_an_impl => return,
            _ => {
                errors.push(S154 {}, whole);
                return;
            }
        }
    }
}

/// The tokens directly in `node`, blanks and comments left out.
fn tokens(node: &SyntaxNode) -> impl Iterator<Item = SyntaxToken> + use<> {
    node.children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter(|token| !token.kind().is_trivia())
}
