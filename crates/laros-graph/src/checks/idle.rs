//! A call on a line of its own that only gives a value (Language specification → Statements → Blocks and their values,
//! rule 3).

use std::collections::BTreeSet;

use laros_diagnostics::{Anchor, BodyPart, BodyRef, Diagnostic};
use laros_hir::visit::{BodyVisitor, walk_expr};
use laros_hir::{Body, ExprId, InnerBodyId};
use laros_types::BodyTypes;

use crate::body_graph::{Callee, ItemGraph, Node, NodeKind, Origin};
use crate::facts::Facts;
use crate::summary::Solved;

/// The errors of the calls in `types` that do nothing by the `facts` of `graph`, neither themselves nor in what they're
/// given: `save(draft).orBug("it has a title")` saves. A function that only the program's run decides on may do
/// something.
#[must_use]
pub fn idle_calls(
    graph: &ItemGraph,
    facts: &Solved,
    body: &Body,
    types: &BodyTypes,
) -> Vec<Diagnostic> {
    let Some(first) = graph.bodies.first() else {
        return Vec::new();
    };
    if types.idle_calls.is_empty() {
        return Vec::new();
    }
    let bodies = graph.bodies.iter().zip(&facts.bodies);
    let nodes = bodies.flat_map(|(body, facts)| body.nodes.iter().zip(&facts.nodes));
    let busy: BTreeSet<ExprId> = nodes
        .filter(|(node, facts)| may_do_something(node, facts))
        .filter_map(|(node, _)| {
            let Origin::Expr(expr) = node.origin else {
                return None;
            };
            Some(expr)
        })
        .collect();
    let block = BodyRef {
        item: first.id.item.clone(),
        part: BodyPart::Block,
    };
    let idle = types.idle_calls.iter().filter(|(call, _)| {
        let mut line = Line {
            busy: &busy,
            is_busy: false,
        };
        line.visit_expr(body, **call);
        !line.is_busy
    });
    idle.map(|(call, message)| {
        let at = Anchor::Body {
            body: block.clone(),
            node: Origin::Expr(*call).anchor(),
        };
        Diagnostic::new(message.clone(), at)
    })
    .collect()
}

fn may_do_something(node: &Node, facts: &Facts) -> bool {
    let NodeKind::Call(callee) = &node.kind else {
        // One that steers a live value is a step.
        return matches!(node.kind, NodeKind::Step(_));
    };
    let is_known = match callee {
        // What a function of the library does with one that it's given is in its facts.
        Callee::Api(_) | Callee::BuiltIn(_) => true,
        Callee::Item(_) | Callee::Inner(_) => {
            node.given.iter().all(|given| given.functions.is_empty())
        }
        Callee::Imported(_)
        | Callee::Package(_)
        | Callee::OfStore(..)
        | Callee::Param(_)
        | Callee::Method { .. }
        | Callee::Held
        | Callee::Unknown => false,
    };
    let does = &facts.does;
    // Where nobody knows what a function does, as with one that has an error, a failure says so.
    !(is_known && does.ops.is_empty() && does.raises.is_empty() && does.fails.is_empty())
}

/// Whether one of the `busy` calls stands in an expression. What a lambda in there does is no part of it.
struct Line<'a> {
    busy: &'a BTreeSet<ExprId>,
    is_busy: bool,
}

impl BodyVisitor for Line<'_> {
    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        self.is_busy |= self.busy.contains(&expr);
        walk_expr(self, body, expr);
    }

    fn visit_inner_body(&mut self, _: &Body, _: InnerBodyId) {}
}
