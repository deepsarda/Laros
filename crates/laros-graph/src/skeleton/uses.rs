//! The parts that show another body: the tag of a component, and a call of a function that gives markup.

use laros_base::{ItemKind, ItemName, Name};
use laros_hir::{AttrPrefix, AttrValue, BodyResolution, Resolution};

use crate::body_graph::{BodyGraph, BodyPlace, Callee, Link, NodeKind, Origin, PartKind};

use super::bodies::Bodies;
use super::model::{Handed, Passed, UseCallee};

/// What the part `at` shows, which is made from `reads`, and what a function is called that no tag names. `None` for a part
/// that shows no other body, or something that only exists when the program runs.
pub(super) fn shown_at(
    at: u32,
    reads: &[&Link],
    graph: &BodyGraph,
    bodies: &Bodies<'_>,
) -> Option<(UseCallee, Option<Name>)> {
    let is_tag = graph.nodes[at as usize].kind == NodeKind::Part(PartKind::Use);
    let (_, callee) = shown_by(at, reads, graph)?;
    match callee {
        Callee::Item(item) => {
            let name = if let ItemName::Ident(name) = &item.name {
                Some(name.clone())
            } else {
                None
            };
            Some((UseCallee::Item(item.clone()), name))
        }
        Callee::Param(taken) => {
            let at = bodies.bound_at((taken.body.place, taken.index))?;
            let name = bodies.bound()[at as usize].name.clone();
            Some((UseCallee::Bound(at), Some(name)))
        }
        &Callee::Inner(function) => {
            let place = BodyPlace::Function(function);
            let root = bodies.root_of(place)?;
            Some((UseCallee::Inner(root), bodies.name_of(place)))
        }
        Callee::Api(item) if is_tag => Some((UseCallee::Library(item.clone()), None)),
        Callee::Api(_)
        | Callee::BuiltIn(_)
        | Callee::Imported(_)
        | Callee::Package(_)
        | Callee::OfStore(..)
        | Callee::Method { .. }
        | Callee::Held
        | Callee::Unknown => is_tag.then_some((UseCallee::Unknown, None)),
    }
}

/// The call that gives the part `at` what it shows, which is made from `reads`, and what it calls. `None` for a part that
/// shows something else than what one call gives.
pub(super) fn shown_by<'a>(
    at: u32,
    reads: &[&Link],
    graph: &'a BodyGraph,
) -> Option<(u32, &'a Callee)> {
    let call = match (&graph.nodes[at as usize].kind, reads) {
        (NodeKind::Part(PartKind::Use), _) => call_of(at),
        (NodeKind::Part(PartKind::Insertion), [link]) => link.from,
        _ => return None,
    };
    if let NodeKind::Call(callee) = &graph.nodes.get(call as usize)?.kind {
        Some((call, callee))
    } else {
        None
    }
}

/// The call of the component whose tag is the part `at`: the node right behind it.
pub(super) const fn call_of(at: u32) -> u32 {
    at + 1
}

/// Whether the node `at` is the call of a component.
pub(super) fn is_of_a_tag(at: u32, graph: &BodyGraph) -> bool {
    let before = at.checked_sub(1).map(|it| &graph.nodes[it as usize].kind);
    before == Some(&NodeKind::Part(PartKind::Use))
}

/// The markup that the component of the tag `origin` gets as it is, like `footer=@{footer}`, and the functions of this
/// declaration that give it some, like `row=@{(Person p) => <td>@{p.name}</td>}`. So are those of the app that stand there by
/// their `names`. `reads` lead to the component's call.
pub(super) fn passed_on(
    origin: Origin,
    reads: &[&Link],
    place: BodyPlace,
    bodies: &Bodies<'_>,
    names: &BodyResolution,
) -> Vec<Passed> {
    let body = bodies.body;
    let Origin::Element(element) = origin else {
        return Vec::new();
    };
    let mut passed = Vec::new();
    for attr in &body.elements[element].attrs {
        let AttrValue::Value(value) = attr.value else {
            continue;
        };
        if attr.prefix != AttrPrefix::Plain {
            continue;
        }
        for value in body.values_of(value) {
            let mut reads = reads.iter().filter(|it| it.cause == Origin::Expr(value));
            let handed = reads.find_map(|it| bodies.held_at((place, it.from)));
            let handed = handed.or_else(|| {
                let Some(Resolution::Item(item)) = names.expr_resolutions.get(value) else {
                    return None;
                };
                (item.kind == ItemKind::Function).then(|| Handed::Item(item.clone()))
            });
            passed.extend(handed.map(|value| Passed {
                prop: attr.name.clone(),
                value,
            }));
        }
    }
    passed
}
