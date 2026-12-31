//! Calls that need a provided value which may be missing (Language specification → Effects and contexts → requires,
//! rule 3; The graph → Facts → Needs).

use std::collections::BTreeSet;

use laros_base::{ItemKey, Name};
use laros_diagnostics::messages::A001;
use laros_diagnostics::{Anchor, BodyNode, BodyPart, BodyRef, Diagnostic, Link, Message};
use laros_hir::{ExprId, Item};
use laros_types::decl::{Runs, clause_with, is_marked, may_use};
use laros_types::{DeclDb, ItemSignatureKind, Ty, TypeDefId};

use crate::body_graph::{BodyGraph, Callee, Node, NodeId, NodeKind, Origin, TypedBody};
use crate::chain::{HandsOn, Known, an_op, way_to};
use crate::facts::{Clauses, Elem, Facts, Need, Op, come_with, def_of, step};
use crate::signed_out::{GuestRun, run_without};
use crate::summary::hands_on_needs;

use super::App;
use super::doing::for_sure;

/// A call in server code of a function that turns away whoever has none of the `values`, or that calls such ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeedOfACall {
    pub(super) node: NodeId,
    call: ExprId,
    /// Those that nothing makes sure of. The first one is what an error names.
    values: Vec<TypeDefId>,
}

/// The calls in the function `item` that need something which its own `requires` doesn't make sure of.
#[must_use]
pub fn needs_of_calls(app: &App<'_>, item: &Item) -> Vec<NeedOfACall> {
    if !is_server_code(app.db, item) {
        return Vec::new();
    }
    let signature = app.db.signature(&item.key);
    let there = come_with(app.db, signature.requires_and_uses().0, Clauses::Requires);
    let known = (app.known)(&item.key);
    let needs = calls(&known).filter_map(|call| {
        let values = for_sure(&call.facts.needs).filter_map(|need| {
            if let Need::Provider(value) = need {
                (!there.contains(value)).then(|| value.clone())
            } else {
                None
            }
        });
        let mut values: Vec<TypeDefId> = values.collect();
        if values.len() > 1 {
            // Those of the called function itself come first, as its clause has them.
            let callee = app.db.signature(call.callee);
            let requires = callee.requires_and_uses().0;
            values.sort_by_key(|value| {
                let mut named = requires.iter().map(def_of);
                named.position(|it| it == Some(value)).unwrap_or(usize::MAX)
            });
        }
        (!values.is_empty()).then_some(NeedOfACall {
            values,
            call: call.expr,
            node: call.node,
        })
    });
    needs.collect()
}

/// Takes out of the `needs` of `item`, whose block is `of`, each value that a test around the call makes sure of.
pub fn leave_out_tested(
    app: &App<'_>,
    item: &Item,
    of: TypedBody<'_>,
    needs: &mut Vec<NeedOfACall>,
) {
    let signature = app.db.signature(&item.key);
    let (_, uses) = signature.requires_and_uses();
    let may_be_missing = uses.iter().filter(|ty| matches!(ty, Ty::Nullable(_)));
    let tests: Vec<(BTreeSet<TypeDefId>, GuestRun)> = may_be_missing
        .filter_map(|ty| {
            let value = def_of(ty)?.as_item()?;
            Some((
                come_with(app.db, [ty], Clauses::Requires),
                run_without(of, value),
            ))
        })
        .collect();
    for need in &mut *needs {
        for (there, run) in &tests {
            if !run.can_run(Origin::Expr(need.call)) {
                need.values.retain(|value| !there.contains(value));
            }
        }
    }
    needs.retain(|need| !need.values.is_empty());
}

/// The errors of the `needs` of `item` that are left: one for each call.
#[must_use]
pub fn uncovered(app: &App<'_>, item: &Item, needs: &[NeedOfACall]) -> Vec<Diagnostic> {
    let signature = app.db.signature(&item.key);
    let (_, uses) = signature.requires_and_uses();
    let errors = needs.iter().filter_map(|need| {
        let value = need.values.first()?;
        let needed = Elem::Own(Need::Provider(value.clone()));
        let hands_on = |body: &BodyGraph, node: &Node, facts: &Facts| {
            let is_needed = facts.needs.via_unknown(&needed) == Some(false);
            is_needed && hands_on_needs(body.regions[node.region as usize])
        };
        let (callee, way) = end_of(app, &need.node, &hands_on);
        let error = message(app.db, item, uses, callee, value.name());
        Some(at_call(&item.key, need.call, error).with_chain(way))
    });
    errors.collect()
}

/// The errors of the calls in the `@schedule` function `item` that count by the address of whoever sent a request.
#[must_use]
pub fn limits_without_an_address(app: &App<'_>, item: &Item) -> Vec<Diagnostic> {
    if !is_marked(item, "schedule") {
        return Vec::new();
    }
    let counts = |op: &Op| *op == Op::CountsByAddress;
    let known = (app.known)(&item.key);
    let limited = calls(&known).filter(|call| for_sure(&call.facts.does.ops).any(counts));
    let errors = limited.map(|call| {
        let (callee, way) = end_of(app, &call.node, &an_op(counts));
        let function = name_of(&item.key);
        let error = A001::Limit { function, callee };
        at_call(&item.key, call.expr, error.into()).with_chain(way)
    });
    errors.collect()
}

/// The name of the function that the calls from `call` on end in, as long as they `hands_on` what an error is about. And
/// a line for each of them, the last one first, if `call` isn't the only one.
fn end_of(app: &App<'_>, call: &NodeId, hands_on: HandsOn<'_>) -> (Name, Vec<Link>) {
    let way = way_to(app.db, app.known, call, hands_on);
    let end = way.last().unwrap_or(call);
    let known = (app.known)(&end.body.item);
    let mut calls = calls(&known);
    let called = calls.find(|call| call.node == *end);
    let lines = way.iter().rev().filter(|_| way.len() > 1);
    let lines = lines.map(|node| step(node, app.code_of)).collect();
    (
        called.map_or_else(Name::missing, |it| name_of(it.callee)),
        lines,
    )
}

fn message(db: &dyn DeclDb, item: &Item, uses: &[Ty], callee: Name, value: &str) -> Message {
    let function = name_of(&item.key);
    if is_marked(item, "schedule") {
        return A001::Schedule {
            function,
            callee,
            value,
        }
        .into();
    }
    if !may_use(item) {
        return A001::Helper {
            function,
            callee,
            value,
        }
        .into();
    }
    if uses
        .iter()
        .any(|ty| def_of(ty).is_some_and(|it| it.name() == value))
    {
        return A001::Maybe { callee, value }.into();
    }
    let signature = db.signature_body(&item.key);
    let requires = clause_with(&signature, "requires", value);
    let uses = clause_with(&signature, "uses", &format!("{value}?"));
    if is_marked(item, "public") {
        return A001::Public {
            function,
            callee,
            value,
            requires,
            uses,
        }
        .into();
    }
    A001::Function {
        function,
        callee,
        value,
        requires,
        uses,
    }
    .into()
}

/// Whether `item` is a function that only a server runs. The `@identity` provider may call none that reads a provided
/// value at all, which is an error of its own.
fn is_server_code(db: &dyn DeclDb, item: &Item) -> bool {
    let signature = db.signature(&item.key);
    let is_server = matches!(
        &signature.kind,
        ItemSignatureKind::Function(function)
            if matches!(function.runs, Runs::Exposed | Runs::Server)
    );
    is_server && !is_marked(item, "identity")
}

/// A call of one of the project's own functions, with what's known of it.
pub(super) struct Call<'a> {
    pub(super) node: NodeId,
    pub(super) expr: ExprId,
    pub(super) callee: &'a ItemKey,
    pub(super) facts: &'a Facts,
}

/// The calls in all bodies of an item.
pub(super) fn calls(known: &Known) -> impl Iterator<Item = Call<'_>> {
    let bodies = known.graph.bodies.iter().zip(&known.facts.bodies);
    bodies.flat_map(|(body, facts)| {
        let nodes = (0..).zip(&body.nodes).zip(&facts.nodes);
        nodes.filter_map(|((index, node), facts)| {
            let (NodeKind::Call(Callee::Item(callee)), Origin::Expr(expr)) =
                (&node.kind, node.origin)
            else {
                return None;
            };
            Some(Call {
                node: NodeId {
                    body: body.id.clone(),
                    index,
                },
                expr,
                callee,
                facts,
            })
        })
    })
}

pub(super) fn at_call(item: &ItemKey, call: ExprId, error: Message) -> Diagnostic {
    let body = BodyRef {
        item: item.clone(),
        part: BodyPart::Block,
    };
    let node = BodyNode::Expr(call.into_raw());
    Diagnostic::new(error, Anchor::Body { body, node })
}

pub(super) fn name_of(item: &ItemKey) -> Name {
    item.name.ident().cloned().unwrap_or_else(Name::missing)
}
