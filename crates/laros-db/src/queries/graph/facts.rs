//! What the graph knows of each node of a body, and what's wrong with it.

use std::sync::Arc;

use laros_base::ItemKey;
use laros_diagnostics::Diagnostic;
use laros_graph::body_graph::{BodyId, Node, NodeId};
use laros_graph::chain::{HandsOn, Known, an_op, needs, way_to};
use laros_graph::checks::{
    passes_a_failure_on, place_errors, unhandled_failures, waits_for_its_calls,
};
use laros_graph::facts::{CodeOf, GraphCase, GraphError, Op, context_errors, facts_of, told};
use laros_graph::summary::{Solved, Summary, solve};

use crate::Db;
use crate::inputs::{ItemId, SourceFile};
use crate::queries::diagnostics::{front_end_diagnostics, written_wrong};
use crate::queries::hir::{body, body_kinds, file_items};
use crate::queries::types::DbDecl;

use super::body::body_graph;
use super::checks::checks_of;
use super::providers::reads_a_cookie;
use super::summary::summary;

/// What's checked by itself: one body of a declaration.
#[salsa::interned(debug)]
pub struct GraphScope<'db> {
    #[returns(ref)]
    pub body: BodyId,
}

/// The facts of each node in the bodies of `item`, and of each body as a whole.
#[salsa::tracked(returns(clone))]
pub fn body_facts<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<Solved> {
    let summary_of = |called: &ItemKey| summary(db, ItemId::new(db, called.clone()));
    laros_base::maybe_grow(|| Arc::new(facts_with(db, item, &summary_of)))
}

/// Works out the facts of `item` with the summaries of what it calls.
pub(super) fn facts_with(
    db: &dyn Db,
    item: ItemId<'_>,
    summary_of: &dyn Fn(&ItemKey) -> Arc<Summary>,
) -> Solved {
    let (decls, graph) = (DbDecl { db }, body_graph(db, item));
    let reads_a_cookie = |item: &ItemKey| reads_a_cookie(db, ItemId::new(db, item.clone()));
    let seeds = facts_of(&decls, &graph, &reads_a_cookie);
    solve(&decls, &graph, seeds, &|_: &Node, called| {
        summary_of(called)
    })
}

/// What the rules of the graph refuse in one body.
///
/// Firewall: it names a node by its number, so it comes out equal as long as the body has the same nodes and does the
/// same.
#[salsa::tracked(returns(clone))]
pub fn graph_errors<'db>(db: &'db dyn Db, at: GraphScope<'db>) -> Arc<[GraphError]> {
    let id = at.body(db);
    let item = ItemId::new(db, id.item.clone());
    let (graph, facts) = (body_graph(db, item), body_facts(db, item));
    let bodies = graph.bodies.iter().zip(&facts.bodies);
    let here = bodies.filter(|(body, _)| body.id == *id);
    let waits = waits_for_its_calls(id.place, &body_kinds(db, item));
    let errors = here.flat_map(|(body, facts)| {
        let mut errors = context_errors(body, &facts.nodes);
        errors.extend(place_errors(body, &facts.nodes));
        if waits {
            errors.extend(unhandled_failures(body, &facts.nodes));
        }
        errors
    });
    let errors = errors.map(|error| {
        let from = way_of(db, &error).pop().unwrap_or(error.from);
        GraphError { from, ..error }
    });
    errors.collect()
}

/// The way from what `error` refuses to the code that does it, through each function between them.
fn way_of(db: &dyn Db, error: &GraphError) -> Vec<NodeId> {
    let known_of = |item: &ItemKey| known(db, item);
    let way =
        |hands_on: HandsOn<'_>| way_to(&DbDecl { db }, &known_of, &error.refused_at, hands_on);
    match &error.case {
        &GraphCase::Context { op, .. } => way(&an_op(|it| *it == Op::InContext(op))),
        GraphCase::WrongPlace(why) => way(&needs(why)),
        GraphCase::Unhandled => way(&passes_a_failure_on),
    }
}

pub(super) fn known(db: &dyn Db, item: &ItemKey) -> Known {
    let item = ItemId::new(db, item.clone());
    let (graph, facts) = (body_graph(db, item), body_facts(db, item));
    Known { graph, facts }
}

/// The words of `item` that an error shows.
pub(super) fn code_of(db: &dyn Db, item: &ItemKey) -> CodeOf {
    let item = ItemId::new(db, item.clone());
    let (body, graph) = (body(db, item), body_graph(db, item));
    CodeOf { body, graph }
}

/// What the graphs of the declarations in `file` have wrong, in their order. As the types, they wait until a
/// declaration is written right. It reads a body only to tell of an error in there.
#[salsa::tracked(returns(clone))]
pub fn graph_diagnostics_for(db: &dyn Db, file: SourceFile) -> Arc<[Diagnostic]> {
    let wrong = written_wrong(db, file, &front_end_diagnostics(db, file));
    let code_of = |item: &ItemKey| code_of(db, item);
    let mut out = Vec::new();
    for item in file_items(db, file).all_items() {
        if wrong.contains(&item.key) {
            continue;
        }
        let id = ItemId::new(db, item.key.clone());
        let graph = body_graph(db, id);
        for body in &graph.bodies {
            let errors = graph_errors(db, GraphScope::new(db, body.id.clone()));
            let errors = errors.iter();
            out.extend(errors.map(|it| told(&DbDecl { db }, &code_of, it, &way_of(db, it))));
        }
        out.extend(checks_of(db, id).iter().cloned());
    }
    out.into()
}
