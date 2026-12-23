//! Iterators over a tree that keep its [`GreenRoot`] for the handles they yield.

use std::marker::PhantomData;
use std::sync::Arc;

use super::GreenRoot;
use super::node::{SyntaxElement, SyntaxNode, SyntaxToken};
use crate::LarosLanguage;

/// A rowan value that becomes a Laros handle once it's given the tree's root to keep.
pub(super) trait FromRaw {
    type Raw;

    fn from_raw(raw: Self::Raw, keep: &Arc<GreenRoot>) -> Self;
}

impl FromRaw for SyntaxNode {
    type Raw = rowan::SyntaxNode<LarosLanguage>;

    fn from_raw(raw: Self::Raw, keep: &Arc<GreenRoot>) -> Self {
        Self::new(raw, Arc::clone(keep))
    }
}

impl FromRaw for SyntaxToken {
    type Raw = rowan::SyntaxToken<LarosLanguage>;

    fn from_raw(raw: Self::Raw, keep: &Arc<GreenRoot>) -> Self {
        Self::new(raw, Arc::clone(keep))
    }
}

impl FromRaw for SyntaxElement {
    type Raw = rowan::SyntaxElement<LarosLanguage>;

    fn from_raw(raw: Self::Raw, keep: &Arc<GreenRoot>) -> Self {
        match raw {
            rowan::NodeOrToken::Node(node) => Self::Node(SyntaxNode::from_raw(node, keep)),
            rowan::NodeOrToken::Token(token) => Self::Token(SyntaxToken::from_raw(token, keep)),
        }
    }
}

/// A rowan iterator, and the root the `T`s it yields keep.
#[derive(Debug, Clone)]
pub(super) struct Kept<I, T> {
    // Field order is drop order: the rowan iterator holds a red node, which must go
    // before the root it may be the last to read.
    raw: I,
    keep: Arc<GreenRoot>,
    item: PhantomData<fn() -> T>,
}

impl<I, T> Kept<I, T> {
    pub(super) fn new(raw: I, keep: &Arc<GreenRoot>) -> Self {
        Self {
            raw,
            keep: Arc::clone(keep),
            item: PhantomData,
        }
    }
}

impl<I, T> Iterator for Kept<I, T>
where
    I: Iterator<Item = T::Raw>,
    T: FromRaw,
{
    type Item = T;

    fn next(&mut self) -> Option<T> {
        self.raw.next().map(|raw| T::from_raw(raw, &self.keep))
    }
}

/// The child nodes of a node, in order.
#[derive(Debug, Clone)]
pub struct SyntaxNodeChildren(
    pub(super) Kept<rowan::SyntaxNodeChildren<LarosLanguage>, SyntaxNode>,
);

impl Iterator for SyntaxNodeChildren {
    type Item = SyntaxNode;

    fn next(&mut self) -> Option<SyntaxNode> {
        self.0.next()
    }
}

/// The child nodes and tokens of a node, in order.
#[derive(Debug, Clone)]
pub struct SyntaxElementChildren(
    pub(super) Kept<rowan::SyntaxElementChildren<LarosLanguage>, SyntaxElement>,
);

impl Iterator for SyntaxElementChildren {
    type Item = SyntaxElement;

    fn next(&mut self) -> Option<SyntaxElement> {
        self.0.next()
    }
}
