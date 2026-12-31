//! The parts of a declaration with their steps, read off its graph.

use laros_base::ItemKey;
use laros_hir::{Body, BodyResolution};
use laros_types::{ItemSignature, ItemSignatureKind, Ty, TypeDefId};

use crate::body_graph::ItemGraph;

use super::adding::add_parts;
use super::bodies::{Bodies, is_part};
use super::model::SkeletonShape;

/// The skeleton of `item`. `None` for one that shows nothing. `body` is its block with what the names in there stand for,
/// and `graph` the graph of that.
#[must_use]
pub fn shape_of(
    item: &ItemKey,
    signature: &ItemSignature,
    (body, names): (&Body, &BodyResolution),
    graph: &ItemGraph,
) -> Option<SkeletonShape> {
    // `return badge(text)` shows something without a tag.
    let mut nodes = graph.bodies.iter().flat_map(|it| &it.nodes);
    if !item.kind.has_component_body() && body.elements.is_empty() && !nodes.any(is_part) {
        return None;
    }
    let bodies = Bodies::of(item, body, graph);
    let mut shape = SkeletonShape {
        parts: Vec::new(),
        bound: bodies.bound().to_vec(),
        uses: Vec::new(),
        inserts: Vec::new(),
        gate: gate_of(signature),
    };
    for body in &graph.bodies {
        if bodies.root_of(body.id.place).is_some() {
            add_parts(&mut shape, item, (graph, body), &bodies, names);
        }
    }
    Some(shape)
}

/// The providers that can turn a visitor away from a page or a layout.
fn gate_of(signature: &ItemSignature) -> Vec<TypeDefId> {
    let (ItemSignatureKind::Page(sig) | ItemSignatureKind::Layout(sig)) = &signature.kind else {
        return Vec::new();
    };
    let provided = sig.requires.iter().filter_map(|ty| {
        let Ty::Adt(provided) = ty else {
            return None;
        };
        Some(provided.def.clone())
    });
    provided.collect()
}
