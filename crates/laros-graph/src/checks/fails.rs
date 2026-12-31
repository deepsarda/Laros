//! The rules about failures of the platform (Language specification → Errors → The ? operator, rule 4).

use std::collections::HashMap;

use laros_hir::{Body, BodyKind, BodyKinds, Expr};
use laros_types::{BodyTypes, Ty, as_result_ty};

use crate::body_graph::{BodyGraph, BodyPlace, Node, NodeId, NodeKind, OnFailure, Origin};
use crate::chain::Known;
use crate::facts::{Elem, Facts, GraphCase, GraphError};

/// Whether each call in the body `place` is waited for, so that it says what happens if it fails.
#[must_use]
pub fn waits_for_its_calls(place: BodyPlace, kinds: &BodyKinds) -> bool {
    match place {
        BodyPlace::Root => kinds.root == BodyKind::WaitedCalls,
        BodyPlace::Function(function) => kinds.inner.get(&function) == Some(&BodyKind::WaitedCalls),
        BodyPlace::AfterResponse(_) => true,
        BodyPlace::Effect(_)
        | BodyPlace::Mount(_)
        | BodyPlace::Cleanup(_)
        | BodyPlace::Timer(_)
        | BodyPlace::Event(..)
        | BodyPlace::Handed(_) => false,
    }
}

/// The calls of `body` that the platform can fail, and that have neither a `?` nor a `match`. `facts` are its nodes'.
pub(super) fn unhandled_failures(body: &BodyGraph, facts: &[Facts]) -> Vec<GraphError> {
    let nodes = (0..).zip(&body.nodes).zip(facts);
    let failing = nodes.filter(|((_, node), facts)| {
        // An `Async` or a `Stream` holds its failure, so it isn't lost.
        let is_held = node.ty.as_ref().is_some_and(Ty::is_live);
        node.on_failure.is_none() && !is_held && can_fail(facts)
    });
    let errors = failing.map(|((index, _), _)| {
        let body = body.id.clone();
        question(NodeId { body, index })
    });
    errors.collect()
}

/// Each `?` that has nothing to pass on, like that of `withTax(price)?`, by the first call in front of it. `types` are
/// those of the block: they take a `?` behind each call whose type doesn't say that it can't fail.
///
/// It's silent where anything about the calls isn't known.
#[must_use]
pub fn nothing_to_pass_on(types: &BodyTypes, body: &Body, known: &Known) -> Vec<GraphError> {
    let Known { graph, facts } = known;
    if graph.is_unfinished || types.plain_try_sites.is_empty() {
        return Vec::new();
    }
    let mut calls = HashMap::new();
    for (of, facts) in graph.bodies.iter().zip(&facts.bodies) {
        for ((index, node), facts) in (0..).zip(&of.nodes).zip(&facts.nodes) {
            if let (Origin::Expr(call), NodeKind::Call(_)) = (node.origin, &node.kind) {
                calls.insert(call, (&of.id, index, &facts.does.fails));
            }
        }
    }
    let idle = types.plain_try_sites.iter().filter_map(|site| {
        let value = types.expr_ty.get(site.operand_expr)?;
        // The error of a `Result` and that of a `Stream` are passed on too.
        if value.is_live() || as_result_ty(value).is_some() {
            return None;
        }
        let mut first = None;
        for link in body.chain_of(site.operand_expr) {
            if matches!(body.exprs[link], Expr::Call { .. }) {
                let &(body, index, fails) = calls.get(&link)?;
                if !fails.is_empty() {
                    return None;
                }
                first = Some((body.clone(), index));
            }
        }
        let (body, index) = first?;
        Some(question(NodeId { body, index }))
    });
    idle.collect()
}

fn question(refused_at: NodeId) -> GraphError {
    GraphError {
        case: GraphCase::Question,
        from: refused_at.clone(),
        refused_at,
    }
}

/// For [`way_to`](crate::chain::way_to): a failure that the body passes on to its caller.
#[must_use]
pub fn passes_a_failure_on(_: &BodyGraph, node: &Node, facts: &Facts) -> bool {
    node.on_failure == Some(OnFailure::Passed) && can_fail(facts)
}

/// Whether it's known that the platform can fail it.
fn can_fail(facts: &Facts) -> bool {
    let mut fails = facts.does.fails.iter();
    fails.any(|(elem, via_unknown)| !via_unknown && matches!(elem, Elem::Own(_)))
}
