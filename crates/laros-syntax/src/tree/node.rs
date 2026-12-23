//! Nodes, tokens and elements of the syntax tree.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use laros_base::TextRange;

use super::GreenRoot;
use super::iter::{FromRaw, Kept, SyntaxElementChildren, SyntaxNodeChildren};
use super::text::SyntaxText;
use crate::{LarosLanguage, SyntaxKind};

type RawNode = rowan::SyntaxNode<LarosLanguage>;
type RawToken = rowan::SyntaxToken<LarosLanguage>;

/// A node of the syntax tree: its kind, its place in the text, and its neighbours.
/// Cheap to clone; equal to another handle on the same node of the same tree.
#[derive(Clone)]
pub struct SyntaxNode {
    // Field order is drop order: the rowan handle goes before the root it may be the
    // last to read (see the module docs of `tree`).
    raw: RawNode,
    keep: Arc<GreenRoot>,
}

/// A token of the syntax tree, trivia included.
#[derive(Clone)]
pub struct SyntaxToken {
    // Field order is drop order, as for `SyntaxNode`.
    raw: RawToken,
    keep: Arc<GreenRoot>,
}

/// A child of a node: a node or a token.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SyntaxElement {
    Node(SyntaxNode),
    Token(SyntaxToken),
}

impl SyntaxNode {
    /// The red root over a parse's green tree.
    pub(crate) fn new_root(keep: Arc<GreenRoot>) -> Self {
        let raw = RawNode::new_root(keep.node().clone());
        Self { raw, keep }
    }

    pub(super) fn new(raw: RawNode, keep: Arc<GreenRoot>) -> Self {
        Self { raw, keep }
    }

    fn wrap<T: FromRaw>(&self, raw: T::Raw) -> T {
        T::from_raw(raw, &self.keep)
    }

    #[must_use]
    pub fn kind(&self) -> SyntaxKind {
        self.raw.kind()
    }

    #[must_use]
    pub fn text_range(&self) -> TextRange {
        self.raw.text_range()
    }

    /// Its position among its parent's children, tokens counted.
    #[must_use]
    pub fn index(&self) -> usize {
        self.raw.index()
    }

    #[must_use]
    pub fn text(&self) -> SyntaxText {
        SyntaxText::new(self.raw.text(), &self.keep)
    }

    #[must_use]
    pub fn parent(&self) -> Option<Self> {
        self.raw.parent().map(|raw| self.wrap(raw))
    }

    /// This node, then its parent, and so on up to the root.
    pub fn ancestors(&self) -> impl Iterator<Item = Self> + use<> {
        Kept::new(self.raw.ancestors(), &self.keep)
    }

    #[must_use]
    pub fn children(&self) -> SyntaxNodeChildren {
        SyntaxNodeChildren(Kept::new(self.raw.children(), &self.keep))
    }

    #[must_use]
    pub fn children_with_tokens(&self) -> SyntaxElementChildren {
        SyntaxElementChildren(Kept::new(self.raw.children_with_tokens(), &self.keep))
    }

    #[must_use]
    pub fn first_child(&self) -> Option<Self> {
        self.raw.first_child().map(|raw| self.wrap(raw))
    }

    #[must_use]
    pub fn last_child(&self) -> Option<Self> {
        self.raw.last_child().map(|raw| self.wrap(raw))
    }

    #[must_use]
    pub fn first_child_or_token(&self) -> Option<SyntaxElement> {
        self.raw.first_child_or_token().map(|raw| self.wrap(raw))
    }

    #[must_use]
    pub fn last_child_or_token(&self) -> Option<SyntaxElement> {
        self.raw.last_child_or_token().map(|raw| self.wrap(raw))
    }

    #[must_use]
    pub fn next_sibling(&self) -> Option<Self> {
        self.raw.next_sibling().map(|raw| self.wrap(raw))
    }

    #[must_use]
    pub fn prev_sibling(&self) -> Option<Self> {
        self.raw.prev_sibling().map(|raw| self.wrap(raw))
    }

    #[must_use]
    pub fn next_sibling_or_token(&self) -> Option<SyntaxElement> {
        self.raw.next_sibling_or_token().map(|raw| self.wrap(raw))
    }

    #[must_use]
    pub fn prev_sibling_or_token(&self) -> Option<SyntaxElement> {
        self.raw.prev_sibling_or_token().map(|raw| self.wrap(raw))
    }

    /// The first token under this node, in text order.
    #[must_use]
    pub fn first_token(&self) -> Option<SyntaxToken> {
        edge_token(&self.raw, Walk::Forward).map(|raw| self.wrap(raw))
    }

    /// The last token under this node, in text order.
    #[must_use]
    pub fn last_token(&self) -> Option<SyntaxToken> {
        edge_token(&self.raw, Walk::Backward).map(|raw| self.wrap(raw))
    }

    /// This node and every node under it, in preorder. Walks with no recursion.
    pub fn descendants(&self) -> impl Iterator<Item = Self> + use<> {
        Kept::new(self.raw.descendants(), &self.keep)
    }

    /// This node and every node and token under it, in preorder. Walks with no recursion.
    pub fn descendants_with_tokens(&self) -> impl Iterator<Item = SyntaxElement> + use<> {
        Kept::new(self.raw.descendants_with_tokens(), &self.keep)
    }

    /// The smallest node or token whose range covers `range`, which must lie within this
    /// node's.
    #[must_use]
    pub fn covering_element(&self, range: TextRange) -> SyntaxElement {
        self.wrap(self.raw.covering_element(range))
    }

    /// The child whose range covers `range`, if one does.
    #[must_use]
    pub fn child_or_token_at_range(&self, range: TextRange) -> Option<SyntaxElement> {
        self.raw
            .child_or_token_at_range(range)
            .map(|raw| self.wrap(raw))
    }
}

impl SyntaxToken {
    pub(super) fn new(raw: RawToken, keep: Arc<GreenRoot>) -> Self {
        Self { raw, keep }
    }

    fn wrap<T: FromRaw>(&self, raw: T::Raw) -> T {
        T::from_raw(raw, &self.keep)
    }

    #[must_use]
    pub fn kind(&self) -> SyntaxKind {
        self.raw.kind()
    }

    #[must_use]
    pub fn text_range(&self) -> TextRange {
        self.raw.text_range()
    }

    /// Its position among its parent's children, nodes counted.
    #[must_use]
    pub fn index(&self) -> usize {
        self.raw.index()
    }

    #[must_use]
    pub fn text(&self) -> &str {
        self.raw.text()
    }

    #[must_use]
    pub fn parent(&self) -> Option<SyntaxNode> {
        self.raw.parent().map(|raw| self.wrap(raw))
    }

    /// Its parent, then the parent's parent, and so on up to the root.
    pub fn parent_ancestors(&self) -> impl Iterator<Item = SyntaxNode> + use<> {
        Kept::new(self.raw.parent_ancestors(), &self.keep)
    }

    #[must_use]
    pub fn next_sibling_or_token(&self) -> Option<SyntaxElement> {
        self.raw.next_sibling_or_token().map(|raw| self.wrap(raw))
    }

    #[must_use]
    pub fn prev_sibling_or_token(&self) -> Option<SyntaxElement> {
        self.raw.prev_sibling_or_token().map(|raw| self.wrap(raw))
    }

    /// The next token of the whole tree, in text order.
    #[must_use]
    pub fn next_token(&self) -> Option<Self> {
        neighbour_token(&self.raw, Walk::Forward).map(|raw| self.wrap(raw))
    }

    /// The previous token of the whole tree, in text order.
    #[must_use]
    pub fn prev_token(&self) -> Option<Self> {
        neighbour_token(&self.raw, Walk::Backward).map(|raw| self.wrap(raw))
    }
}

impl SyntaxElement {
    #[must_use]
    pub fn kind(&self) -> SyntaxKind {
        match self {
            Self::Node(node) => node.kind(),
            Self::Token(token) => token.kind(),
        }
    }

    #[must_use]
    pub fn text_range(&self) -> TextRange {
        match self {
            Self::Node(node) => node.text_range(),
            Self::Token(token) => token.text_range(),
        }
    }

    #[must_use]
    pub fn index(&self) -> usize {
        match self {
            Self::Node(node) => node.index(),
            Self::Token(token) => token.index(),
        }
    }

    #[must_use]
    pub fn parent(&self) -> Option<SyntaxNode> {
        match self {
            Self::Node(node) => node.parent(),
            Self::Token(token) => token.parent(),
        }
    }

    #[must_use]
    pub fn next_sibling_or_token(&self) -> Option<Self> {
        match self {
            Self::Node(node) => node.next_sibling_or_token(),
            Self::Token(token) => token.next_sibling_or_token(),
        }
    }

    #[must_use]
    pub fn prev_sibling_or_token(&self) -> Option<Self> {
        match self {
            Self::Node(node) => node.prev_sibling_or_token(),
            Self::Token(token) => token.prev_sibling_or_token(),
        }
    }

    #[must_use]
    pub fn into_node(self) -> Option<SyntaxNode> {
        match self {
            Self::Node(node) => Some(node),
            Self::Token(_) => None,
        }
    }

    #[must_use]
    pub fn into_token(self) -> Option<SyntaxToken> {
        match self {
            Self::Node(_) => None,
            Self::Token(token) => Some(token),
        }
    }

    #[must_use]
    pub fn as_node(&self) -> Option<&SyntaxNode> {
        match self {
            Self::Node(node) => Some(node),
            Self::Token(_) => None,
        }
    }

    #[must_use]
    pub fn as_token(&self) -> Option<&SyntaxToken> {
        match self {
            Self::Node(_) => None,
            Self::Token(token) => Some(token),
        }
    }
}

impl From<SyntaxNode> for SyntaxElement {
    fn from(node: SyntaxNode) -> Self {
        Self::Node(node)
    }
}

impl From<SyntaxToken> for SyntaxElement {
    fn from(token: SyntaxToken) -> Self {
        Self::Token(token)
    }
}

// Identity, formatting and hashing are the rowan handle's: the root it keeps is the same
// for every handle of one tree.

impl PartialEq for SyntaxNode {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl Eq for SyntaxNode {}

impl Hash for SyntaxNode {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.hash(state);
    }
}

impl PartialEq for SyntaxToken {
    fn eq(&self, other: &Self) -> bool {
        self.raw == other.raw
    }
}

impl Eq for SyntaxToken {}

impl Hash for SyntaxToken {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.raw.hash(state);
    }
}

/// `KIND@start..end`; with `{:#?}`, the whole subtree, one element a line.
impl fmt::Debug for SyntaxNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.raw, f)
    }
}

/// The node's text.
impl fmt::Display for SyntaxNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.raw, f)
    }
}

/// `KIND@start..end "text"`.
impl fmt::Debug for SyntaxToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.raw, f)
    }
}

/// The token's text.
impl fmt::Display for SyntaxToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.raw, f)
    }
}

impl fmt::Display for SyntaxElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Node(node) => fmt::Display::fmt(node, f),
            Self::Token(token) => fmt::Display::fmt(token, f),
        }
    }
}

// Token walks. rowan finds a node's first or last token by recursion, one call a level,
// and stops at an empty first or last child; these walk in a loop, and step past empty
// nodes (an empty `CONTENT`) to the next token in the walk's direction.

/// Which way a walk over tokens goes, in text order.
#[derive(Clone, Copy)]
enum Walk {
    Forward,
    Backward,
}

type RawElement = rowan::SyntaxElement<LarosLanguage>;

impl Walk {
    /// The child a walk meets first inside `node`.
    fn entry(self, node: &RawNode) -> Option<RawElement> {
        match self {
            Self::Forward => node.first_child_or_token(),
            Self::Backward => node.last_child_or_token(),
        }
    }

    /// The sibling a walk meets after `element`.
    fn step(self, element: &RawElement) -> Option<RawElement> {
        match self {
            Self::Forward => element.next_sibling_or_token(),
            Self::Backward => element.prev_sibling_or_token(),
        }
    }
}

/// The first token a walk meets inside `node`: its first token walking forward, its last
/// walking backward.
fn edge_token(node: &RawNode, walk: Walk) -> Option<RawToken> {
    let mut at = walk.entry(node)?;
    loop {
        let inner = match at {
            rowan::NodeOrToken::Token(token) => return Some(token),
            rowan::NodeOrToken::Node(inner) => inner,
        };
        if let Some(child) = walk.entry(&inner) {
            at = child;
            continue;
        }
        // An empty node: step past it, out of every node it ends, but not out of `node`.
        let mut from = rowan::NodeOrToken::Node(inner);
        at = loop {
            if let Some(sibling) = walk.step(&from) {
                break sibling;
            }
            let parent = from.parent()?;
            if &parent == node {
                return None;
            }
            from = rowan::NodeOrToken::Node(parent);
        };
    }
}

/// The token a walk meets after `token`, in the whole tree.
fn neighbour_token(token: &RawToken, walk: Walk) -> Option<RawToken> {
    let mut from = rowan::NodeOrToken::Token(token.clone());
    loop {
        match walk.step(&from) {
            Some(rowan::NodeOrToken::Token(token)) => return Some(token),
            Some(rowan::NodeOrToken::Node(node)) => {
                if let Some(token) = edge_token(&node, walk) {
                    return Some(token);
                }
                from = rowan::NodeOrToken::Node(node);
            }
            None => from = rowan::NodeOrToken::Node(from.parent()?),
        }
    }
}
