//! Whether each thing that a body does is allowed where it stands (Compiler → 13. The fact engine → The contexts table,
//! and the context check).

use laros_hir::ContextOp;

use crate::body_graph::{BodyGraph, NodeId, Region};
use crate::contexts::Context;

use super::{Elem, Exclusion, Facts, Op};

/// Something that a rule of the graph refuses.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GraphError {
    pub case: GraphCase,
    /// The node that the rule was held against.
    pub refused_at: NodeId,
    /// The node that does it.
    pub from: NodeId,
}

/// Which rule refuses it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GraphCase {
    /// Its context doesn't allow what it does.
    Context { context: Context, op: ContextOp },
    /// It can't run in one of the places that its code runs in.
    WrongPlace(Exclusion),
    /// The call can fail and has no `?`, or it can't and has one.
    Question,
}

/// What the nodes of `body`, whose facts are `facts`, do that their contexts don't allow. In a region that takes the
/// context of the caller nothing is wrong yet. A node has one error at most.
#[must_use]
pub fn context_errors(body: &BodyGraph, facts: &[Facts]) -> Vec<GraphError> {
    let mut errors = Vec::new();
    for ((index, node), facts) in (0..).zip(&body.nodes).zip(facts) {
        let Region::Fixed(context) = body.regions[node.region as usize] else {
            continue;
        };
        let refused = facts.does.ctx_ops.iter().filter_map(|(elem, via_unknown)| {
            let Elem::Own(Op::InContext(op)) = *elem else {
                return None;
            };
            let is_refused =
                !via_unknown && !context.rule().allows(op) && !is_about_the_place(context, op);
            is_refused.then_some(op)
        });
        // A call that changes data starts too, or is waited for. What to do about it goes by the change. Code that may
        // not wait has to go elsewhere first, whatever it asks.
        let order = |op: &ContextOp| match op {
            ContextOp::CallWrite => 0,
            ContextOp::Asks | ContextOp::ShowPrompt => 2,
            ContextOp::State
            | ContextOp::StartRead
            | ContextOp::StartRun
            | ContextOp::Waits
            | ContextOp::Dom => 1,
        };
        if let Some(op) = refused.min_by_key(order) {
            let refused_at = NodeId {
                body: body.id.clone(),
                index,
            };
            errors.push(GraphError {
                case: GraphCase::Context { context, op },
                from: refused_at.clone(),
                refused_at,
            });
        }
    }
    errors
}

/// Whether `op` is nothing that code in `context` could do at all, since there's no page with state or a button.
/// Then the error is that the function runs somewhere else, and not that this code may not.
const fn is_about_the_place(context: Context, op: ContextOp) -> bool {
    match op {
        ContextOp::State | ContextOp::StartRun | ContextOp::Asks | ContextOp::ShowPrompt => {
            matches!(context, Context::Server | Context::Test | Context::Worker)
        }
        // `E004` is about a page that a server or a worker doesn't have.
        ContextOp::Dom => matches!(context, Context::Test),
        ContextOp::StartRead | ContextOp::CallWrite | ContextOp::Waits => false,
    }
}
