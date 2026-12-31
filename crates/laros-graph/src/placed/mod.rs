//! What stands on a route: each body in every place that shows it, from the outermost layout down
//! (Compiler → 14. Keys and the route graph → The route graph).

mod bindings;
mod print;
mod walk;

use std::iter::successors;
use std::sync::Arc;

use laros_base::ItemKey;
use laros_types::TypeDefId;

use crate::skeleton::{SkeletonShape, Step};

pub use bindings::Binding;
pub use print::print_route;
pub use walk::place;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RouteGraph {
    /// The outermost layout first. Each stands behind the one that shows it, and those that one body shows stand in
    /// written order.
    pub instances: Vec<Instance>,
    /// In the order in which they stand on the page. A part comes behind the one that it's in.
    pub parts: Vec<PlacedPart>,
}

/// A body in one of the places that show it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instance {
    pub item: ItemKey,
    /// The skeleton of `item`.
    pub shape: Arc<SkeletonShape>,
    /// The part of `shape` that the body starts with: `0` for the declaration's own, and another one for a function in it.
    pub root: u32,
    /// The placed part that shows it. Only the outermost one has none.
    pub placed_at: Option<u32>,
    /// The instance whose code names it: with the tag of a component, or with the `children` of a layout for what's
    /// around by that. For a function that's written in markup, it's the one that it's written in, wherever it's called:
    /// what the function reads from around it comes from there.
    pub written_in: Option<u32>,
    /// The page or the layout whose markup it belongs to. That's itself for those two.
    pub owner: u32,
    /// The placed parts further in that show the same body again.
    pub repeats: Vec<u32>,
}

/// A part of an instance, in its place. Its steps are in the skeleton, see [`RouteGraph::path`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedPart {
    /// The one with the code of the part. For the markup in a component's tag, that's the one with the tag.
    pub instance: u32,
    /// Its place in the skeleton of that one.
    pub part: u32,
    /// The placed part that it's in.
    pub parent: Option<u32>,
}

impl RouteGraph {
    /// The steps to the placed part `at`, from the route's outermost layout on. They're its id.
    #[must_use]
    pub fn path(&self, at: u32) -> Vec<&Step> {
        let up = successors(Some(at), |at| self.parts[*at as usize].parent);
        let mut steps: Vec<&Step> = up.flat_map(|at| self.own_steps(at).iter().rev()).collect();
        steps.reverse();
        steps
    }

    /// The steps to the placed part `at` from the one that it's in.
    #[must_use]
    pub fn own_steps(&self, at: u32) -> &[Step] {
        let part = self.parts[at as usize];
        let shape = &self.instances[part.instance as usize].shape;
        &shape.parts[part.part as usize].steps
    }

    /// What the layouts around the instance `at` and its page `require`, the outermost layout first.
    #[must_use]
    pub fn gates(&self, at: u32) -> Vec<&TypeDefId> {
        let owner = self.instances[at as usize].owner;
        let up = successors(Some(owner), |at| self.instances[*at as usize].written_in);
        let mut gates: Vec<_> = up
            .flat_map(|at| self.instances[at as usize].shape.gate.iter().rev())
            .collect();
        gates.reverse();
        gates
    }
}
