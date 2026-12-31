//! The graph as data. Nothing in it holds a position or a text of the code: a node and a link say by an id of the
//! body where they come from, so a comment, another number or another word in the markup leaves the graph equal.

use laros_base::{ItemKey, Name};
use laros_diagnostics::BodyNode;
use laros_hir::{ElementId, ExprId, FileBinding, LocalId, StdId, StmtId};
use laros_types::Ty;

use crate::contexts::Context;

/// The graphs of one declaration's bodies, in written order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemGraph {
    pub bodies: Vec<BodyGraph>,
}

/// Which of a declaration's bodies it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyId {
    /// The declaration's own block.
    Root,
}

/// One body's nodes, and the links between them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyGraph {
    pub id: BodyId,
    /// In written order. A node's place in here is its number.
    pub nodes: Vec<Node>,
    /// In the order in which their causes are written.
    pub links: Vec<Link>,
    /// Each one that a node of the body sits in. A node's `region` is a place in here.
    pub regions: Vec<Region>,
    /// What the body's place fixes. Without it, what the body does counts for each of its callers.
    pub own_context: Option<Context>,
    /// The node of what it gives, if it gives a value.
    pub result: Option<u32>,
}

/// The smallest piece of a program that the compiler may put somewhere, run at some moment, or share on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub kind: NodeKind,
    pub origin: Origin,
    pub region: u32,
    /// The type of its value, `Unknown` too. A part and a step have no value, and an address in quotes needs no type.
    pub ty: Option<Ty>,
}

/// The code that a node or a link comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Origin {
    Expr(ExprId),
    Stmt(StmtId),
    /// A parameter, or a value that's declared.
    Local(LocalId),
    Element(ElementId),
    /// An attribute, counted from `0`.
    Attr(ElementId, u32),
}

impl Origin {
    /// The node of the body that an error about it points at.
    #[must_use]
    pub fn anchor(self) -> BodyNode {
        match self {
            Self::Expr(id) => BodyNode::Expr(id.into_raw()),
            Self::Stmt(id) => BodyNode::Stmt(id.into_raw()),
            Self::Local(id) => BodyNode::Local(id.into_raw()),
            Self::Element(id) => BodyNode::Element(id.into_raw()),
            Self::Attr(element, attr) => BodyNode::AttrName {
                element: element.into_raw(),
                attr,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NodeKind {
    /// A name that's bound in the body.
    Value(ValueNode),
    /// A call that leaves the body.
    Call(Callee),
    /// A piece of markup that's decided about on its own.
    Part(PartKind),
    /// Something that the code does, in the order it's written.
    Step(StepKind),
    /// A place where a value ends up, and that may refuse it.
    Sink(SinkKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ValueNode {
    /// A parameter or a prop. The parameters are a body's first nodes, in their order.
    Param,
    /// It changes by itself, as an `Async` does.
    Live,
    Const,
    Mut,
    Derived,
    Source,
    UrlMut,
    LocalMut,
    /// What the body gives: each `return`, and the last line of a block that gives a value.
    Result,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Callee {
    /// A function of the project, a method of an `impl` too, or a constant of a file: what its value brings, naming it
    /// brings.
    Item(ItemKey),
    /// A function of the standard library, by its key in the library's files.
    Api(ItemKey),
    /// One that no file of the library declares.
    BuiltIn(StdId),
    /// A function that a package or a binding file shares, by its name in the import.
    Imported(FileBinding),
    /// A function on a value of a package.
    Package(ItemKey),
    /// The function that the body is given as this parameter, counted from `0`.
    Param(u32),
    /// The function `method` of an interface, which the body's `where` promises: its `constraint`, counted from `0`,
    /// with those of the functions around it first.
    Method {
        constraint: usize,
        method: ItemKey,
    },
    /// A function that a value holds, like a record's field.
    Held,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PartKind {
    /// An element with something in it that isn't fixed.
    Element,
    If,
    For,
    Match,
    /// A value that's shown where no element holds it, as in `Done(Cart c) => @{c.name}`.
    Text,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepKind {
    Raise,
    NotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SinkKind {
    /// An attribute that takes an address: `href`, `src` and the like.
    Href,
}

/// One node depending on another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub kind: LinkKind,
    pub from: u32,
    pub to: LinkEnd,
    /// Which fields a `Uses` or an `Argument` reads, outermost first: `items` for `cart.items.length`. Without one, it's all of it.
    pub fields: Box<[Name]>,
    /// Whether an `await` waits for the value.
    pub is_awaited: bool,
    pub cause: Origin,
}

/// What a link reaches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkEnd {
    /// A node of the same body.
    Node(u32),
    /// The body of another declaration.
    Item(ItemKey),
}

/// What a link means (The graph → Links → The nine kinds). Links with one cause stand in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LinkKind {
    /// The second part stands in the first.
    Inside,
    /// The first decides whether the second runs.
    Control,
    /// The second is made from the first's value.
    Uses,
    /// The first is passed to a read or a write, which the second is.
    Argument,
    /// The second is a body, and its code runs for the first.
    Calls,
    /// The first fails into the second.
    Raises,
}

/// What decides the context of a piece of the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    Fixed(Context),
    /// That of whoever calls the body.
    Callers,
}
