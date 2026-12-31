//! The way from a call that's refused to the code that does what's refused (Compiler → 13. The fact engine → What the
//! engine hands the error step).

use std::collections::HashSet;
use std::sync::Arc;

use laros_base::ItemKey;
use laros_hir::ContextOp;
use laros_types::DeclDb;

use crate::body_graph::{BodyId, BodyPlace, Callee, ItemGraph, NodeId, NodeKind, Region};
use crate::facts::{Elem, Op, runs_elsewhere};
use crate::summary::Solved;

/// What the search reads of a declaration.
#[derive(Debug, Clone)]
pub struct Known {
    pub graph: Arc<ItemGraph>,
    pub facts: Arc<Solved>,
}

/// The nodes from `refused` to the first one in written order that does `op` by itself. Each but the last is a call of
/// the function that the next one stands in.
#[must_use]
pub fn way_to(
    db: &dyn DeclDb,
    known: &dyn Fn(&ItemKey) -> Known,
    refused: &NodeId,
    op: ContextOp,
) -> Vec<NodeId> {
    let mut seen = HashSet::from([refused.clone()]);
    let mut way = vec![(refused.clone(), inside(db, known, refused, op))];
    // It keeps its own stack, since a chain of calls may be as long as the app has functions.
    while let Some((_, left)) = way.last_mut() {
        let Some(left) = left else {
            return way.into_iter().map(|(node, _)| node).collect();
        };
        match left.next() {
            Some(node) if seen.insert(node.clone()) => {
                let left = inside(db, known, &node, op);
                way.push((node, left));
            }
            Some(_) => {}
            // Only calls in a ring lead here. Another call goes on from them.
            None => {
                way.pop();
            }
        }
    }
    vec![refused.clone()]
}

/// The nodes that do `op` in the function that `node` calls. `None` if `node` does it by itself.
fn inside(
    db: &dyn DeclDb,
    known: &dyn Fn(&ItemKey) -> Known,
    node: &NodeId,
    op: ContextOp,
) -> Option<std::vec::IntoIter<NodeId>> {
    let of = known(&node.body.item);
    let body = of.graph.bodies.iter().find(|body| body.id == node.body)?;
    let call = &body.nodes[node.index as usize];
    let called = match &call.kind {
        NodeKind::Call(Callee::Item(item))
            if !runs_elsewhere(db, item, body.regions[call.region as usize]) =>
        {
            BodyId {
                item: item.clone(),
                place: BodyPlace::Root,
            }
        }
        &NodeKind::Call(Callee::Inner(function)) => BodyId {
            item: node.body.item.clone(),
            place: BodyPlace::Function(function),
        },
        NodeKind::Call(_)
        | NodeKind::Value(_)
        | NodeKind::Part(_)
        | NodeKind::Step(_)
        | NodeKind::Sink(_) => return None,
    };
    let of = known(&called.item);
    let mut bodies = of.graph.bodies.iter().zip(&of.facts.bodies);
    let (body, facts) = bodies.find(|(body, _)| body.id == called)?;
    let wanted = Elem::Own(Op::InContext(op));
    let does = (0..).zip(&body.nodes).zip(&facts.nodes);
    let does = does.filter(|((_, node), facts)| {
        // What stands in a region of its own has been allowed there, and the caller only waits for it.
        let is_asked = body.regions[node.region as usize] == Region::Callers;
        let counts = is_asked || body.own_context.is_some();
        counts && facts.does.ops.via_unknown(&wanted) == Some(false)
    });
    let does = does.map(|((index, _), _)| NodeId {
        body: called.clone(),
        index,
    });
    let does: Vec<NodeId> = does.collect();
    (!does.is_empty()).then(|| does.into_iter())
}
