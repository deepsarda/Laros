//! The parts of a body with their steps, read off its graph.

use std::collections::BTreeMap;

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_hir::Body;
use laros_types::{ItemSignature, ItemSignatureKind, Ty, TypeDefId, is_std_named};

use crate::body_graph::{
    BodyGraph, Branch, ItemGraph, Link, LinkEnd, LinkKind, NodeKind, PartKind, ValueNode,
};

use super::model::{
    Bound, BoundKind, Insert, Inserted, ShapePart, SkeletonKind, SkeletonShape, Step, StepKind,
};
use super::names;

/// The skeleton of `item`. `None` for one that shows nothing. `body` is its block, and `graph` the graph of that.
#[must_use]
pub fn shape_of(
    item: &ItemKey,
    signature: &ItemSignature,
    body: &Body,
    graph: &ItemGraph,
) -> Option<SkeletonShape> {
    let shows_something = item.kind.has_component_body() || !body.elements.is_empty();
    let root = graph.bodies.first().filter(|_| shows_something)?;
    let params = body.params.iter().map(|&param| &body.locals[param].name);
    let mut shape = SkeletonShape {
        parts: Vec::new(),
        bound: params.map(bound).collect(),
        inserts: Vec::new(),
        gate: gate_of(signature),
    };
    add_parts(&mut shape, item, body, root);
    Some(shape)
}

fn bound(name: &Name) -> Bound {
    let kind = if name.as_str() == "children" {
        BoundKind::Children
    } else {
        BoundKind::Prop
    };
    let name = name.clone();
    Bound { kind, name }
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

fn add_parts(shape: &mut SkeletonShape, item: &ItemKey, body: &Body, graph: &BodyGraph) {
    let name = if let ItemName::Ident(name) = &item.name {
        Some(name.clone())
    } else {
        None
    };
    shape.parts.push(ShapePart {
        kind: SkeletonKind::Root,
        parent: None,
        steps: vec![Step::new(StepKind::Body, name)],
    });
    let stands = Stands::of(graph);
    // The place among the parts of each node that is one.
    let mut placed: BTreeMap<u32, u32> = BTreeMap::new();
    let mut numbers: BTreeMap<(u32, Vec<Step>), u32> = BTreeMap::new();
    for (index, node) in (0..).zip(&graph.nodes) {
        let NodeKind::Part(kind) = node.kind else {
            continue;
        };
        let part = u32::try_from(shape.parts.len()).expect("fewer than 2^32 parts");
        let outer = stands.inside.get(&index).copied();
        let branch = outer.and_then(|outer| {
            let branch = *stands.branch.get(&(outer, index))?;
            let origin = graph.nodes[outer as usize].origin;
            Some(names::of_branch(body, origin, branch))
        });
        let mut own = names::of_part(body, kind, node.origin);
        if kind == PartKind::Insertion {
            let value = stands.value_in(index, graph);
            shape.inserts.push(Insert { part, value });
            if item.kind == ItemKind::Layout && is_children(value, &shape.bound) {
                own = Step::new(StepKind::Children, None);
            }
        }
        // What stands around a part comes in front of it.
        let parent = outer.map_or(0, |outer| placed[&outer]);
        let beside = branch.iter().chain([&own]).cloned().collect();
        let number = numbers.entry((parent, beside)).or_default();
        own.nth = *number;
        *number += 1;
        placed.insert(index, part);
        shape.parts.push(ShapePart {
            kind: SkeletonKind::Part(kind),
            parent: Some(parent),
            steps: branch.into_iter().chain([own]).collect(),
        });
    }
}

/// Where each node of a body stands, and what it's made from.
#[derive(Default)]
struct Stands<'a> {
    /// The part around a part.
    inside: BTreeMap<u32, u32>,
    /// The branch of the first in which the second is.
    branch: BTreeMap<(u32, u32), Branch>,
    uses: BTreeMap<u32, Vec<&'a Link>>,
}

impl<'a> Stands<'a> {
    fn of(graph: &'a BodyGraph) -> Self {
        let mut stands = Self::default();
        for link in &graph.links {
            let LinkEnd::Node(to) = link.to else {
                continue;
            };
            if let LinkKind::Control(branch) = link.kind {
                stands.branch.insert((link.from, to), branch);
            } else if link.kind == LinkKind::Inside {
                stands.inside.insert(to, link.from);
            } else if link.kind == LinkKind::Uses {
                stands.uses.entry(to).or_default().push(link);
            }
        }
        stands
    }

    /// The value that the insertion `at` shows. The nodes of what a body takes are its first, in their order.
    fn value_in(&self, at: u32, graph: &BodyGraph) -> Inserted {
        let is_taken = |link: &Link| {
            let node = &graph.nodes[link.from as usize];
            // What's read out of a record or a list links with that too.
            let is_markup = |ty: &Ty| is_std_named(ty.behind_null(), "Markup");
            node.kind == NodeKind::Value(ValueNode::Param)
                && node.ty.as_ref().is_some_and(is_markup)
        };
        match self.uses.get(&at).map(Vec::as_slice) {
            Some([link]) if is_taken(link) => Inserted::Bound(link.from),
            _ => Inserted::Opaque,
        }
    }
}

fn is_children(value: Inserted, bound: &[Bound]) -> bool {
    matches!(value, Inserted::Bound(at) if bound[at as usize].kind == BoundKind::Children)
}
