//! The rules about failures of the platform (Language specification → Errors → The ? operator, rule 4).

use laros_hir::{BodyKind, BodyKinds};
use laros_types::Ty;

use crate::body_graph::{BodyGraph, BodyPlace, Node, NodeId, OnFailure};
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
#[must_use]
pub fn unhandled_failures(body: &BodyGraph, facts: &[Facts]) -> Vec<GraphError> {
    let nodes = (0..).zip(&body.nodes).zip(facts);
    let failing = nodes.filter(|((_, node), facts)| {
        // An `Async` or a `Stream` holds its failure, so it isn't lost.
        let is_held = node.ty.as_ref().is_some_and(Ty::is_live);
        node.on_failure.is_none() && !is_held && can_fail(facts)
    });
    let errors = failing.map(|((index, _), _)| {
        let body = body.id.clone();
        let refused_at = NodeId { body, index };
        GraphError {
            case: GraphCase::Unhandled,
            from: refused_at.clone(),
            refused_at,
        }
    });
    errors.collect()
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
