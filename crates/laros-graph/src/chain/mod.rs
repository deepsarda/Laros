//! The way from a call that's refused to the code that does what's refused (Compiler → 13. The fact engine → What the
//! engine hands the error step).

use std::collections::HashSet;
use std::sync::Arc;
use std::vec::IntoIter;

use laros_base::ItemKey;
use laros_types::DeclDb;

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, ItemGraph, Link, LinkEnd, LinkKind, Node, NodeId, NodeKind,
    Region,
};
use crate::facts::{Elem, Exclusion, Facts, Op, is_of_db, runs_elsewhere, tied_to};
use crate::summary::Solved;

/// What the search reads of a declaration.
#[derive(Debug, Clone)]
pub struct Known {
    pub graph: Arc<ItemGraph>,
    pub facts: Arc<Solved>,
}

/// Whether a node of a body, whose facts these are, hands on to the caller what an error is about.
pub type HandsOn<'a> = &'a dyn Fn(&BodyGraph, &Node, &Facts) -> bool;

/// The nodes from `refused` to the first one in written order that does it by itself. Each but the last is a call of the
/// function that the next one stands in, and each behind `refused` `hands_on` what the error is about.
///
/// Where a function of the library runs a lambda right away, its call is left out, so the way may begin in the lambda:
/// with `save(r)` for `rows.map((Row r) => save(r)?)?`.
#[must_use]
pub fn way_to(
    db: &dyn DeclDb,
    known: &dyn Fn(&ItemKey) -> Known,
    refused: &NodeId,
    hands_on: HandsOn<'_>,
) -> Vec<NodeId> {
    let way = first_way(refused, |node| inside(db, known, node, hands_on));
    let mut way = way.unwrap_or_else(|| vec![refused.clone()]);
    let last = way.pop();
    way.retain(|node| {
        let graph = known(&node.body.item).graph;
        let mut bodies = graph.bodies.iter();
        let body = bodies.find(|body| body.id == node.body);
        let node = body.map(|body| &body.nodes[node.index as usize].kind);
        !matches!(node, Some(NodeKind::Call(Callee::Api(_))))
    });
    way.extend(last);
    way
}

/// For [`way_to`]: an op that `is_it` says yes to, from code whose type is known.
pub fn an_op(is_it: impl Fn(&Op) -> bool) -> impl Fn(&BodyGraph, &Node, &Facts) -> bool {
    move |body, node, facts| {
        // What a context has to allow has been allowed in a region of its own, and the caller only waits for it.
        let is_asked = body.regions[node.region as usize] == Region::Callers;
        let counts = is_asked || body.own_context.is_some();
        let does = &facts.does;
        let others = does.ops.iter();
        let others = others.filter(|(op, _)| !matches!(op, Elem::Own(Op::InContext(_))));
        let mut all = others.chain(does.ctx_ops.iter().filter(|_| counts));
        all.any(|(op, via_unknown)| matches!(op, Elem::Own(op) if !via_unknown && is_it(op)))
    }
}

/// The same as [`way_to`] for what can't run where `why` says. It ends at the first call whose function is tied to
/// another place itself: what that one calls in turn doesn't matter any more.
#[must_use]
pub fn way_to_need(
    db: &dyn DeclDb,
    known: &dyn Fn(&ItemKey) -> Known,
    refused: &NodeId,
    why: &Exclusion,
) -> Vec<NodeId> {
    let excluded = Elem::Own(why.clone());
    let hands_on = |_: &BodyGraph, _: &Node, facts: &Facts| {
        facts.runs_on.via_unknown(&excluded) == Some(false)
    };
    let way = first_way(refused, |node| {
        let of = known(&node.body.item);
        let body = of.graph.bodies.iter().find(|body| body.id == node.body)?;
        let kind = &body.nodes[node.index as usize].kind;
        if tied_to(db, kind).is_some_and(|(_, because)| because == why.because) {
            return None;
        }
        inside(db, known, node, &hands_on)
    });
    way.unwrap_or_else(|| vec![refused.clone()])
}

/// The first way in written order from `start` to a node where the search ends. `next` gives the nodes that a node leads
/// to, and `None` where it ends.
pub(crate) fn first_way(
    start: &NodeId,
    mut next: impl FnMut(&NodeId) -> Option<IntoIter<NodeId>>,
) -> Option<Vec<NodeId>> {
    let mut seen = HashSet::from([start.clone()]);
    let mut way = vec![(start.clone(), next(start))];
    // It keeps its own stack, since a chain of calls may be as long as the app has functions.
    while let Some((_, left)) = way.last_mut() {
        let Some(left) = left else {
            return Some(way.into_iter().map(|(node, _)| node).collect());
        };
        match left.next() {
            Some(node) if seen.insert(node.clone()) => {
                let left = next(&node);
                way.push((node, left));
            }
            Some(_) => {}
            // Nothing behind this one, or only calls in a ring. Another call goes on from them.
            None => {
                way.pop();
            }
        }
    }
    None
}

/// The nodes that hand it on in the function that `node` calls. `None` if `node` does it by itself.
fn inside(
    db: &dyn DeclDb,
    known: &dyn Fn(&ItemKey) -> Known,
    node: &NodeId,
    hands_on: HandsOn<'_>,
) -> Option<IntoIter<NodeId>> {
    let of = known(&node.body.item);
    let body = of.graph.bodies.iter().find(|body| body.id == node.body)?;
    let call = &body.nodes[node.index as usize];
    let called = match &call.kind {
        // What a function in `db/` does stands in front of it, and nothing in its block counts for a caller.
        NodeKind::Call(Callee::Item(item))
            if !runs_elsewhere(db, item, of.graph.context_of(body, call)) && !is_of_db(item) =>
        {
            let graph = known(item).graph;
            let ids = graph.bodies.iter().map(|body| &body.id);
            // Its own block comes first, also in a way to what an `after response` in there does too.
            let run =
                ids.filter(|id| matches!(id.place, BodyPlace::Root | BodyPlace::AfterResponse(_)));
            run.cloned().collect()
        }
        NodeKind::Call(Callee::OfStore(store, name)) => {
            let graph = known(store).graph;
            vec![graph.bodies[graph.function(name)?].id.clone()]
        }
        // A function of the block, or those that a function of the library gets and runs right away.
        NodeKind::Call(_)
        | NodeKind::Value(_)
        | NodeKind::Part(_)
        | NodeKind::Step(_)
        | NodeKind::Sink(_) => {
            let runs = |link: &&Link| link.kind == LinkKind::Calls && link.from == node.index;
            let bodies = body.links.iter().filter(runs).filter_map(|link| {
                let LinkEnd::Body(called) = &link.to else {
                    return None;
                };
                (called.place != BodyPlace::Root).then(|| called.clone())
            });
            bodies.collect()
        }
    };
    let mut does = Vec::new();
    for called in called {
        let of = known(&called.item);
        let mut bodies = of.graph.bodies.iter().zip(&of.facts.bodies);
        let (body, facts) = bodies.find(|(body, _)| body.id == called)?;
        let nodes = (0..).zip(&body.nodes).zip(&facts.nodes);
        let nodes = nodes.filter(|((_, node), facts)| hands_on(body, node, facts));
        does.extend(nodes.map(|((index, _), _)| NodeId {
            body: called.clone(),
            index,
        }));
    }
    (!does.is_empty()).then(|| does.into_iter())
}
