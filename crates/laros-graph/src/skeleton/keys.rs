//! What each part depends on, as far as its declaration says it (Compiler → 14. Keys and the route graph → A part's key
//! formula).

use laros_base::ItemKey;
use laros_hir::{Body, Expr};
use laros_types::{BodyTypes, DeclDb, Ty};

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, ItemGraph, Node, NodeKind, Origin, PartKind, Region, Taker,
};
use crate::contexts::Context;
use crate::facts::{Elem, ElemSet, Input, ItemFacts, Key, handed_on, is_exposed, travel};

use super::args::{UseArg, args_of, brought_by};
use super::awaits::made_with;
use super::bodies::{Bodies, is_part};
use super::cut::cut_of;
use super::model::{SkeletonKind, SkeletonShape};
use super::reasons::{self, OwnReason};
use super::stands::Stands;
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
    /// In the order of the shape's parts.
    pub parts: Vec<SkeletonPart>,
    /// In written order.
    pub reads: Vec<ReadSite>,
}

/// What a part says for itself. Whether its code goes to the browser is decided page by page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkeletonPart {
    /// What it depends on beside its `takers`.
    pub key: Key<Hole>,
    /// What each text and each attribute of an element depends on, in their order. One that depends on nothing isn't in
    /// here. The route makes a text a part of its own where an answer may leave it to the browser.
    pub takers: Vec<(Taker, Key<Hole>)>,
    /// Each once, in the order of [`OwnReason`].
    pub reasons: Vec<OwnReason>,
    /// Whether it's a `match` on an answer or on a stream of them, or waits for one. Only a server fills such a part,
    /// unless something in the browser changes what it shows.
    pub is_read: bool,
    /// What it gives the component or the function of the project whose body it shows, if that's what it does: one for each
    /// prop or parameter, in the order of the declaration.
    pub args: Vec<UseArg>,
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

/// Works out what the parts of `shape` depend on, which is that of `item`. `own` is what each node of `graph` brings by
/// itself.
#[must_use]
pub fn skeleton_of(
    db: &dyn DeclDb,
    item: &ItemKey,
    (body, types): (&Body, &BodyTypes),
    graph: &ItemGraph,
    own: &ItemFacts,
    shape: &SkeletonShape,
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
    // What a function takes itself reaches a call of it by the arguments.
    let is_taken = |hole: &Hole, root| matches!(hole, Hole::Bound(bound) if Some(bodies.bound()[*bound as usize].root) == root);
    settle(graph, &bodies, &mut all, is_taken);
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
        // The body around its parts depends on all that its own code reads. A read has parts that show it, and so has a
        // variable of the body.
        let direct = keys.iter().map(|key| &key.direct);
        let direct = all_of(
            direct,
            |hole| matches!(hole, Hole::Input(input) if !input.is_its_own()),
        );
        let via_arg = ElemSet::default();
        let reasons = if graph.id.place == BodyPlace::Root {
            reasons::of_block(body)
        } else {
            Vec::new()
        };
        parts.push(SkeletonPart {
            key: Key { direct, via_arg },
            takers: Vec::new(),
            reasons,
            is_read: false,
            args: Vec::new(),
        });
        let stands = Stands::of(graph);
        let nodes = (0..).zip(graph.nodes.iter().zip(keys));
        for (at, (node, key)) in nodes.filter(|(_, (it, _))| is_part(it)) {
            let mut part = SkeletonPart {
                key: key.clone(),
                takers: Vec::new(),
                reasons: Vec::new(),
                is_read: node.kind == NodeKind::Part(PartKind::Match)
                    && matches_an_answer(node.origin, body, types),
                args: Vec::new(),
            };
            let shown = uses::shown_by(at, stands.made_from(at), graph);
            if let Some((call, Callee::Item(_) | Callee::Inner(_) | Callee::Param(_))) = shown {
                // Its `on:sent=…` is one of its props. What it depends on reaches the parts in there that read it.
                part.args = args_of(call, stands.made_from(call), graph, &bodies, &all);
            } else {
                if let Some((call, _)) = shown {
                    // A component of the library has no parts, so what it gets counts for this one.
                    part.key.join(&keys[call as usize]);
                }
                if node.kind == NodeKind::Part(PartKind::Element) {
                    let mut brought = brought_by(stands.made_from(at), graph, keys);
                    part.key = brought.remove(&None).unwrap_or_default();
                    let takers = brought
                        .into_iter()
                        .filter(|(_, key)| *key != Key::default());
                    let takers = takers.filter_map(|(taker, key)| Some((taker?, key)));
                    part.takers = takers.collect();
                }
                if let Origin::Element(element) = node.origin {
                    part.key.join(&cut_of(element, &bodies, &all));
                    part.reasons = reasons::of_element(body, element);
                }
            }
            parts.push(part);
        }
    }
    let mut parts = parts.into_iter();
    let parts = shape.parts.iter().map(|part| {
        if let SkeletonKind::Await(at) = part.kind {
            let root = bodies.place_of(BodyPlace::Root);
            return SkeletonPart {
                key: awaited(
                    bodies.awaited()[at as usize],
                    &graph.bodies[root],
                    &all[root],
                ),
                takers: Vec::new(),
                reasons: Vec::new(),
                is_read: true,
                args: Vec::new(),
            };
        }
        parts.next().expect("a shape has the nodes of its graph")
    });
    PartSkeleton {
        parts: parts.collect(),
        reads,
    }
}

/// What the reads depend on that the `derived` at the node `value` waits for.
fn awaited(value: u32, graph: &BodyGraph, keys: &[Key<Hole>]) -> Key<Hole> {
    let mut key = Key::default();
    for link in graph.links.iter().filter(|link| link.is_awaited) {
        let from = link.from as usize;
        if made_with(link, graph) == Some(value)
            && let Some(brought) = handed_on(&keys[from], &graph.nodes[from], link)
        {
            key.join(&brought);
        }
    }
    key
}

/// Whether the `match` at `origin` has an arm for each state of an answer.
fn matches_an_answer(origin: Origin, body: &Body, types: &BodyTypes) -> bool {
    if let Origin::Expr(expr) = origin
        && let Expr::Match { value, .. } = body.exprs[expr]
    {
        types.expr_ty.get(value).is_some_and(Ty::is_live)
    } else {
        false
    }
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
/// anything. What `is_taken` by the function with that root stays there.
pub(super) fn settle<E: Ord + Clone>(
    graph: &ItemGraph,
    bodies: &Bodies<'_>,
    keys: &mut [Vec<Key<E>>],
    is_taken: impl Fn(&E, Option<u32>) -> bool,
) {
    let mut is_settled = false;
    while !is_settled {
        is_settled = !travel(graph, keys);
        for (at, body) in graph.bodies.iter().enumerate() {
            for (index, node) in body.nodes.iter().enumerate() {
                let NodeKind::Call(Callee::Inner(function)) = node.kind else {
                    continue;
                };
                let called = BodyPlace::Function(function);
                let root = bodies.root_of(called);
                let of = &keys[bodies.place_of(called)];
                let direct = all_of(of.iter().map(|it| &it.direct), |it| !is_taken(it, root));
                let via_arg = all_of(of.iter().map(|it| &it.via_arg), |it| !is_taken(it, root));
                let brought = Key { direct, via_arg };
                is_settled &= !keys[at][index].join(&brought);
            }
        }
    }
}

/// What is in one of `sets` and `counts`.
pub(super) fn all_of<'a, E: Ord + Clone + 'a>(
    sets: impl IntoIterator<Item = &'a ElemSet<E>>,
    counts: impl Fn(&E) -> bool,
) -> ElemSet<E> {
    let all = sets.into_iter().flat_map(ElemSet::iter);
    let all = all.filter(|(elem, _)| match elem {
        Elem::Own(own) => counts(own),
        Elem::Slot(_) => true,
    });
    all.map(|(elem, bit)| (elem.clone(), bit)).collect()
}
