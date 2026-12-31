//! The parts that show another body: the tag of a component, and a call of a function that gives markup.

use laros_base::{ItemKey, ItemName, Name};
use laros_hir::{AttrPrefix, AttrValue, Body};
use laros_types::{Ty, is_std_named};

use crate::body_graph::{BodyGraph, Callee, Link, NodeKind, Origin, PartKind, ValueNode};

use super::model::{Bound, Passed, UseCallee};

/// What the part `at` shows, which is made from `reads`. `None` for one that shows no other body, or something that only
/// exists when the program runs.
pub(super) fn shown_at(at: u32, reads: &[&Link], graph: &BodyGraph) -> Option<UseCallee> {
    let part = &graph.nodes[at as usize].kind;
    let is_tag = *part == NodeKind::Part(PartKind::Use);
    let call = match reads {
        _ if is_tag => call_of(at),
        [link] if *part == NodeKind::Part(PartKind::Insertion) => link.from,
        _ => return None,
    };
    let NodeKind::Call(callee) = &graph.nodes.get(call as usize)?.kind else {
        return None;
    };
    match callee {
        Callee::Item(item) => Some(UseCallee::Item(item.clone())),
        Callee::Param(taken) if taken.body == graph.id => Some(UseCallee::Bound(taken.index)),
        Callee::Api(item) if is_tag => Some(UseCallee::Library(item.clone())),
        Callee::Api(_)
        | Callee::BuiltIn(_)
        | Callee::Imported(_)
        | Callee::Package(_)
        | Callee::Inner(_)
        | Callee::Param(_)
        | Callee::Method { .. }
        | Callee::OfStore(..)
        | Callee::Held
        | Callee::Unknown => is_tag.then_some(UseCallee::Unknown),
    }
}

/// The call of the component whose tag is the part `at`: the node right behind it.
pub(super) const fn call_of(at: u32) -> u32 {
    at + 1
}

/// What the function `callee` is called, which no tag names.
pub(super) fn function_name(callee: &UseCallee, bound: &[Bound]) -> Option<Name> {
    match callee {
        UseCallee::Item(ItemKey {
            name: ItemName::Ident(name),
            ..
        }) => Some(name.clone()),
        UseCallee::Bound(at) => Some(bound[*at as usize].name.clone()),
        UseCallee::Item(_) | UseCallee::Library(_) | UseCallee::Unknown => None,
    }
}

/// The markup that the body itself takes and hands to the component of the tag `origin`, like `footer=@{footer}`. `reads`
/// lead to the call of that component.
pub(super) fn passed_on(
    body: &Body,
    origin: Origin,
    reads: &[&Link],
    graph: &BodyGraph,
) -> Vec<Passed> {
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
            passed.extend(reads.find_map(|it| taken(it, graph)).map(|value| Passed {
                prop: attr.name.clone(),
                value,
            }));
        }
    }
    passed
}

/// Which of the values that the body takes `link` leads from, if that's markup, or a function that gives some. The nodes of
/// what a body takes are its first, in their order.
pub(super) fn taken(link: &Link, graph: &BodyGraph) -> Option<u32> {
    let node = &graph.nodes[link.from as usize];
    // A value out of a list or a record links with that too, so the type decides.
    let gives_markup = node.ty.as_ref().is_some_and(|ty| {
        let given = if let Ty::Fn(function) = ty.behind_null() {
            &function.ret
        } else {
            ty
        };
        is_std_named(given.behind_null(), "Markup")
    });
    (node.kind == NodeKind::Value(ValueNode::Param) && gives_markup).then_some(link.from)
}
