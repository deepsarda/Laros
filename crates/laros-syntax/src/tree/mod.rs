//! The syntax tree a [`Parse`](crate::Parse) hands out: its nodes, tokens and elements,
//! their text, and pointers back to nodes, over rowan's red tree.
//!
//! A tree can be 100,000 levels deep with no error in it, and every stage walks it with
//! no overflow (Compiler → 10. The front end → The parser → Recovery, "That limit bounds
//! nesting, not the tree's depth"). Freeing it is a walk too: rowan frees a green node's
//! children by recursion, so only [`GreenRoot`]'s loop frees a deep tree safely, and the
//! loop only frees it when the `GreenRoot` holds the last reference to the root.
//! Comparing two trees is a walk for the same reason: rowan compares green nodes by
//! recursion, so `GreenRoot` compares them with its own loop, and nothing hashes a tree.
//!
//! So every handle here (node, token, element, text, child iterator) holds the parse's
//! `GreenRoot` beside its rowan handle, and drops the rowan handle first. Whichever handle
//! goes last, in any order and on any thread, the red tree is gone before the `GreenRoot`
//! is, and the loop frees the green tree. No handle gives out a green node, so nothing else
//! can hold the tree past its `GreenRoot`.

mod green_root;
mod iter;
mod node;
mod ptr;
mod text;

pub(crate) use green_root::GreenRoot;
pub use iter::{SyntaxElementChildren, SyntaxNodeChildren};
pub use node::{SyntaxElement, SyntaxNode, SyntaxToken};
pub use ptr::SyntaxNodePtr;
pub use text::SyntaxText;
