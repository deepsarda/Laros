//! The graph as data. Nothing in it holds a position, and of the code's texts and numbers only those that a call gives,
//! which may say what it reads. A node and a link say by an id of the body where they come from. So a comment, another
//! word in the markup or another number in a sum leaves the graph equal.

use laros_base::{ItemKey, Name};
use laros_diagnostics::BodyNode;
use laros_hir::{ElementId, ExprId, FileBinding, InnerBodyId, LocalId, StatusPart, StdId, StmtId};
use laros_types::Ty;

use crate::contexts::Context;
use crate::facts::Term;

/// The graphs of one declaration's bodies, in written order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemGraph {
    pub bodies: Vec<BodyGraph>,
    /// The functions that other declarations call by their name, in written order: those of a store.
    pub functions: Vec<(Name, InnerBodyId)>,
    /// Whether a value in there has an unknown type, as in code that's half written. Then the graph may lack something.
    pub is_unfinished: bool,
}

impl ItemGraph {
    /// Where the function `name` of a store stands among [`Self::bodies`].
    #[must_use]
    pub fn function(&self, name: &Name) -> Option<usize> {
        let mut functions = self.functions.iter();
        let &(_, function) = functions.find(|(it, _)| it == name)?;
        let mut bodies = self.bodies.iter();
        bodies.position(|body| body.id.place == BodyPlace::Function(function))
    }

    /// The context that `node` of `body` runs in, as far as this declaration says it. A lambda runs where it's called,
    /// but one in a server's file does that on the server.
    #[must_use]
    pub fn context_of(&self, body: &BodyGraph, node: &Node) -> Option<Context> {
        match body.regions[node.region as usize] {
            Region::Fixed(context) => Some(context),
            Region::Callers => self.bodies.first()?.own_context,
        }
    }
}

/// A body of the project.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BodyId {
    pub item: ItemKey,
    pub place: BodyPlace,
}

/// Which of a declaration's bodies it is. Code that runs at a time of its own has a body of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BodyPlace {
    /// The declaration's own block.
    Root,
    /// A lambda, or a function that's declared in the block.
    Function(InnerBodyId),
    Effect(StmtId),
    /// What makes the value of a `mount`.
    Mount(StmtId),
    /// The `cleanup` of an `effect` or a `mount`.
    Cleanup(StmtId),
    /// The block of a timer.
    Timer(ExprId),
    /// What an event calls that's named in its attribute, like the `clear` of `on:click=@{clear}`. A lambda that's
    /// written there has its own.
    Event(ElementId, u32),
    /// The same for the argument of a call, like the `addTodo` of `action(addTodo)`.
    Handed(ExprId),
    /// The block of an `after response`.
    AfterResponse(StmtId),
}

/// A node of the project.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NodeId {
    pub body: BodyId,
    /// Its place among the nodes of the body.
    pub index: u32,
}

/// One body's nodes, and the links between them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BodyGraph {
    pub id: BodyId,
    /// The body of the same declaration that its code stands in. The block of the declaration has none.
    pub around: Option<BodyPlace>,
    /// In written order, but a `head` counts as the last line of its block, since it may name what's declared below it. A
    /// node's place in here is its number.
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
    /// What the code around a call does if the platform fails it, like a database that's down. `None` where nothing says
    /// it.
    pub on_failure: Option<OnFailure>,
    /// What a call gives each parameter, in the order of the declaration, and then the `self` of a method.
    pub given: Box<[Given]>,
    /// Whether the platform may fail a call, as far as the type of what it calls says.
    pub may_fail: bool,
}

/// What becomes of a failure of the platform behind the call that has it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OnFailure {
    /// The body fails with it too: a `?` stands behind the call's chain, or a `match` on it raises.
    Passed,
    /// It ends here: in a `match` on the call, or in the list of an `Async.settled`.
    Handled,
}

/// What a call gives one parameter. The default is one that's left out, or that nothing is known of.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Given {
    /// Which value it is, like `Viewer.userId`.
    pub term: Term,
    /// If it's a function, what a call of it calls. A choice like `isOpen ? hide : show` has several.
    pub functions: Box<[Callee]>,
    /// The context that these run in, if a function of the library fixes it. In a `Task` or a `Handler` they run later, so
    /// the call itself does nothing of what they do.
    pub context: Option<Context>,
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

impl NodeKind {
    /// The function that the code calls, if it's written as a call.
    #[must_use]
    pub const fn callee(&self) -> Option<&Callee> {
        match self {
            Self::Call(callee) | Self::Step(StepKind::Steer(callee)) => Some(callee),
            Self::Value(_) | Self::Part(_) | Self::Step(_) | Self::Sink(_) => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ValueNode {
    /// A parameter or a prop. The parameters are a body's first nodes, in their order, and behind them the `self` of a
    /// method, if the method reads it.
    Param,
    /// It changes by itself, as an `Async` does.
    Live,
    Const,
    Mut,
    Derived,
    Source,
    UrlMut,
    LocalMut,
    /// An element of the page, by the name that `ref` gives it.
    Ref,
    Mount,
    /// What a `@catch` names: the failure, and the `ctx` that can try again.
    Caught,
    /// A value of the body around this one that the code in here reads. It has one node, made where it's first read.
    Captured,
    /// A value that isn't the declaration's own, like `Viewer`. Each place that reads it has a node.
    Named(Named),
    /// A use of `dom` or of a `ref`'s name, but not the `ref=` that names the element.
    Dom,
    /// A lambda or a function that's declared in the block, as a value: the body is what runs when it's called.
    Function(InnerBodyId),
    /// What the body gives: each `return`, and the last line of a block that gives a value.
    Result,
}

/// What a name from outside of the declaration stands for. A constant is a [`Callee`] instead, and a function has no value
/// that says more than its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Named {
    /// A provided value, a cookie, a collection and the like, by its declaration.
    Item(ItemKey),
    /// A value in a store, like `Theme.mode`.
    StoreField(ItemKey, Name),
    /// The variable `name` in the `env` of the app's `config`, like `env.apiKey`.
    Env { config: ItemKey, name: Name },
    /// A value that the library provides, like `Location`, and the `session`.
    Std(StdId),
    /// What a package or a binding file shares, or a file like `logo.png`.
    Imported(FileBinding),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Callee {
    /// A function of the project, a method of an `impl` too, or a constant of a file: what its value brings, naming it
    /// brings.
    Item(ItemKey),
    /// A function or a constant of the standard library, by its key in the library's files.
    Api(ItemKey),
    /// One that no file of the library declares.
    BuiltIn(StdId),
    /// A function that a package or a binding file shares, by its name in the import.
    Imported(FileBinding),
    /// A function on a value of a package.
    Package(ItemKey),
    /// A lambda or a function that's declared in the same body, or in one around it.
    Inner(InnerBodyId),
    /// The function of a store, by its name. Its body is one of those in the store's graph.
    OfStore(ItemKey, Name),
    /// The function that a body is given as a parameter, by the parameter's node: that of this body or of one around it.
    Param(NodeId),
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
    /// A `Markup` value that's shown, like `@{children}`. What stands behind a `??` after it, or after a text, is in the
    /// part's [`Branch::Else`].
    Insertion,
    /// The tag of a component. The node after it is the call of that component, which gets the props.
    Use,
    /// A `<Boundary>`. It has no call.
    Boundary,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepKind {
    Assign,
    /// A call of this function of the library that only changes live values, like `add.run(id)` and `cart.refresh()`. It
    /// has a `Writes` link to each of them, and doesn't read them.
    Steer(Callee),
    Raise,
    NotFound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SinkKind {
    /// An attribute that takes an address: `href`, `src` and the like.
    Href,
    /// A line of a `head`, like `title: post.title`.
    Head,
}

/// One node depending on another.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    pub kind: LinkKind,
    pub from: u32,
    pub to: LinkEnd,
    /// Which fields a `Uses` or an `Argument` reads, outermost first: `items` for `cart.items.length`. Without one,
    /// it's all of it. For an `Inside` that comes from a [`PartKind::Use`], the prop that the second part belongs to,
    /// like `children`.
    pub fields: Box<[Name]>,
    /// Whether an `await` waits for the value.
    pub is_awaited: bool,
    /// Whether the value only picks which one is used, like the `open` of `if (open) "a" else "b"`.
    pub is_condition: bool,
    /// What in the node gets the value, for a call and for an element.
    pub taker: Option<Taker>,
    /// What's read of a live value beside its data, like the `status` of an action.
    pub status: Option<StatusPart>,
    pub cause: Origin,
}

impl Link {
    /// One that says nothing more than what depends on what.
    pub(super) fn plain(kind: LinkKind, to: LinkEnd, cause: Origin) -> Self {
        Self {
            kind,
            from: 0,
            to,
            fields: Box::default(),
            is_awaited: false,
            is_condition: false,
            taker: None,
            status: None,
            cause,
        }
    }
}

/// One of the things in a node that get a value of their own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Taker {
    /// A parameter of a call, by its place in [`Node::given`].
    Param(u32),
    /// An attribute of an element that isn't an `on:`, by its place in the tag.
    Attr(u32),
    /// A text of an element that shows a value, by its place among those.
    Text(u32),
}

/// What a link reaches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkEnd {
    /// A node of the same body.
    Node(u32),
    /// A node of a body around this one: what the code in here writes.
    Outer(NodeId),
    /// A node of a body straight inside this one: the [`ValueNode::Captured`] that stands for the value in there.
    Inner(NodeId),
    /// The body that a call runs.
    Body(BodyId),
}

/// What a link means (The graph → Links → The eight kinds). Links with one cause stand in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LinkKind {
    /// The second part stands in the first.
    Inside,
    /// The first decides whether the second runs, which stands in this branch of it.
    Control(Branch),
    /// The second is made from the first's value.
    Uses,
    /// The first is passed to a read or a write, which the second is.
    Argument,
    /// The second is a body, and its code runs for the first.
    Calls,
    /// The first fails into the second.
    Raises,
    /// The first changes the second.
    Writes,
}

/// Which code a condition, a list or the value of a `match` decides about. An `else if` is another `if` in the `else`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Branch {
    Then,
    Else,
    /// What a loop repeats.
    Row,
    /// An arm of a `match`, by its place among those that are written.
    Arm(u32),
    /// The `@catch` of a `<Boundary>`. What's between the tags beside it is in no branch.
    Catch,
}

/// What decides the context of a piece of the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Region {
    Fixed(Context),
    /// That of whoever calls the body.
    Callers,
}
