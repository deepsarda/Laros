//! The owner of a parse's green tree, which compares and frees it without recursion.

use std::ptr;

use rowan::{GreenNode, GreenNodeData, NodeOrToken};

/// Owns a parse's green root, and compares and frees the tree with an explicit stack.
///
/// Every syntax handle holds this beside its rowan handle (see the [module
/// docs](super)), so when it goes, it holds the last reference to the root.
///
/// rowan's own equality and hash of a green node recurse once per level, so neither is
/// derived here: two trees are compared by [`PartialEq`] below, and a tree is never hashed.
/// Its `Debug` is rowan's, which prints the root alone.
#[derive(Debug, Clone)]
pub(crate) struct GreenRoot(Option<GreenNode>);

impl GreenRoot {
    pub(crate) fn new(root: GreenNode) -> Self {
        Self(Some(root))
    }

    pub(crate) fn node(&self) -> &GreenNode {
        self.0
            .as_ref()
            .expect("green root is only taken while dropping")
    }
}

/// Two trees are equal when they hold the same nodes and tokens in the same places. The
/// walk goes node by node with an explicit stack, so a tree of any depth compares on any
/// stack, and a subtree both trees share is equal without a walk.
impl PartialEq for GreenRoot {
    fn eq(&self, other: &Self) -> bool {
        let mut pending: Vec<(&GreenNodeData, &GreenNodeData)> = vec![(self.node(), other.node())];
        while let Some((left, right)) = pending.pop() {
            if ptr::eq(left, right) {
                continue;
            }
            if left.kind() != right.kind()
                || left.text_len() != right.text_len()
                || left.children().len() != right.children().len()
            {
                return false;
            }
            for pair in left.children().zip(right.children()) {
                match pair {
                    (NodeOrToken::Node(left), NodeOrToken::Node(right)) => {
                        pending.push((left, right));
                    }
                    // A token is its kind and its text: comparing it never recurses.
                    (NodeOrToken::Token(left), NodeOrToken::Token(right)) => {
                        if left != right {
                            return false;
                        }
                    }
                    (NodeOrToken::Node(_), NodeOrToken::Token(_))
                    | (NodeOrToken::Token(_), NodeOrToken::Node(_)) => return false,
                }
            }
        }
        true
    }
}

impl Eq for GreenRoot {}

impl Drop for GreenRoot {
    fn drop(&mut self) {
        // Hold a reference to every child before releasing its parent, so releasing a
        // node only ever frees that node: its children are still referenced here.
        let mut pending: Vec<GreenNode> = self.0.take().into_iter().collect();
        while let Some(node) = pending.pop() {
            pending.extend(
                node.children()
                    .filter_map(NodeOrToken::into_node)
                    .map(ToOwned::to_owned),
            );
            drop(node);
        }
    }
}
