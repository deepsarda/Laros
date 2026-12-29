//! The markup of a body as the check reads it: only what can change a parse.

use laros_base::{Arena, ArenaMap, Idx, ItemKey, Name};
use laros_hir::{ElementId, ExprId, StmtId};

use crate::names::NameClass;

pub type ShapeId = Idx<ShapeNode>;

/// The place of a template in [`MarkupShape::templates`].
pub type TemplateId = usize;

/// Every piece of markup a body writes. It holds no position and no id of the body, so a
/// reworded sentence, another class or an edited handler leaves it equal, and nothing of the
/// check runs again. What a node was written as stands beside it, in [`ShapeOrigins`].
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct MarkupShape {
    pub nodes: Arena<ShapeNode>,
    /// The top nodes of each template, a piece of markup that's parsed on its own: first what the
    /// body shows where it's used, then each piece that's shown somewhere else, in the order in
    /// which that markup leads to them. So what stands between a component's tags can come before
    /// a constant that's written above it, but inserted below. What nothing shows is last.
    pub templates: Vec<Vec<ShapeId>>,
}

impl MarkupShape {
    /// The template that's shown where the body is used.
    pub const BODY: TemplateId = 0;
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ShapeNode {
    pub kind: ShapeKind,
    pub children: Vec<ShapeId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ShapeKind {
    /// An element, or a built-in component that shows as one: a `<Modal>` is a `<dialog>`.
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
    /// The markup of another body: a component's, or that of a function or a constant of a file.
    Use {
        item: ItemKey,
        /// The markup it's handed.
        fills: Vec<Fill>,
    },
    /// A template of this body, shown here: a constant's markup, or a local function's.
    Shown(TemplateId),
    /// The markup that this body is handed as one of its props or parameters.
    Insert(Param),
    /// Markup that nobody can read here: a `SafeHtml` value, or markup kept in state, a record or
    /// a list.
    Unchecked,
    /// The content of each branch, one after another. It's no element, so the parser reads its
    /// children as those of the element around it.
    Branch(BranchKind),
}

/// A prop or a parameter of a body.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Param {
    pub name: Name,
    /// Its place among the parameters, counted from 0.
    pub place: usize,
}

/// A piece of markup that a use hands to the body it uses.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Fill {
    pub to: FillTo,
    pub template: TemplateId,
}

/// The parameter that a use names: by name, or by its place in a call.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FillTo {
    Name(Name),
    Place(usize),
}

impl FillTo {
    pub(crate) fn is(&self, param: &Param) -> bool {
        match self {
            Self::Name(name) => *name == param.name,
            Self::Place(place) => *place == param.place,
        }
    }
}

/// What shows its content where it stands itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BranchKind {
    /// An `if`, or a `??`.
    If,
    Match,
    For,
    /// A `<Boundary>`, whose `@catch` arm shows in its place.
    Boundary,
    /// A store.
    Store,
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
