//! Typed AST views generated from `laros.ungram` over lossless `rowan` CST nodes
//! (`docs/design.md:28587-28641`).

#[allow(clippy::all, dead_code, unreachable_pub)]
mod generated;

use std::marker::PhantomData;

use rowan::SyntaxNodeChildren;

use crate::{LarosLanguage, SyntaxKind, SyntaxNode};

pub use generated::*;

/// Trait implemented by every typed AST view over a `rowan::SyntaxNode`.
pub trait AstNode: Sized {
    /// Returns `true` if `kind` can be cast to `Self`.
    fn can_cast(kind: SyntaxKind) -> bool;

    /// Casts a `SyntaxNode` into `Self` if its kind matches.
    fn cast(syntax: SyntaxNode) -> Option<Self>;

    /// Borrows the underlying lossless `SyntaxNode`.
    fn syntax(&self) -> &SyntaxNode;
}

/// Iterator over typed child AST nodes of a given parent `SyntaxNode`.
#[derive(Debug, Clone)]
pub struct AstChildren<N> {
    inner: SyntaxNodeChildren<LarosLanguage>,
    ph: PhantomData<N>,
}

impl<N> AstChildren<N> {
    fn new(parent: &SyntaxNode) -> Self {
        Self {
            inner: parent.children(),
            ph: PhantomData,
        }
    }
}

impl<N: AstNode> Iterator for AstChildren<N> {
    type Item = N;

    fn next(&mut self) -> Option<N> {
        self.inner.find_map(N::cast)
    }
}

pub(crate) mod support {
    use super::{AstChildren, AstNode, SyntaxNode};

    pub(crate) fn child<N: AstNode>(parent: &SyntaxNode) -> Option<N> {
        parent.children().find_map(N::cast)
    }

    pub(crate) fn children<N: AstNode>(parent: &SyntaxNode) -> AstChildren<N> {
        AstChildren::new(parent)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn ungrammar_has_exact_one_to_one_parity_with_syntax_kind_nodes() {
        // Every composite SyntaxKind (except `ERROR`, which has no typed AST view)
        // must have a production in `laros.ungram`, and vice versa (`docs/design.md:28626`).
        let expected: BTreeSet<SyntaxKind> = SyntaxKind::ALL_NODE_KINDS
            .iter()
            .copied()
            .filter(|&k| k != SyntaxKind::ERROR)
            .collect();
        let actual: BTreeSet<SyntaxKind> = UNGRAMMAR_NODE_KINDS.iter().copied().collect();

        let missing_from_ungram: Vec<SyntaxKind> = expected.difference(&actual).copied().collect();
        let extra_in_ungram: Vec<SyntaxKind> = actual.difference(&expected).copied().collect();

        assert!(
            missing_from_ungram.is_empty() && extra_in_ungram.is_empty(),
            "laros.ungram and SyntaxKind::ALL_NODE_KINDS are out of sync!\n\
             missing from laros.ungram: {missing_from_ungram:?}\n\
             extra in laros.ungram:     {extra_in_ungram:?}"
        );
    }
}
