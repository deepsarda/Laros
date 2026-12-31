//! The parts of a body with their steps, read off its graph.

use std::collections::BTreeMap;

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_hir::Body;
use laros_types::{ItemSignature, ItemSignatureKind, Ty, TypeDefId};

use crate::body_graph::{
    BodyGraph, Branch, ItemGraph, Link, LinkEnd, LinkKind, NodeKind, PartKind,
};

use super::model::{
    Bound, BoundKind, Insert, Inserted, ShapePart, ShapeUse, SkeletonKind, SkeletonShape, Step,
    StepKind,
};
use super::{names, uses};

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
        uses: Vec::new(),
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
        fills: None,
        steps: vec![Step::new(StepKind::Body, name)],
    });
    let stands = Stands::of(graph);
    // The place among the parts of each node that is one.
    let mut placed: BTreeMap<u32, u32> = BTreeMap::new();
    let mut numbers: BTreeMap<(u32, Option<Name>, Vec<Step>), u32> = BTreeMap::new();
    for (index, node) in (0..).zip(&graph.nodes) {
        let NodeKind::Part(mut kind) = node.kind else {
            continue;
        };
        let part = u32::try_from(shape.parts.len()).expect("fewer than 2^32 parts");
        let mut own = names::of_part(body, kind, node.origin);
        if let Some(callee) = uses::shown_at(index, stands.made_from(index), graph) {
            let mut passed = Vec::new();
            if kind == PartKind::Use {
                let props = stands.made_from(uses::call_of(index));
                passed = uses::passed_on(body, node.origin, props, graph);
                own.is_keyed = names::is_keyed(body, node.origin);
            } else {
                // `@{card("Disk", used)}`: a function shows its body as a component does.
                kind = PartKind::Use;
                own = Step::new(StepKind::Use, uses::function_name(&callee, &shape.bound));
            }
            shape.uses.push(ShapeUse {
                part,
                callee,
                passed,
            });
        } else if kind == PartKind::Insertion {
            let value = inserted(stands.made_from(index), graph);
            shape.inserts.push(Insert { part, value });
            if item.kind == ItemKind::Layout && is_children(value, &shape.bound) {
                own = Step::new(StepKind::Children, None);
            }
        }
        let around = stands.inside.get(&index).copied();
        let between = around.and_then(|(outer, _)| {
            let outer_node = &graph.nodes[outer as usize];
            if outer_node.kind == NodeKind::Part(PartKind::Boundary) {
                return Some(names::of_content());
            }
            let branch = *stands.branch.get(&(outer, index))?;
            Some(names::of_branch(body, outer_node.origin, branch))
        });
        // What stands around a part comes in front of it.
        let parent = around.map_or(0, |(outer, _)| placed[&outer]);
        let fills = around.and_then(|(_, fills)| fills.cloned());
        // Two of one name are counted together, whether they have a key or not.
        let counted = Step {
            is_keyed: false,
            ..own.clone()
        };
        let beside = between.clone().into_iter().chain([counted]).collect();
        let number = numbers.entry((parent, fills.clone(), beside)).or_default();
        own.nth = *number;
        *number += 1;
        placed.insert(index, part);
        shape.parts.push(ShapePart {
            kind: SkeletonKind::Part(kind),
            parent: Some(parent),
            fills,
            steps: between.into_iter().chain([own]).collect(),
        });
    }
}

/// Where each node of a body stands, and what it's made from.
#[derive(Default)]
struct Stands<'a> {
    /// The part around a part, and the prop of it that the part fills, if that's a component.
    inside: BTreeMap<u32, (u32, Option<&'a Name>)>,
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
                stands.inside.insert(to, (link.from, link.fields.first()));
            } else if link.kind == LinkKind::Uses {
                stands.uses.entry(to).or_default().push(link);
            }
        }
        stands
    }

    /// The links with what the node `at` is made from.
    fn made_from(&self, at: u32) -> &[&'a Link] {
        self.uses.get(&at).map_or(&[], Vec::as_slice)
    }
}

/// The value that an insertion shows, which is made from `reads`.
fn inserted(reads: &[&Link], graph: &BodyGraph) -> Inserted {
    let value = if let [link] = reads {
        uses::taken(link, graph)
    } else {
        None
    };
    value.map_or(Inserted::Opaque, Inserted::Bound)
}

fn is_children(value: Inserted, bound: &[Bound]) -> bool {
    matches!(value, Inserted::Bound(at) if bound[at as usize].kind == BoundKind::Children)
}
