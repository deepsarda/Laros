//! What the handlers of a part read that was worked out to show the page, like the `product` in
//! `on:click=@{() => add(product.id)}`. Nothing in the declaration calls a handler, so it reaches the part only by this
//! (Compiler → 14. Keys and the route graph → What the cut adds to a part's key).

use laros_hir::{AttrPrefix, AttrValue, ElementId, Expr};
use laros_types::Ty;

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
    all_worked_out(&read_by_handlers(element, bodies), bodies, keys)
}

/// What a value adds for a handler that gets it as a prop. It's made from the nodes `reads`, or a function whose code
/// stands at `run`.
pub(super) fn cut_from(
    run: Vec<BodyPlace>,
    reads: Vec<At>,
    bodies: &Bodies<'_>,
    keys: &[Vec<Key<Hole>>],
) -> Key<Hole> {
    all_worked_out(&read_outside(run, reads, bodies), bodies, keys)
}

/// The nodes outside of the handlers of `element` whose values they read.
pub(super) fn read_by_handlers(element: ElementId, bodies: &Bodies<'_>) -> Vec<At> {
    read_outside(handlers_of(element, bodies), Vec::new(), bodies)
}

/// The nodes outside of the code at `run` whose values it reads, with those of `reads`.
fn read_outside(mut run: Vec<BodyPlace>, mut reads: Vec<At>, bodies: &Bodies<'_>) -> Vec<At> {
    let mut outside = Vec::new();
    let mut next = 0;
    loop {
        for read in reads.drain(..) {
            let from = bodies.origin_of(read);
            let of = bodies.node_at(from);
            let is_live = bodies.node_at(read).ty.as_ref().is_some_and(Ty::is_live);
            // A function in the declaration reads for the code that calls it, or hands it on.
            if let NodeKind::Call(Callee::Inner(function))
            | NodeKind::Value(ValueNode::Function(function)) = of.kind
            {
                let called = BodyPlace::Function(function);
                if !run.contains(&called) {
                    run.push(called);
                }
            } else if !is_live || !run.contains(&read.0) {
                // The browser has a live value itself, so the code gets that there. What an arm took out of one was worked
                // out for the page, as in `Done(p) => <button on:click=@{() => add(p.id)}>`.
                outside.push(from);
            }
        }
        let Some(&place) = run.get(next) else {
            break;
        };
        next += 1;
        reads.extend(bodies.nodes_of(place).map(|index| (place, index)));
    }
    outside.retain(|from| !run.contains(&from.0));
    outside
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

fn all_worked_out(read: &[At], bodies: &Bodies<'_>, keys: &[Vec<Key<Hole>>]) -> Key<Hole> {
    let mut all = Key::default();
    for from in read {
        all.join(&worked_out(*from, bodies, keys));
    }
    all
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
        // Only its answer is left here, or a component gets it, which may have such an arm.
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
