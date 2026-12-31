//! Providers that learn who is signed in without saying so (Language specification → Effects and contexts → Provided
//! values, rules 2 and 3; The graph → Facts → Knows).

use laros_diagnostics::Diagnostic;
use laros_diagnostics::messages::A003;
use laros_hir::Item;
use laros_types::DeclDb;
use laros_types::decl::{clause_with, is_marked};

use crate::body_graph::{Callee, ItemGraph, NodeKind, Origin};
use crate::facts::{Elem, Knowing, def_of};
use crate::summary::Solved;

use super::providers::{NeedOfACall, at_call, calls, name_of};

/// The errors of the calls by which the `@provides` function `item` learns who is signed in, and none of its clauses says
/// so. A call that's in `needs` has its error already.
#[must_use]
pub fn known_through_calls(
    db: &dyn DeclDb,
    item: &Item,
    graph: &ItemGraph,
    solved: &Solved,
    needs: &[NeedOfACall],
) -> Vec<Diagnostic> {
    let signed_in = db.signed_in();
    let identity = signed_in.identity.as_ref().and_then(def_of);
    let mut errors = Vec::new();
    for (body, facts) in graph.bodies.iter().zip(&solved.bodies) {
        for (node, facts) in body.nodes.iter().zip(&facts.nodes) {
            let (NodeKind::Call(Callee::Item(callee)), Origin::Expr(call)) =
                (&node.kind, node.origin)
            else {
                continue;
            };
            let learned = facts.knows.iter().filter_map(|(knowing, _)| {
                let is_new = solved.written.knows.via_unknown(knowing).is_none();
                if let Elem::Own(Knowing::Identity(value)) = knowing {
                    is_new.then_some(value)
                } else {
                    None
                }
            });
            // The one of `@identity` lets the most people in.
            let value = learned.min_by_key(|value| identity != Some(*value));
            if let Some(value) = value.filter(|_| !needs.iter().any(|need| need.call == call)) {
                let signature = db.signature_body(&item.key);
                let value = value.name();
                let error = A003::Provider {
                    function: name_of(&item.key),
                    callee: name_of(callee),
                    requires: clause_with(&signature, "requires", value),
                    uses: clause_with(&signature, "uses", &format!("{value}?")),
                    value,
                };
                errors.push(at_call(&item.key, call, error.into()));
            }
        }
    }
    errors
}

/// The errors of the calls in the `@identity` function `item` of a function that names a provided value.
#[must_use]
pub fn clauses_behind_identity(db: &dyn DeclDb, item: &Item, graph: &ItemGraph) -> Vec<Diagnostic> {
    // First, so that no other declaration depends on who is signed in.
    if !is_marked(item, "identity") {
        return Vec::new();
    }
    let signed_in = db.signed_in();
    let Some(viewer) = signed_in.identity.as_ref().and_then(def_of) else {
        return Vec::new();
    };
    let errors = calls(graph).filter_map(|(call, callee)| {
        let signature = db.signature(callee);
        let (requires, uses) = signature.requires_and_uses();
        let error = A003::Identity {
            function: name_of(&item.key),
            callee: name_of(callee),
            value: requires.iter().chain(uses).find_map(def_of)?.name(),
            viewer: viewer.name(),
        };
        Some(at_call(&item.key, call, error.into()))
    });
    errors.collect()
}
