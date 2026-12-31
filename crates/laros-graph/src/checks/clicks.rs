//! What a browser only asks a visitor right after a click (The graph → Facts, "The click rules"; API reference → 15.5
//! Web push). Code that no event runs at all has its error from the contexts table.

use std::collections::BTreeSet;

use laros_base::{ItemKey, Name};
use laros_diagnostics::messages::E009;
use laros_diagnostics::{Diagnostic, Link, Message};
use laros_hir::{AttrPrefix, AttrValue, Body, ContextOp, Expr, InnerBodyId, comes_with_a_click};

use crate::body_graph::{
    BodyGraph, BodyPlace, ItemGraph, LinkEnd, LinkKind, NodeId, NodeKind, Region, ValueNode,
};
use crate::chain::{an_op, way_to};
use crate::contexts::Context;
use crate::facts::{CodeOf, Elem, Facts, Op, called_in, called_on, step};
use crate::summary::Solved;

use super::App;

/// The code of `item` that asks the visitor something too late, or for an event that isn't a click.
pub(super) fn asked_without_a_click(app: &App<'_>, item: &ItemKey) -> Vec<Diagnostic> {
    let facts = (app.known)(item).facts;
    let mut nodes = facts.bodies.iter().flat_map(|body| &body.nodes);
    if !nodes.any(|facts| does(facts, ContextOp::Asks)) {
        return Vec::new();
    }
    let code = (app.code_of)(item);
    let mut errors = Vec::new();
    for (body, solved) in code.graph.bodies.iter().zip(&facts.bodies) {
        let event = event_of(&code.body, body.id.place).map(Name::as_str);
        let event = event.filter(|event| !comes_with_a_click(event));
        for (index, node) in (0..).zip(&solved.nodes) {
            if !may_do_it(body, index, node) {
                continue;
            }
            errors.extend(match event {
                Some(event) => in_another_event(app, &code, &facts, &id(body, index), node, event),
                None => too_late(app, body, &solved.nodes, index),
            });
        }
    }
    errors
}

/// Whether the context of the node `at` allows everything that the node does, whose facts are `facts`. If not, it has an
/// error already.
fn may_do_it(body: &BodyGraph, at: u32, facts: &Facts) -> bool {
    let Region::Fixed(context) = body.regions[body.nodes[at as usize].region as usize] else {
        return true;
    };
    let ops = &facts.does.ops;
    ops.iter().all(
        |(elem, _)| !matches!(elem, Elem::Own(Op::InContext(op)) if !context.rule().allows(*op)),
    )
}

/// The error at the node `here` if it asks something, or runs an action that does, in the handler of `event`. Its facts
/// are `does_here`, and those of the declaration `facts`.
fn in_another_event(
    app: &App<'_>,
    code: &CodeOf,
    facts: &Solved,
    here: &NodeId,
    does_here: &Facts,
    event: &str,
) -> Option<Diagnostic> {
    let event = format!("on:{event}");
    if does(does_here, ContextOp::Asks) {
        let message = E009::PromptInAnotherEvent { event };
        return Some(refused(app, message, here, way_from(app, here)));
    }
    if !does(does_here, ContextOp::StartRun) {
        return None;
    }
    let run = function_of_a_run(&code.graph, here)?;
    let mut inside = (0..).zip(&facts.bodies[run].nodes);
    let (asks, _) = inside.find(|(_, facts)| does(facts, ContextOp::Asks))?;
    let mut way = vec![here.clone()];
    way.extend(way_from(app, &id(&code.graph.bodies[run], asks)));
    let action = called_on(here, app.code_of)?;
    Some(refused(app, E009::NotAClick { action, event }, here, way))
}

/// The error at the node `at` if it asks something after another node has taken time.
fn too_late(app: &App<'_>, body: &BodyGraph, facts: &[Facts], at: u32) -> Option<Diagnostic> {
    if !does(&facts[at as usize], ContextOp::Asks) {
        return None;
    }
    let before = id(body, waits_before(body, facts, at)?);
    let before = called_in(&before, app.code_of)?;
    let message = E009::AfterWaiting { before };
    Some(refused(app, message, &id(body, at), Vec::new()))
}

fn refused(
    app: &App<'_>,
    message: impl Into<Message>,
    at: &NodeId,
    way: Vec<NodeId>,
) -> Diagnostic {
    let steps = way.iter().rev().filter(|_| way.len() > 1);
    let steps: Vec<Link> = steps.map(|node| step(node, app.code_of)).collect();
    Diagnostic::new(message, step(at, app.code_of).at).with_chain(steps)
}

fn way_from(app: &App<'_>, at: &NodeId) -> Vec<NodeId> {
    let asks = an_op(|op| *op == Op::InContext(ContextOp::Asks));
    way_to(app.db, app.known, at, &asks)
}

fn id(body: &BodyGraph, index: u32) -> NodeId {
    let body = body.id.clone();
    NodeId { body, index }
}

fn does(facts: &Facts, op: ContextOp) -> bool {
    facts.does.ops.via_unknown(&Elem::Own(Op::InContext(op))) == Some(false)
}

/// The first node that surely takes time before the node `at` of `body` comes: one in a branch counts only if `at` is
/// in that branch too, and one that `at` is an argument of comes after it.
fn waits_before(body: &BodyGraph, facts: &[Facts], at: u32) -> Option<u32> {
    let branches_of = |node: u32| {
        let links = body.links.iter();
        let links = links.filter(|it| it.to == LinkEnd::Node(node));
        let branches = links.filter_map(|link| match link.kind {
            LinkKind::Control(branch) => Some((link.from, branch)),
            LinkKind::Inside
            | LinkKind::Uses
            | LinkKind::Argument
            | LinkKind::Calls
            | LinkKind::Raises
            | LinkKind::Writes => None,
        });
        branches.collect::<Vec<_>>()
    };
    let around = branches_of(at);
    let mut made_from_it = BTreeSet::from([at]);
    // A call stands in front of its arguments, so one that's around another call has the lower number.
    let mut waiting = vec![at];
    while let Some(node) = waiting.pop() {
        for link in &body.links {
            if let LinkEnd::Node(to) = link.to
                && link.from == node
                && matches!(link.kind, LinkKind::Uses | LinkKind::Argument)
                && made_from_it.insert(to)
            {
                waiting.push(to);
            }
        }
    }
    let mut before = 0..at;
    before.find(|node| {
        does(&facts[*node as usize], ContextOp::Waits)
            && !made_from_it.contains(node)
            && branches_of(*node).iter().all(|it| around.contains(it))
    })
}

/// The function of the action that the node `at` runs, by its place among the bodies of `graph`: `turnOn.run()`, where
/// `turnOn` is `action(() => …)`. `None` for anything else, and for an action from outside.
fn function_of_a_run(graph: &ItemGraph, at: &NodeId) -> Option<usize> {
    // What a node is made of comes in the order of the code, so first the value in front of `.run`, then what the variable
    // holds, then the first argument of `action`.
    let first_of = |node: &NodeId| {
        graph.bodies.iter().find_map(|body| {
            let links = body.links.iter();
            let mut links = links.filter(|link| link.kind == LinkKind::Uses);
            let link = links.find(|link| match &link.to {
                LinkEnd::Node(index) => body.id == node.body && *index == node.index,
                LinkEnd::Outer(to) | LinkEnd::Inner(to) => to == node,
                LinkEnd::Body(_) => false,
            })?;
            Some(id(body, link.from))
        })
    };
    let mut seen = Vec::new();
    let mut node = at.clone();
    while !seen.contains(&node) {
        seen.push(node.clone());
        node = first_of(&node)?;
        let body = graph.bodies.iter().find(|body| body.id == node.body)?;
        if let NodeKind::Value(ValueNode::Function(function)) = body.nodes[node.index as usize].kind
        {
            let place = BodyPlace::Function(function);
            let mut bodies = graph.bodies.iter();
            return bodies.position(|body| {
                body.id.place == place && body.regions.contains(&Region::Fixed(Context::Task))
            });
        }
    }
    None
}

/// The event that runs the code at `place`, if that's the handler of one: `click`.
fn event_of(body: &Body, place: BodyPlace) -> Option<&Name> {
    let is_it = |value: &AttrValue, function: InnerBodyId| {
        let AttrValue::Value(value) = *value else {
            return false;
        };
        let mut values = body.values_of(value).into_iter();
        values.any(|it| matches!(body.exprs[it], Expr::Lambda(lambda) if lambda == function))
    };
    let attr = if let BodyPlace::Event(element, at) = place {
        &body.elements[element].attrs[at as usize]
    } else if let BodyPlace::Function(function) = place {
        let mut attrs = body.elements.iter().flat_map(|(_, it)| &it.attrs);
        attrs.find(|it| it.prefix == AttrPrefix::On && is_it(&it.value, function))?
    } else {
        return None;
    };
    Some(&attr.name)
}
