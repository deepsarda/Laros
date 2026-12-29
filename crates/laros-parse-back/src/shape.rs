//! The markup of a body as the check reads it: only what can change a parse.

use laros_base::{Arena, ArenaMap, Idx, Name};
use laros_hir::{ElementId, ExprId, StmtId};

use crate::names::NameClass;

pub type ShapeId = Idx<ShapeNode>;

/// Every piece of markup a body writes. It holds no position and no id of the body, so a
/// reworded sentence, another class or an edited handler leaves it equal, and nothing of the
/// check runs again. What a node was written as stands beside it, in [`ShapeOrigins`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct MarkupShape {
    pub nodes: Arena<ShapeNode>,
    /// The top nodes of each template, a piece of markup that's parsed on its own: first the
    /// body's own markup, then, in written order, each piece that's shown somewhere else, like
    /// what stands between a component's tags.
    pub templates: Vec<Vec<ShapeId>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ShapeNode {
    pub kind: ShapeKind,
    pub children: Vec<ShapeId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ShapeKind {
    Element {
        name: Name,
        class: NameClass,
        /// The attributes that change what the parser builds, as name and value.
        parse_attrs: Vec<(Name, String)>,
    },
    /// Written text, and whether it's all white space, which may stand in a table.
    Text { blank: bool },
    /// The text of a value: any text, so the check takes it for text that isn't blank.
    TextHole,
    /// Markup that isn't written here.
    Placeholder(Placeholder),
    /// The content of each branch, one after another. It's no element, so the parser reads its
    /// children as those of the element around it.
    Branch(BranchKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Placeholder {
    /// The tag of a component, a store, a built-in component or an imported SVG.
    Use,
    /// A value of type `Markup`: a prop, a constant, what a function returns.
    Value,
    /// A `SafeHtml` value, whose content nobody checks.
    SafeHtml,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BranchKind {
    If,
    Match,
    For,
    Boundary,
}

/// What each node of a [`MarkupShape`] was written as.
pub type ShapeOrigins = ArenaMap<ShapeId, Origin>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Origin {
    Element(ElementId),
    /// Text has no id of its own: it's the child of `parent` with this index.
    Text {
        parent: ElementId,
        child: usize,
    },
    Expr(ExprId),
    Stmt(StmtId),
}
