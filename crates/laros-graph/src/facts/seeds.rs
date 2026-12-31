//! What each node of a body adds to the facts by itself (Compiler → 13. The fact engine → Seeds, op by op). Nothing
//! travels along the links yet.

use laros_base::ItemKey;
use laros_hir::{ContextOp, Runs};
use laros_types::{DeclDb, ItemSignatureKind, Ty, decl};

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, ItemGraph, LinkEnd, LinkKind, Node, NodeId, NodeKind, Region,
    StepKind, ValueNode,
};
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
        let nodes = (0..).zip(&body.nodes);
        nodes
            .map(|(index, node)| seeds(db, graph, body, (index, node)))
            .collect()
    });
    ItemFacts {
        bodies: bodies.collect(),
    }
}

fn seeds(
    db: &dyn DeclDb,
    graph: &ItemGraph,
    body: &BodyGraph,
    (index, node): (u32, &Node),
) -> Facts {
    let changes = changes_state(graph, body, index).then_some(ContextOp::State);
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
    let ops = changes.into_iter().chain(does);
    let ops: ElemSet<Op> = ops
        .map(|op| (Elem::Own(Op::InContext(op)), is_unknown))
        .collect();
    let mut facts = Facts::default();
    facts.does.in_request = ops.clone();
    facts.does.ops = ops;
    facts
}

/// Whether the node `index` of `body` changes state: a variable of the component itself, or a field of a form there.
fn changes_state(graph: &ItemGraph, body: &BodyGraph, index: u32) -> bool {
    let mut links = body.links.iter();
    links.any(|link| {
        let changed = match &link.to {
            _ if link.kind != LinkKind::Writes || link.from != index => return false,
            LinkEnd::Node(there) => NodeId {
                body: body.id.clone(),
                index: *there,
            },
            LinkEnd::Outer(there) => there.clone(),
            LinkEnd::Inner(_) | LinkEnd::Body(_) => return false,
        };
        is_of_a_component(&changed)
            && matches!(
                node_of(graph, &changed).map(|node| &node.kind),
                Some(NodeKind::Value(
                    ValueNode::Mut | ValueNode::UrlMut | ValueNode::LocalMut | ValueNode::Live
                ))
            )
    })
}

fn node_of<'a>(graph: &'a ItemGraph, node: &NodeId) -> Option<&'a Node> {
    let mut bodies = graph.bodies.iter();
    let body = bodies.find(|body| body.id == node.body)?;
    body.nodes.get(node.index as usize)
}

/// Whether `node` stands straight in the body of a component, a page, a layout or a store.
fn is_of_a_component(node: &NodeId) -> bool {
    node.body.place == BodyPlace::Root && node.body.item.kind.has_component_body()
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
        // A prop that gives nothing back is there to change something of whoever gave it.
        Callee::Param(prop) if is_of_a_component(prop) => {
            (node.ty == Some(Ty::Void)).then_some(ContextOp::State)
        }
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
