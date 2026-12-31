//! What waits for the value of an `await`: the one part that shows it, or all that stands in the arm, the branch or the
//! body with the parts that do (Compiler → 14. Keys and the route graph → Awaited regions).

use std::collections::BTreeMap;

use crate::body_graph::{
    BodyGraph, BodyPlace, ItemGraph, Link, LinkEnd, LinkKind, NodeKind, Origin, ValueNode,
};
use crate::facts::{Elem, ElemSet, Key};

use super::bodies::{Bodies, is_part, number};
use super::cut::read_by_handlers;
use super::keys::settle;
use super::stands::{Place, Stands};
use super::uses;

/// Each `derived` of `graph` with an `await` in it, by its node, in written order.
pub(super) fn awaited_in(graph: &BodyGraph) -> Vec<u32> {
    let awaited = graph.links.iter().filter(|link| link.is_awaited);
    let mut derived: Vec<u32> = awaited.filter_map(|it| made_with(it, graph)).collect();
    derived.sort_unstable();
    derived.dedup();
    derived
}

/// The `derived` that `link` leads to, also through the calls that its value is passed to.
pub(super) fn made_with<'a>(mut link: &'a Link, graph: &'a BodyGraph) -> Option<u32> {
    loop {
        let LinkEnd::Node(to) = link.to else {
            return None;
        };
        if let NodeKind::Value(value) = &graph.nodes[to as usize].kind {
            return (*value == ValueNode::Derived).then_some(to);
        }
        link = graph.links.iter().find(|next| {
            next.from == to && matches!(next.kind, LinkKind::Uses | LinkKind::Argument)
        })?;
    }
}

/// Where the values wait that `awaited_in` gives, each by its place among them. Two that wait at one place stand there in
/// written order.
pub(super) fn waiting_at<'a>(
    graph: &ItemGraph,
    bodies: &Bodies<'_>,
    stands: &Stands<'a>,
) -> BTreeMap<Place<'a>, Vec<u32>> {
    let mut waiting: BTreeMap<Place<'a>, Vec<u32>> = BTreeMap::new();
    if bodies.awaited().is_empty() {
        return waiting;
    }
    let empty = graph
        .bodies
        .iter()
        .map(|it| vec![Key::default(); it.nodes.len()]);
    let mut held: Vec<Vec<Key<u32>>> = empty.collect();
    let root = bodies.place_of(BodyPlace::Root);
    for (at, &node) in (0..).zip(bodies.awaited()) {
        held[root][node as usize].direct = ElemSet::of(at);
    }
    settle(graph, bodies, &mut held, |_, _| false);
    let graph = &graph.bodies[root];
    for at in 0..number(bodies.awaited().len()) {
        let holds = |key: &Key<u32>| key.direct.iter().any(|(it, _)| *it == Elem::Own(at));
        let shows = |&part: &u32| {
            let node = &graph.nodes[part as usize];
            let is_read = |origin| {
                let read = read_by_handlers(origin, bodies);
                read.iter()
                    .any(|it| holds(&held[bodies.place_of(it.0)][it.1 as usize]))
            };
            let call = uses::call_of(part);
            is_part(node)
                && (holds(&held[root][part as usize])
                    || uses::is_of_a_tag(call, graph) && holds(&held[root][call as usize])
                    || matches!(node.origin, Origin::Element(element) if is_read(element)))
        };
        let parts = (0..).zip(&graph.nodes).map(|(part, _)| part).filter(shows);
        let mut ways = parts.map(|part| stands.way_to(part));
        // What nothing shows is waited for by the whole body.
        let mut way = ways.next().unwrap_or_else(|| vec![Place::In(None)]);
        for other in ways {
            let shared = way.iter().zip(&other).take_while(|(a, b)| a == b).count();
            way.truncate(shared);
        }
        let place = way.pop().expect("every part stands in the body");
        waiting.entry(place).or_default().push(at);
    }
    waiting
}
