//! What each part depends on, as far as its declaration says it (Compiler → 14. Keys and the route graph → A part's key
//! formula).

use laros_base::ItemKey;
use laros_hir::Body;
use laros_types::DeclDb;

use crate::body_graph::{BodyPlace, Callee, ItemGraph, Node, NodeKind, Origin, Region};
use crate::contexts::Context;
use crate::facts::{Elem, ElemSet, Input, ItemFacts, Key, is_exposed, travel};

use super::bodies::{Bodies, is_part};
use super::cut::cut_of;
use super::uses;

/// One thing that a part depends on. What only the route knows is a hole, which the route fills.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Hole {
    Input(Input),
    /// What the answer of a read depends on, by its place among [`PartSkeleton::reads`]. It has another key while nobody is
    /// signed in, and a handler may change it with `.optimistic`.
    Read(u32),
    /// What a value depends on that the declaration takes, by its place among the bound ones of its shape.
    Bound(u32),
    /// The same for a value that a handler of the part reads. The browser doesn't need it from the page where the caller
    /// passes something that the browser makes.
    Cut(u32),
}

/// What's known of the parts of a declaration beside their names and places, which are its [`super::SkeletonShape`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartSkeleton {
    /// What each part depends on, in the order of the shape's parts.
    pub keys: Vec<Key<Hole>>,
    /// In written order.
    pub reads: Vec<ReadSite>,
}

/// A call that asks a server for an answer, in code that shows something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadSite {
    pub callee: ItemKey,
    /// What the function itself depends on.
    pub function: ElemSet<Input>,
    /// What its arguments were made of.
    pub argument: ElemSet<Hole>,
}

/// Works out what the parts of `item` depend on. `own` is what each node of `graph` brings by itself.
#[must_use]
pub fn skeleton_of(
    db: &dyn DeclDb,
    item: &ItemKey,
    body: &Body,
    graph: &ItemGraph,
    own: &ItemFacts,
) -> PartSkeleton {
    let bodies = Bodies::of(item, body, graph);
    let mut reads = Vec::new();
    let mut all: Vec<Vec<Key<Hole>>> = Vec::new();
    for (at, (graph, own)) in graph.bodies.iter().zip(&own.bodies).enumerate() {
        let nodes = (0..).zip(graph.nodes.iter().zip(own));
        let nodes = nodes.map(|(index, (node, own))| {
            let region = graph.regions[node.region as usize];
            let hole = if let Some(callee) = read_by(db, node, region) {
                let read = u32::try_from(reads.len()).expect("fewer than 2^32 reads");
                reads.push(((at, index as usize), callee, &own.key.direct));
                Some(Hole::Read(read))
            } else {
                bodies.bound_at((graph.id.place, index)).map(Hole::Bound)
            };
            let direct = match hole {
                Some(hole) => ElemSet::of(hole),
                // The route places a component by itself, with keys for the parts in it.
                None if uses::is_of_a_tag(index, graph) => ElemSet::default(),
                None => inputs(&own.key.direct),
            };
            let via_arg = ElemSet::default();
            Key { direct, via_arg }
        });
        all.push(nodes.collect());
    }
    settle(graph, &bodies, &mut all);
    let reads = reads
        .into_iter()
        .map(|((at, index), callee, function)| ReadSite {
            callee: callee.clone(),
            function: function.clone(),
            argument: all[at][index].via_arg.clone(),
        });
    let reads = reads.collect();
    let mut parts = Vec::new();
    for (graph, keys) in graph.bodies.iter().zip(&all) {
        if bodies.root_of(graph.id.place).is_none() {
            continue;
        }
        // The body around its parts depends on all that its own code reads. A read has parts that show it.
        let direct = all_of(keys, |hole| matches!(hole, Hole::Input(_)));
        let via_arg = ElemSet::default();
        parts.push(Key { direct, via_arg });
        for (node, key) in graph.nodes.iter().zip(keys).filter(|(it, _)| is_part(it)) {
            let mut key = key.clone();
            if let Origin::Element(element) = node.origin {
                key.join(&cut_of(element, &bodies, &all));
            }
            parts.push(key);
        }
    }
    PartSkeleton { keys: parts, reads }
}

/// `own` without a hole.
fn inputs(own: &ElemSet<Input>) -> ElemSet<Hole> {
    let elems = own.iter().map(|(elem, bit)| match elem {
        Elem::Own(input) => (Elem::Own(Hole::Input(input.clone())), bit),
        Elem::Slot(slot) => (Elem::Slot(slot.clone()), bit),
    });
    elems.collect()
}

/// The function that the call `node` in `region` asks a server for an answer of.
fn read_by<'a>(db: &dyn DeclDb, node: &'a Node, region: Region) -> Option<&'a ItemKey> {
    // A handler that calls one saves something, or loads ahead.
    let shows = matches!(region, Region::Fixed(Context::Pure | Context::Initializer));
    if let NodeKind::Call(Callee::Item(item)) = &node.kind
        && shows
        && is_exposed(db, item)
    {
        Some(item)
    } else {
        None
    }
}

/// Lets `keys` travel, and brings what a function of the declaration depends on to each call of it, until neither changes
/// anything.
fn settle(graph: &ItemGraph, bodies: &Bodies<'_>, keys: &mut [Vec<Key<Hole>>]) {
    let mut is_settled = false;
    while !is_settled {
        is_settled = !travel(graph, keys);
        for (at, body) in graph.bodies.iter().enumerate() {
            for (index, node) in body.nodes.iter().enumerate() {
                let NodeKind::Call(Callee::Inner(function)) = node.kind else {
                    continue;
                };
                let called = BodyPlace::Function(function);
                // What it takes reaches the call by the arguments.
                let root = bodies.root_of(called);
                let is_taken = |bound: u32| Some(bodies.bound()[bound as usize].root) == root;
                let direct = all_of(
                    &keys[bodies.place_of(called)],
                    |hole| !matches!(hole, Hole::Bound(bound) if is_taken(*bound)),
                );
                let via_arg = ElemSet::default();
                let brought = Key { direct, via_arg };
                is_settled &= !keys[at][index].join(&brought);
            }
        }
    }
}

/// What the nodes of one body depend on together, as far as `counts` says yes.
pub(super) fn all_of(keys: &[Key<Hole>], counts: impl Fn(&Hole) -> bool) -> ElemSet<Hole> {
    let all = keys.iter().flat_map(|key| key.direct.iter());
    let all = all.filter(|(elem, _)| match elem {
        Elem::Own(hole) => counts(hole),
        Elem::Slot(_) => true,
    });
    all.map(|(elem, bit)| (elem.clone(), bit)).collect()
}
