//! A skeleton as data. It names no node of the graph, so an edit that moves the nodes and keeps the parts leaves it equal.

use laros_base::{ItemKey, Name};
use laros_types::TypeDefId;

use crate::body_graph::PartKind;

/// The parts of a body, and what it takes from the place where it's shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkeletonShape {
    /// In written order. The first is the body's root, and all others stand in it.
    pub parts: Vec<ShapePart>,
    /// In the order of the parameters.
    pub bound: Vec<Bound>,
    /// Each part that shows another body, in written order.
    pub uses: Vec<ShapeUse>,
    /// Each part that shows a `Markup` value, in written order.
    pub inserts: Vec<Insert>,
    /// What a page or a layout `requires`.
    pub gate: Vec<TypeDefId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapePart {
    pub kind: SkeletonKind,
    /// The part around it. Only the root has none.
    pub parent: Option<u32>,
    /// The prop of the component around it that it's a part of. Where it shows is up to that component.
    pub fills: Option<Name>,
    /// The way from the part around it to itself, outermost first. The last one is the part's own.
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkeletonKind {
    /// The body itself. The graph has no node for it.
    Root,
    Part(PartKind),
}

/// A position in the markup. The ids of a page are made of these, so none holds a line or the number of a node.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Step {
    pub kind: StepKind,
    /// Its words: `match`, `add` and `status` for a `match (add.status)`. Empty where the code has no name for it.
    pub name: Box<[Name]>,
    /// How many of the same kind and name stand in front of it, right below the same step.
    pub nth: u32,
    /// Whether an id has a value here that tells it from others of the same step, as each row of a loop does.
    pub is_keyed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StepKind {
    /// The tag of a component, or the call of a function that gives markup.
    Use,
    /// The place of a `Markup` value in a component.
    Insert,
    /// The place in a layout where the next layout or the page goes.
    Children,
    /// The body of a declaration, below the place that shows it.
    Body,
    /// A row of a loop.
    For,
    /// A branch of an `if`.
    If,
    /// An arm of a `match`.
    Arm,
    /// What a `<Boundary>` has between its tags.
    Boundary,
    /// The part itself.
    Part,
}

/// A value that a body takes from where it's shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    pub kind: BoundKind,
    pub name: Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundKind {
    Prop,
    /// What stands between the tags, or what a layout has around it.
    Children,
}

/// A part that shows another body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapeUse {
    pub part: u32,
    pub callee: UseCallee,
    /// The markup that the body itself takes and hands on to it. What's written between the tags or in an attribute are
    /// parts, with the prop in their [`ShapePart::fills`].
    pub passed: Vec<Passed>,
}

/// `footer=@{footer}`: a prop of the component gets a value that the body takes, as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passed {
    pub prop: Name,
    /// Its place among the values that the body takes.
    pub value: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UseCallee {
    /// A component, a store or a function of the app.
    Item(ItemKey),
    /// A component of the library. It has no parts of its own.
    Library(ItemKey),
    /// The function that the body takes as this value, by its place among them.
    Bound(u32),
    Unknown,
}

/// A part that has the parts of another markup inside, wherever that's written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Insert {
    pub part: u32,
    pub value: Inserted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inserted {
    /// One of the values that the body takes, by its place among them.
    Bound(u32),
    /// Markup that only exists when the program runs, like one out of a list.
    Opaque,
}
