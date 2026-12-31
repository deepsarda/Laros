//! The nodes of one body, and the links between them (Compiler → 13. The fact engine → The body graph, as data).

mod model;
mod walk;

pub use model::{
    BodyGraph, BodyId, BodyPlace, Branch, Callee, Given, ItemGraph, Link, LinkEnd, LinkKind, Named,
    Node, NodeId, NodeKind, OnFailure, Origin, PartKind, Region, SinkKind, StepKind, Taker,
    ValueNode,
};
pub(crate) use walk::context_of_a_file;
pub use walk::{TypedBody, graph_of};
