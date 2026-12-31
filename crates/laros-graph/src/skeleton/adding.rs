//! Adds the parts of one body to a skeleton, each with its steps.

use std::collections::BTreeMap;

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_hir::BodyResolution;

use crate::body_graph::{BodyGraph, BodyPlace, ItemGraph, Link, NodeKind, Origin, PartKind};

use super::awaits::waiting_at;
use super::bodies::{Bodies, number};
use super::model::{
    Bound, BoundKind, Handed, Insert, Inserted, ShapePart, ShapeUse, SkeletonKind, SkeletonShape,
    Step, StepKind,
};
use super::stands::{Around, Place, Stands};
use super::{names, uses};

struct Adding<'a> {
    shape: &'a mut SkeletonShape,
    graph: &'a BodyGraph,
    bodies: &'a Bodies<'a>,
    names: &'a BodyResolution,
    stands: Stands<'a>,
    /// The awaited values that each place waits for.
    waiting: BTreeMap<Place<'a>, Vec<u32>>,
    /// The place among the parts of each node that is one.
    placed: BTreeMap<u32, u32>,
    /// Where the parts go that stand together.
    spots: BTreeMap<Around<'a>, Spot>,
    numbers: BTreeMap<(Spot, Step), u32>,
}

/// Where a part goes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Spot {
    parent: u32,
    fills: Option<Name>,
    /// The step from the parent into a branch of it.
    branch: Option<Step>,
}

impl Spot {
    const fn straight_in(parent: u32) -> Self {
        Self {
            parent,
            fills: None,
            branch: None,
        }
    }
}

pub(super) fn add_parts(
    shape: &mut SkeletonShape,
    item: &ItemKey,
    (all, graph): (&ItemGraph, &BodyGraph),
    bodies: &Bodies<'_>,
    names: &BodyResolution,
) {
    let place = graph.id.place;
    let name = if let ItemName::Ident(name) = &item.name
        && place == BodyPlace::Root
    {
        Some(name.clone())
    } else {
        bodies.name_of(place)
    };
    let root = number(shape.parts.len());
    shape.parts.push(ShapePart {
        kind: SkeletonKind::Root,
        parent: None,
        fills: None,
        steps: vec![Step::new(StepKind::Body, name)],
    });
    let stands = Stands::of(graph);
    let waiting = if place == BodyPlace::Root {
        waiting_at(all, bodies, &stands)
    } else {
        BTreeMap::new()
    };
    let mut adding = Adding {
        shape,
        graph,
        bodies,
        names,
        stands,
        waiting,
        placed: BTreeMap::new(),
        spots: BTreeMap::new(),
        numbers: BTreeMap::new(),
    };
    // What nothing shows is waited for in a body without a part too.
    let spot = adding.waits(Place::In(None), Spot::straight_in(root));
    adding.spots.insert(None, spot);
    for (index, node) in (0..).zip(&graph.nodes) {
        if let NodeKind::Part(kind) = node.kind {
            adding.part(item, index, kind, node.origin);
        }
    }
}

impl<'a> Adding<'a> {
    fn part(&mut self, item: &ItemKey, index: u32, mut kind: PartKind, origin: Origin) {
        let around = self.stands.around(index);
        let spot = self.spot_in(around);
        let spot = self.waits(Place::Part(index), spot);
        let part = number(self.shape.parts.len());
        let mut own = names::of_part(self.bodies.body, kind, origin);
        let place = self.graph.id.place;
        let made_from = self.stands.made_from(index);
        if let Some((callee, name)) = uses::shown_at(index, made_from, self.graph, self.bodies) {
            let mut passed = Vec::new();
            if kind == PartKind::Use {
                let props = self.stands.made_from(uses::call_of(index));
                passed = uses::passed_on(origin, props, place, self.bodies, self.names);
                own.is_keyed = names::is_keyed(self.bodies.body, origin);
            } else {
                // `@{card("Disk", used)}`: a function shows its body as a component does.
                kind = PartKind::Use;
                own = Step::new(StepKind::Use, name);
            }
            self.shape.uses.push(ShapeUse {
                part,
                callee,
                passed,
            });
        } else if kind == PartKind::Insertion {
            let value = inserted(made_from, place, self.bodies);
            self.shape.inserts.push(Insert { part, value });
            if item.kind == ItemKind::Layout && is_children(value, &self.shape.bound) {
                own = Step::new(StepKind::Children, None);
            }
        }
        self.push(SkeletonKind::Part(kind), spot, own);
        self.placed.insert(index, part);
    }

    /// Where the parts go that stand in `around`. What stands around a part comes in front of it.
    fn spot_in(&mut self, around: Around<'a>) -> Spot {
        if let Some(spot) = self.spots.get(&around) {
            return spot.clone();
        }
        let (outer, prop, branch) = around.expect("the body has a spot from the start");
        let node = &self.graph.nodes[outer as usize];
        let branch = branch.map(|branch| names::of_branch(self.bodies.body, node.origin, branch));
        let is_boundary = node.kind == NodeKind::Part(PartKind::Boundary);
        let branch = branch.or_else(|| is_boundary.then(names::of_content));
        let spot = Spot {
            parent: self.placed[&outer],
            fills: prop.cloned(),
            branch,
        };
        let spot = self.waits(Place::In(around), spot);
        self.spots.insert(around, spot.clone());
        spot
    }

    /// Adds a part for each value that `place` waits for, the first one outside, and says where goes what waits.
    fn waits(&mut self, place: Place<'a>, mut spot: Spot) -> Spot {
        for at in self.waiting.remove(&place).unwrap_or_default() {
            let node = &self.graph.nodes[self.bodies.awaited()[at as usize] as usize];
            let own = Step::new(
                StepKind::Await,
                names::declared(self.bodies.body, node.origin),
            );
            spot = Spot::straight_in(self.push(SkeletonKind::Await(at), spot, own));
        }
        spot
    }

    fn push(&mut self, kind: SkeletonKind, spot: Spot, mut own: Step) -> u32 {
        // Two of one name are counted together, whether they have a key or not.
        let counted = Step {
            is_keyed: false,
            ..own.clone()
        };
        let nth = self.numbers.entry((spot.clone(), counted)).or_default();
        own.nth = *nth;
        *nth += 1;
        self.shape.parts.push(ShapePart {
            kind,
            parent: Some(spot.parent),
            fills: spot.fills,
            steps: spot.branch.into_iter().chain([own]).collect(),
        });
        number(self.shape.parts.len() - 1)
    }
}

/// The value that an insertion shows, which is made from `reads`.
fn inserted(reads: &[&Link], place: BodyPlace, bodies: &Bodies<'_>) -> Inserted {
    if let [link] = reads
        && let Some(Handed::Bound(value)) = bodies.held_at((place, link.from))
    {
        Inserted::Bound(value)
    } else {
        Inserted::Opaque
    }
}

fn is_children(value: Inserted, bound: &[Bound]) -> bool {
    matches!(value, Inserted::Bound(at) if bound[at as usize].kind == BoundKind::Children)
}
