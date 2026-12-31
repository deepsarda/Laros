//! What the graph knows of each node of a body, and what's wrong with it.

use std::sync::Arc;

use laros_base::ItemKey;
use laros_diagnostics::Diagnostic;
use laros_graph::body_graph::{BodyId, Node, NodeId};
use laros_graph::chain::{Known, an_op, way_to};
use laros_graph::checks::broken_promises;
use laros_graph::facts::{CodeOf, GraphCase, GraphError, Op, context_errors, facts_of, told};
use laros_graph::stale::gone_stale;
use laros_graph::summary::{Solved, solve};

use crate::Db;
use crate::inputs::{ItemId, SourceFile};
use crate::queries::diagnostics::{front_end_diagnostics, written_wrong};
use crate::queries::hir::{body, file_items};
use crate::queries::types::DbDecl;

use super::body::body_graph;
use super::providers::{reads_a_cookie, uncovered_calls};
use super::signed_out::given_to_everyone;
use super::summary::summary;

/// What's checked by itself: one body of a declaration.
#[salsa::interned(debug)]
pub struct GraphScope<'db> {
    #[returns(ref)]
    pub body: BodyId,
}

/// The facts of each node in the bodies of `item`, and of each body as a whole.
#[salsa::tracked(returns(clone), cycle_initial = no_facts_yet)]
pub fn body_facts<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<Solved> {
    laros_base::maybe_grow(|| {
        let (decls, graph) = (DbDecl { db }, body_graph(db, item));
        let summary_of = |_: &Node, called: &ItemKey| summary(db, ItemId::new(db, called.clone()));
        let reads_a_cookie = |item: &ItemKey| reads_a_cookie(db, ItemId::new(db, item.clone()));
        let seeds = facts_of(&decls, &graph, &reads_a_cookie);
        Arc::new(solve(&decls, &graph, seeds, &summary_of))
    })
}

fn no_facts_yet<'db>(
    _db: &'db dyn Db,
    _id: salsa::Id,
    _last: Option<&Arc<Solved>>,
    _item: ItemId<'db>,
) -> Arc<Solved> {
    Arc::default()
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
    let errors = here.flat_map(|(body, facts)| context_errors(body, &facts.nodes));
    let errors = errors.map(|error| {
        let from = way_of(db, &error).pop().unwrap_or(error.from);
        GraphError { from, ..error }
    });
    errors.collect()
}

/// The way from what `error` refuses to the code that does it, through each function between them.
fn way_of(db: &dyn Db, error: &GraphError) -> Vec<NodeId> {
    let GraphCase::Context { op, .. } = error.case;
    let refuses = an_op(|it| *it == Op::InContext(op));
    way_to(
        &DbDecl { db },
        &|item| known(db, item),
        &error.refused_at,
        &refuses,
    )
}

fn known(db: &dyn Db, item: &ItemKey) -> Known {
    let item = ItemId::new(db, item.clone());
    let (graph, facts) = (body_graph(db, item), body_facts(db, item));
    Known { graph, facts }
}

/// What the graphs of the declarations in `file` have wrong, in their order. As the types, they wait until a
/// declaration is written right.
#[salsa::tracked(returns(clone))]
pub fn graph_diagnostics_for(db: &dyn Db, file: SourceFile) -> Arc<[Diagnostic]> {
    let wrong = written_wrong(db, file, &front_end_diagnostics(db, file));
    let code_of = |item: &ItemKey| {
        let item = ItemId::new(db, item.clone());
        let (body, graph) = (body(db, item), body_graph(db, item));
        CodeOf { body, graph }
    };
    let known_of = |item: &ItemKey| known(db, item);
    let mut out = Vec::new();
    for item in file_items(db, file).all_items() {
        if wrong.contains(&item.key) {
            continue;
        }
        let graph = body_graph(db, ItemId::new(db, item.key.clone()));
        for body in &graph.bodies {
            let errors = graph_errors(db, GraphScope::new(db, body.id.clone()));
            let errors = errors.iter();
            out.extend(errors.map(|it| told(&DbDecl { db }, &code_of, it, &way_of(db, it))));
        }
        out.extend(given_to_everyone(db, item));
        out.extend(gone_stale(&item.key, &code_of));
        out.extend(broken_promises(
            &DbDecl { db },
            &item.key,
            &code_of,
            &known_of,
        ));
        let at = ItemId::new(db, item.key.clone());
        out.extend(uncovered_calls(db, at).iter().cloned());
    }
    out.into()
}
