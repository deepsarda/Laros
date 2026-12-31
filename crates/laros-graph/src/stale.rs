//! A plain value of a component whose first value calls a function that reads something which can change (Language
//! specification → Declarations → Constants, rule 2). What it reads by itself, `infer` tells of.

use std::collections::{BTreeSet, HashSet};

use laros_base::{ItemKey, ItemKind};
use laros_diagnostics::messages::T032;
use laros_diagnostics::{Arg, Diagnostic, Link, Message};
use laros_hir::{Body, InnerBodyId, LocalId, LocalOrigin, Stmt, ValueKind};
use laros_types::{Ty, is_std_named, print_ty};

use crate::body_graph::{
    BodyGraph, BodyPlace, Callee, ItemGraph, LinkEnd, NodeId, NodeKind, Origin, ValueNode,
};
use crate::chain::first_way;
use crate::facts::{CodeOf, step};

/// The errors of the plain values that stand straight in the body of `item`.
#[must_use]
pub fn gone_stale(item: &ItemKey, code_of: &dyn Fn(&ItemKey) -> CodeOf) -> Vec<Diagnostic> {
    if !item.kind.has_component_body() {
        return Vec::new();
    }
    let CodeOf { body, graph } = code_of(item);
    let reads = Reads::of(&body, &graph);
    let stmts = body.blocks[body.root].stmts.iter();
    let errors = stmts.filter_map(|&stmt| {
        let Stmt::Value {
            kind: kind @ (ValueKind::Const | ValueKind::UrlMut),
            local,
            ..
        } = body.stmts[stmt]
        else {
            return None;
        };
        let (way, ty) = reads.way_from(local)?;
        let steps: Vec<Link> = way.iter().rev().map(|node| step(node, code_of)).collect();
        let (read, call) = (steps.first()?.at.clone(), steps.last()?.at.clone());
        let name = body.locals[local].name.clone();
        let called = Arg::Quote(call.clone());
        let message: Message = if kind == ValueKind::UrlMut {
            T032::UrlDefault { name, read: called }.into()
        } else {
            let line = format!("{} {name}", print_ty(ty));
            let read = Arg::Quote(read);
            T032::GoesStaleByACall {
                name,
                called,
                read,
                line,
            }
            .into()
        };
        Some(Diagnostic::new(message, call).with_chain(steps))
    });
    errors.collect()
}

/// What the bodies of a component read.
struct Reads<'a> {
    graph: &'a ItemGraph,
    /// The nodes of what can change while the component is there, and those that stand for them in the functions inside.
    changing: HashSet<NodeId>,
}

impl<'a> Reads<'a> {
    fn of(body: &Body, graph: &'a ItemGraph) -> Self {
        let mut changing = HashSet::new();
        // Each body stands behind the one around it, which hands it what it reads from there.
        for graph in &graph.bodies {
            let node = |index| NodeId {
                body: graph.id.clone(),
                index,
            };
            if graph.id.place == BodyPlace::Root {
                let nodes = (0..).zip(&graph.nodes);
                let own = nodes.filter(|(_, node)| {
                    matches!(node.origin, Origin::Local(it) if can_change(&graph.id.item, body, it))
                });
                changing.extend(own.map(|(index, _)| node(index)));
            }
            for link in &graph.links {
                if let LinkEnd::Inner(there) = &link.to
                    && changing.contains(&node(link.from))
                {
                    changing.insert(there.clone());
                }
            }
        }
        Self { graph, changing }
    }

    /// The way to something that can change from a call of one of the component's functions, which the first value of the
    /// plain value `local` makes, and the type of that value. `None` for an action or a form: each of its runs gets what
    /// it needs then.
    fn way_from(&self, local: LocalId) -> Option<(Vec<NodeId>, &'a Ty)> {
        let block = self.graph.bodies.first()?;
        let mut nodes = (0..).zip(&block.nodes);
        let (value, node) = nodes.find(|(_, node)| node.origin == Origin::Local(local))?;
        let ty = node.ty.as_ref()?;
        if is_std_named(ty, "Action") || is_std_named(ty, "Form") {
            return None;
        }
        let mut calls = self.calls_for(block, value)?.into_iter();
        let mut way = calls.find_map(|index| {
            let call = NodeId {
                body: block.id.clone(),
                index,
            };
            first_way(&call, |node| {
                let is_read = self.changing.contains(node) && self.is_read(node);
                (!is_read).then(|| self.behind(node).into_iter())
            })
        })?;
        // A function of the library reads nothing by itself: in `names.filter((string n) => fits(n))` it's `fits(n)`.
        let own = way.iter().position(|node| self.callee(node).is_some())?;
        Some((way.split_off(own), ty))
    }

    /// The calls that the node `value` of `block` is made from, in written order. `None` where it reads what can change
    /// by itself.
    fn calls_for(&self, block: &BodyGraph, value: u32) -> Option<BTreeSet<u32>> {
        let mut calls = BTreeSet::new();
        let mut seen = HashSet::from([value]);
        let mut left = vec![value];
        while let Some(at) = left.pop() {
            for link in block.links.iter().filter(|it| it.to == LinkEnd::Node(at)) {
                let from = NodeId {
                    body: block.id.clone(),
                    index: link.from,
                };
                if self.changing.contains(&from) {
                    return None;
                }
                let node = &block.nodes[link.from as usize];
                // What another declaration holds has been checked there.
                if !matches!(node.origin, Origin::Local(_)) && seen.insert(link.from) {
                    left.push(link.from);
                    calls.extend(matches!(node.kind, NodeKind::Call(_)).then_some(link.from));
                }
            }
        }
        Some(calls)
    }

    /// Whether the body of `node` uses its value itself, and not only a lambda in there, which may run later.
    fn is_read(&self, node: &NodeId) -> bool {
        let Some(body) = self.body(node.body.place) else {
            return false;
        };
        let mut links = body.links.iter().filter(|link| link.from == node.index);
        links.any(|link| match link.to {
            LinkEnd::Node(to) => function(body, to).is_none(),
            LinkEnd::Outer(_) | LinkEnd::Inner(_) | LinkEnd::Body(_) => false,
        })
    }

    /// What the functions read and call that run when `node` does: the one that it calls, and those that it gives to a
    /// function of the library which has run them by the time it gives its value, as `filter` has.
    fn behind(&self, node: &NodeId) -> Vec<NodeId> {
        let Some(body) = self.body(node.body.place) else {
            return Vec::new();
        };
        let call = &body.nodes[node.index as usize];
        let is_of_library = matches!(
            call.kind,
            NodeKind::Call(Callee::Api(_) | Callee::BuiltIn(_))
        );
        let functions = if let Some(function) = self.callee(node) {
            vec![function]
        } else if is_of_library && call.ty.as_ref().is_some_and(is_plain_data) {
            let to_it = LinkEnd::Node(node.index);
            let given = body.links.iter().filter(|link| link.to == to_it);
            given.filter_map(|link| function(body, link.from)).collect()
        } else {
            Vec::new()
        };
        let bodies = functions.into_iter();
        let bodies = bodies.filter_map(|it| self.body(BodyPlace::Function(it)));
        let nodes = bodies.flat_map(|body| {
            let nodes = (0..body.nodes.len() as u32).map(|index| NodeId {
                body: body.id.clone(),
                index,
            });
            nodes.collect::<Vec<_>>()
        });
        nodes.collect()
    }

    /// The function of the component that `node` calls.
    fn callee(&self, node: &NodeId) -> Option<InnerBodyId> {
        let body = self.body(node.body.place)?;
        if let NodeKind::Call(Callee::Inner(function)) = body.nodes[node.index as usize].kind {
            Some(function)
        } else {
            None
        }
    }

    fn body(&self, place: BodyPlace) -> Option<&'a BodyGraph> {
        self.graph.bodies.iter().find(|body| body.id.place == place)
    }
}

/// The function that the node `index` of `body` holds.
fn function(body: &BodyGraph, index: u32) -> Option<InnerBodyId> {
    if let NodeKind::Value(ValueNode::Function(function)) = body.nodes[index as usize].kind {
        Some(function)
    } else {
        None
    }
}

/// Whether a value of `ty` can't have kept a function that was given to whoever made it.
fn is_plain_data(ty: &Ty) -> bool {
    !ty.is_live() && !matches!(ty, Ty::Fn(_))
}

/// Whether the value `local`, which `item` declares straight in its body, can change while that's there: state, a
/// `derived`, a `source` or a prop. A page's parameters can't, since another address makes another page.
fn can_change(item: &ItemKey, body: &Body, local: LocalId) -> bool {
    let is_prop = item.kind == ItemKind::Component && body.params.contains(&local);
    let origin = &body.locals[local].origin;
    is_prop || matches!(origin, LocalOrigin::Value(kind) if *kind != ValueKind::Const)
}
