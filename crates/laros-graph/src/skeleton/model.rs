//! A skeleton as data. It names no node of the graph, so an edit that moves the nodes and keeps the parts leaves it equal.

use laros_base::{ItemKey, Name};
use laros_types::TypeDefId;

use crate::body_graph::PartKind;

/// The parts of a declaration, and what it takes from the place where it's shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkeletonShape {
    /// Body by body, each in written order from its root on. The declaration's own block comes first. The others are the
    /// functions and lambdas in it that show something.
    pub parts: Vec<ShapePart>,
    /// Body by body, in the order of the parameters.
    pub bound: Vec<Bound>,
    /// Each part that shows another body, in written order.
    pub uses: Vec<ShapeUse>,
    /// Each part that shows a `Markup` value, in written order.
    pub inserts: Vec<Insert>,
    /// What a page or a layout `requires`.
    pub gate: Vec<TypeDefId>,
}

impl SkeletonShape {
    /// The parts in the part `at`, with those further in. They're all right behind it.
    pub fn inside(&self, at: u32) -> impl Iterator<Item = (u32, &ShapePart)> {
        let behind = (at + 1..).zip(&self.parts[at as usize + 1..]);
        behind.take_while(move |(_, it)| it.parent >= Some(at))
    }

    /// Whether the tag at the part `at` has markup of its own for `prop`.
    #[must_use]
    pub fn is_filled(&self, at: u32, prop: &Name) -> bool {
        let mut parts = self.inside(at);
        parts.any(|(_, it)| it.parent == Some(at) && it.fills.as_ref() == Some(prop))
    }

    /// What the part `at` shows, if that's another body.
    #[must_use]
    pub fn use_at(&self, at: u32) -> Option<&ShapeUse> {
        let found = self.uses.binary_search_by_key(&at, |it| it.part);
        found.ok().map(|it| &self.uses[it])
    }

    /// The value that the part `at` shows, if that's one of `Markup`.
    #[must_use]
    pub fn inserted_at(&self, at: u32) -> Option<Inserted> {
        let found = self.inserts.binary_search_by_key(&at, |it| it.part);
        found.ok().map(|it| self.inserts[it].value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapePart {
    pub kind: SkeletonKind,
    /// The part around it. Only a root has none.
    pub parent: Option<u32>,
    /// The prop of the component around it that it's a part of. Where it shows is up to that component.
    pub fills: Option<Name>,
    /// The way from the part around it to itself, outermost first. The last one is the part's own.
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkeletonKind {
    /// The body itself. The graph has no node for it, and none for an `Await`.
    Root,
    /// All that waits for an awaited value, by the value's place among those of the declaration. It's never shown without
    /// what's in it, and what stands around it doesn't wait.
    Await(u32),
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
    /// All that waits for an awaited value.
    Await,
    /// What a `<Boundary>` has between its tags.
    Boundary,
    /// The part itself.
    Part,
}

/// A value that a body takes from where it's shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    /// The root of the body.
    pub root: u32,
    pub kind: BoundKind,
    pub name: Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundKind {
    Prop,
    /// What stands between the tags, or what a layout has around it.
    Children,
    /// A parameter of a function that's written in the declaration.
    MarkupParam,
}

/// A part that shows another body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShapeUse {
    pub part: u32,
    pub callee: UseCallee,
    /// The markup that it gets as it is, and the functions that give it some. What's written between the tags or in an
    /// attribute are parts, with the prop in their [`ShapePart::fills`].
    pub passed: Vec<Passed>,
}

/// A prop of a component with what it gets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passed {
    pub prop: Name,
    pub value: Handed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Handed {
    /// `footer=@{footer}`: one of the values that the declaration's bodies take, by its place among them.
    Bound(u32),
    /// `row=@{(Person p) => <td>@{p.name}</td>}`: a function that's written in the declaration, by its root.
    Body(u32),
    /// `row=@{badge}`: a function of the app, whatever it gives.
    Item(ItemKey),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UseCallee {
    /// A component, a store or a function of the app.
    Item(ItemKey),
    /// A component of the library. It has no parts of its own.
    Library(ItemKey),
    /// A function that the declaration takes, by its place among the bound values.
    Bound(u32),
    /// A function that's written in the declaration, by its root.
    Inner(u32),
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
    /// One of the values that the declaration's bodies take, by its place among them.
    Bound(u32),
    /// Markup that only exists when the program runs, like one out of a list.
    Opaque,
}
