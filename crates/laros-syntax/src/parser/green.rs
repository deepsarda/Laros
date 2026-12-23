//! Green-tree construction that never recurses, whatever the tree's depth (Compiler →
//! 10. The front end → The parser → Recovery: a 100,000-level tree goes through every
//! stage).
//!
//! rowan's `GreenNodeBuilder` interns small nodes in a `NodeCache` whose rehash
//! recomputes each cached node's hash recursively, which is quadratic and
//! stack-deep on long chains like `x.f().f()…`. [`TreeBuilder`] builds nodes
//! directly with `GreenNode::new` and interns only tokens (leaves, hashed shallowly),
//! so the tree is the same and its construction is linear.
//!
//! Freeing the tree without recursion is `tree::GreenRoot`'s.

use std::collections::HashMap;

use rowan::{GreenNode, GreenToken, Language, NodeOrToken};

use crate::{LarosLanguage, SyntaxKind};

type GreenElement = NodeOrToken<GreenNode, GreenToken>;

/// Builds a green tree bottom-up from `start_node`/`token`/`finish_node` calls.
#[derive(Debug, Default)]
pub(super) struct TreeBuilder<'t> {
    /// Open nodes: their kind and where their children start in `children`.
    parents: Vec<(SyntaxKind, usize)>,
    /// Finished children of every open node, flattened.
    children: Vec<GreenElement>,
    /// Interned tokens (equal tokens share one allocation; trees compare equal either way).
    tokens: HashMap<(SyntaxKind, &'t str), GreenToken>,
}

impl<'t> TreeBuilder<'t> {
    pub(super) fn start_node(&mut self, kind: SyntaxKind) {
        self.parents.push((kind, self.children.len()));
    }

    pub(super) fn token(&mut self, kind: SyntaxKind, text: &'t str) {
        let token = self
            .tokens
            .entry((kind, text))
            .or_insert_with(|| GreenToken::new(LarosLanguage::kind_to_raw(kind), text))
            .clone();
        self.children.push(NodeOrToken::Token(token));
    }

    pub(super) fn finish_node(&mut self) {
        let (kind, first_child) = self
            .parents
            .pop()
            .expect("finish_node without a matching start_node");
        let node = GreenNode::new(
            LarosLanguage::kind_to_raw(kind),
            self.children.drain(first_child..),
        );
        self.children.push(NodeOrToken::Node(node));
    }

    /// Returns the single finished root node.
    pub(super) fn finish(mut self) -> GreenNode {
        assert!(self.parents.is_empty(), "replay left a node open");
        assert_eq!(self.children.len(), 1, "replay must build exactly one root");
        match self.children.pop() {
            Some(NodeOrToken::Node(root)) => root,
            Some(NodeOrToken::Token(_)) | None => unreachable!("the root is always a node"),
        }
    }
}
