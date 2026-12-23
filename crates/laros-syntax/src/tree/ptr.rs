//! A pointer to a node that holds no part of its tree.

use std::cmp::Ordering;
use std::iter;

use laros_base::TextRange;

use super::SyntaxNode;
use crate::SyntaxKind;

/// Names a node by its kind and range, so it can be kept without keeping its tree, and
/// found again in the same tree or in one parsed from the same text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SyntaxNodePtr {
    kind: SyntaxKind,
    range: TextRange,
}

impl SyntaxNodePtr {
    #[must_use]
    pub fn new(node: &SyntaxNode) -> Self {
        Self {
            kind: node.kind(),
            range: node.text_range(),
        }
    }

    #[must_use]
    pub fn kind(&self) -> SyntaxKind {
        self.kind
    }

    #[must_use]
    pub fn text_range(&self) -> TextRange {
        self.range
    }

    /// The node this points to under `root`, a tree's root, going down by range: linear
    /// in the tree's depth, logarithmic in its width.
    #[must_use]
    pub fn try_to_node(&self, root: &SyntaxNode) -> Option<SyntaxNode> {
        if root.parent().is_some() {
            return None;
        }
        iter::successors(Some(root.clone()), |node| {
            node.child_or_token_at_range(self.range)?.into_node()
        })
        .find(|node| node.text_range() == self.range && node.kind() == self.kind)
    }

    /// [`Self::try_to_node`], for a pointer known to come from `root`'s tree.
    ///
    /// # Panics
    ///
    /// When no node of `root`'s tree has this pointer's kind and range.
    #[must_use]
    pub fn to_node(&self, root: &SyntaxNode) -> SyntaxNode {
        self.try_to_node(root)
            .unwrap_or_else(|| panic!("can't resolve {self:?} with {root:?}"))
    }
}

/// Text order: by where the node starts, then where it ends, then its kind.
impl Ord for SyntaxNodePtr {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.range.start(), self.range.end(), self.kind).cmp(&(
            other.range.start(),
            other.range.end(),
            other.kind,
        ))
    }
}

impl PartialOrd for SyntaxNodePtr {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
