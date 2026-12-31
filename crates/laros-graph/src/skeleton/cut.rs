//! What the handlers of a part read that was worked out to show the page, like the `product` in
//! `on:click=@{() => add(product.id)}`. Nothing in the declaration calls a handler, so it reaches the part only by this
//! (Compiler → 14. Keys and the route graph → What the cut adds to a part's key).

use laros_hir::{AttrPrefix, AttrValue, ElementId, Expr};

use crate::body_graph::{BodyPlace, Callee, Named, NodeKind, ValueNode};
use crate::facts::{ElemSet, Key};

use super::bodies::{At, Bodies};
use super::keys::{Hole, all_of};

/// What the handlers of `element` add to the key of its part. `keys` are those of all nodes.
pub(super) fn cut_of(
    element: ElementId,
    bodies: &Bodies<'_>,
    keys: &[Vec<Key<Hole>>],
) -> Key<Hole> {
    let mut cut = Key::default();
    for from in read_by_handlers(element, bodies) {
        cut.join(&worked_out(from, bodies, keys));
    }
    cut
}

/// The nodes outside of the handlers of `element` whose values they read.
pub(super) fn read_by_handlers(element: ElementId, bodies: &Bodies<'_>) -> Vec<At> {
    let mut run = handlers_of(element, bodies);
    let mut read = Vec::new();
    let mut next = 0;
    while let Some(&place) = run.get(next) {
        next += 1;
        for index in bodies.nodes_of(place) {
            let from = bodies.origin_of((place, index));
            let of = bodies.node_at(from);
            // A function in the declaration reads for the handler that calls it, or hands it on.
            if let NodeKind::Call(Callee::Inner(function))
            | NodeKind::Value(ValueNode::Function(function)) = of.kind
            {
                let called = BodyPlace::Function(function);
                if !run.contains(&called) {
                    run.push(called);
                }
            } else {
                read.push(from);
            }
        }
    }
    read.retain(|from| !run.contains(&from.0));
    read
}

/// The code that the events of `element` run.
fn handlers_of(element: ElementId, bodies: &Bodies<'_>) -> Vec<BodyPlace> {
    let mut run = Vec::new();
    for (at, attr) in (0..).zip(&bodies.body.elements[element].attrs) {
        if attr.prefix != AttrPrefix::On {
            continue;
        }
        run.push(BodyPlace::Event(element, at));
        if let AttrValue::Value(value) = attr.value {
            for value in bodies.body.values_of(value) {
                if let Expr::Lambda(lambda) = bodies.body.exprs[value] {
                    run.push(BodyPlace::Function(lambda));
                }
            }
        }
    }
    run
}

/// What the value of the node `at` depends on, as far as it was worked out to show the page. The browser has its own state
/// anyway.
fn worked_out(at: At, bodies: &Bodies<'_>, keys: &[Vec<Key<Hole>>]) -> Key<Hole> {
    let via_arg = ElemSet::default();
    if let Some(bound) = bodies.bound_at(at) {
        let direct = ElemSet::of(Hole::Cut(bound));
        return Key { direct, via_arg };
    }
    let key = &keys[bodies.place_of(at.0)][at.1 as usize];
    match &bodies.node_at(at).kind {
        // What a read has answered comes from a server, as in `Done(p) => <button on:click=@{() => add(p.id)}>`.
        NodeKind::Value(ValueNode::Live) => {
            let direct = all_of([&key.direct], |it| matches!(it, Hole::Read(_)));
            let via_arg = if direct.is_empty() {
                via_arg
            } else {
                key.via_arg.clone()
            };
            Key { direct, via_arg }
        }
        NodeKind::Value(
            ValueNode::Mut
            | ValueNode::Source
            | ValueNode::UrlMut
            | ValueNode::LocalMut
            | ValueNode::Ref
            | ValueNode::Mount
            | ValueNode::Dom
            | ValueNode::Named(Named::StoreField(..)),
        ) => Key::default(),
        NodeKind::Value(
            ValueNode::Param
            | ValueNode::Const
            | ValueNode::Derived
            | ValueNode::Caught
            | ValueNode::Captured
            | ValueNode::Named(_)
            | ValueNode::Function(_)
            | ValueNode::Result,
        )
        | NodeKind::Call(_)
        | NodeKind::Part(_)
        | NodeKind::Step(_)
        | NodeKind::Sink(_) => key.clone(),
    }
}
