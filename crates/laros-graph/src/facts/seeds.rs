//! What each node of a body adds to the facts by itself (Compiler → 13. The fact engine → Seeds, op by op). Nothing
//! travels along the links yet.

use laros_base::ItemKey;
use laros_hir::{ContextOp, Runs};
use laros_types::{DeclDb, ItemSignatureKind, Ty, decl};

use crate::body_graph::{BodyGraph, Callee, ItemGraph, Node, NodeKind, Region, StepKind};
use crate::contexts::Context;

use super::{Elem, ElemSet, Facts, Op};

/// The facts of each node, in the order of the bodies and the nodes of its [`ItemGraph`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemFacts {
    pub bodies: Vec<Vec<Facts>>,
}

/// Works out the facts of every node of `graph`.
#[must_use]
pub fn facts_of(db: &dyn DeclDb, graph: &ItemGraph) -> ItemFacts {
    let bodies = graph.bodies.iter().map(|body| {
        let nodes = body.nodes.iter();
        nodes.map(|node| seeds(db, body, node)).collect()
    });
    ItemFacts {
        bodies: bodies.collect(),
    }
}

fn seeds(db: &dyn DeclDb, body: &BodyGraph, node: &Node) -> Facts {
    let does = match &node.kind {
        NodeKind::Call(callee) => {
            op_of_a_call(db, callee, node, body.regions[node.region as usize])
        }
        NodeKind::Step(StepKind::Assign | StepKind::Raise | StepKind::NotFound)
        | NodeKind::Value(_)
        | NodeKind::Part(_)
        | NodeKind::Sink(_) => None,
    };
    let is_unknown = node.ty == Some(Ty::Unknown);
    let ops: ElemSet<Op> = does
        .into_iter()
        .map(|op| (Elem::Own(Op::InContext(op)), is_unknown))
        .collect();
    let mut facts = Facts::default();
    facts.does.in_request = ops.clone();
    facts.does.ops = ops;
    facts
}

/// What a call of `callee` does that not every context allows. What the project's own functions do comes with their
/// summaries, so here an exposed one is only something that a server answers.
fn op_of_a_call(
    db: &dyn DeclDb,
    callee: &Callee,
    node: &Node,
    region: Region,
) -> Option<ContextOp> {
    let is_kept = region == Region::Fixed(Context::Initializer);
    match callee {
        Callee::Item(item) if is_exposed(db, item) => Some(if node.ty.as_ref()?.is_live() {
            ContextOp::StartRead
        } else {
            ContextOp::Waits
        }),
        Callee::Api(key) => Some(Runs::of(key)?.op?.in_a_call(is_kept)),
        Callee::BuiltIn(name) => Some(Runs::of_name(*name)?.op?.in_a_call(is_kept)),
        Callee::Param(_)
        | Callee::Item(_)
        | Callee::Inner(_)
        | Callee::Imported(_)
        | Callee::Package(_)
        | Callee::Method { .. }
        | Callee::Held
        | Callee::Unknown => None,
    }
}

/// Whether `item` is a function that a server runs and the browser may call.
pub(super) fn is_exposed(db: &dyn DeclDb, item: &ItemKey) -> bool {
    let signature = db.signature(item);
    matches!(&signature.kind, ItemSignatureKind::Function(sig) if sig.runs == decl::Runs::Exposed)
}
