//! A skeleton as data. It names no node of the graph, so an edit that moves the nodes and keeps the parts leaves it equal.

use laros_base::Name;
use laros_types::TypeDefId;

use crate::body_graph::PartKind;

/// The parts of a body, and what it takes from the place where it's shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkeletonShape {
    /// In written order. The first is the body's root, and all others stand in it.
    pub parts: Vec<ShapePart>,
    /// In the order of the parameters.
    pub bound: Vec<Bound>,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum StepKind {
    /// The place of a `Markup` value in a component.
    Insert,
    /// The place in a layout where the next layout or the page goes.
    Children,
    /// The body of a declaration, below the place that shows it.
    Body,
    /// A row of a loop. Each one has the key of its value.
    For,
    /// A branch of an `if`.
    If,
    /// An arm of a `match`.
    Arm,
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
