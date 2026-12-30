//! Naming a node of a body in a diagnostic: from a [`ResolveAnchor`] to the [`BodyNode`] a
//! diagnostic's anchor holds and back. Its source range is the body's source map's
//! ([`crate::BodySourceMap::node_range`]).

use laros_base::Idx;
use laros_diagnostics::{Anchor, BodyNode, BodyRef};

use super::ResolveAnchor;

impl ResolveAnchor {
    /// The [`BodyNode`] this names: the same arena and index.
    #[must_use]
    pub const fn to_body_node(self) -> BodyNode {
        match self {
            Self::Expr(id) => BodyNode::Expr(id.into_raw()),
            Self::Local(id) => BodyNode::Local(id.into_raw()),
            Self::TypeRef(id) => BodyNode::Type(id.into_raw()),
            Self::TypeSegment { ty, segment } => BodyNode::TypeSegment {
                ty: ty.into_raw(),
                segment,
            },
            Self::TypePath { ty, last } => BodyNode::TypePath {
                ty: ty.into_raw(),
                last,
            },
            Self::ExprName { expr, name } => BodyNode::ExprName {
                expr: expr.into_raw(),
                name,
            },
            Self::HeadField(value) => BodyNode::HeadField(value.into_raw()),
            Self::Pat(id) => BodyNode::Pat(id.into_raw()),
            Self::PatSegment { pat, segment } => BodyNode::PatSegment {
                pat: pat.into_raw(),
                segment,
            },
            Self::PatPath { pat, last } => BodyNode::PatPath {
                pat: pat.into_raw(),
                last,
            },
            Self::TypeParam { function, param } => BodyNode::TypeParam {
                function: function.into_raw(),
                param,
            },
            Self::Element(id) => BodyNode::Element(id.into_raw()),
            Self::ElementName(id) => BodyNode::ElementName(id.into_raw()),
            Self::ElementEndName(id) => BodyNode::ElementEndName(id.into_raw()),
            Self::AttrName { element, attr } => BodyNode::AttrName {
                element: element.into_raw(),
                attr,
            },
            Self::Text { element, child } => BodyNode::Text {
                element: element.into_raw(),
                child,
            },
            Self::Stmt(id) => BodyNode::Stmt(id.into_raw()),
            Self::StmtWord(id) => BodyNode::StmtWord(id.into_raw()),
            Self::StmtHead(id) => BodyNode::StmtHead(id.into_raw()),
        }
    }

    /// The typed node `node` names: the same arena and index.
    #[must_use]
    pub const fn from_body_node(node: BodyNode) -> Self {
        match node {
            BodyNode::Expr(raw) => Self::Expr(Idx::from_raw(raw)),
            BodyNode::Local(raw) => Self::Local(Idx::from_raw(raw)),
            BodyNode::Type(raw) => Self::TypeRef(Idx::from_raw(raw)),
            BodyNode::TypeSegment { ty, segment } => Self::TypeSegment {
                ty: Idx::from_raw(ty),
                segment,
            },
            BodyNode::TypePath { ty, last } => Self::TypePath {
                ty: Idx::from_raw(ty),
                last,
            },
            BodyNode::ExprName { expr, name } => Self::ExprName {
                expr: Idx::from_raw(expr),
                name,
            },
            BodyNode::HeadField(raw) => Self::HeadField(Idx::from_raw(raw)),
            BodyNode::Pat(raw) => Self::Pat(Idx::from_raw(raw)),
            BodyNode::PatSegment { pat, segment } => Self::PatSegment {
                pat: Idx::from_raw(pat),
                segment,
            },
            BodyNode::PatPath { pat, last } => Self::PatPath {
                pat: Idx::from_raw(pat),
                last,
            },
            BodyNode::TypeParam { function, param } => Self::TypeParam {
                function: Idx::from_raw(function),
                param,
            },
            BodyNode::Element(raw) => Self::Element(Idx::from_raw(raw)),
            BodyNode::ElementName(raw) => Self::ElementName(Idx::from_raw(raw)),
            BodyNode::ElementEndName(raw) => Self::ElementEndName(Idx::from_raw(raw)),
            BodyNode::AttrName { element, attr } => Self::AttrName {
                element: Idx::from_raw(element),
                attr,
            },
            BodyNode::Text { element, child } => Self::Text {
                element: Idx::from_raw(element),
                child,
            },
            BodyNode::Stmt(raw) => Self::Stmt(Idx::from_raw(raw)),
            BodyNode::StmtWord(raw) => Self::StmtWord(Idx::from_raw(raw)),
            BodyNode::StmtHead(raw) => Self::StmtHead(Idx::from_raw(raw)),
        }
    }

    /// The node of a body `anchor` names, if it names one.
    #[must_use]
    pub const fn of(anchor: &Anchor) -> Option<Self> {
        if let Anchor::Body { node, .. } = anchor {
            Some(Self::from_body_node(*node))
        } else {
            None
        }
    }

    /// The diagnostic anchor naming this node of `body`.
    #[must_use]
    pub fn in_body(self, body: &BodyRef) -> Anchor {
        Anchor::Body {
            body: body.clone(),
            node: self.to_body_node(),
        }
    }
}
