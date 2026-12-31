//! What the graph knows of each node of a body, and what's wrong with it.

use std::sync::Arc;

use laros_base::ItemKey;
use laros_diagnostics::Diagnostic;
use laros_graph::body_graph::{BodyId, Node};
use laros_graph::facts::{CodeOf, GraphError, context_errors, facts_of, told};
use laros_graph::summary::{Solved, solve};

use crate::Db;
use crate::inputs::{ItemId, SourceFile};
use crate::queries::diagnostics::{front_end_diagnostics, written_wrong};
use crate::queries::hir::{body, file_items};
use crate::queries::types::DbDecl;

use super::body::body_graph;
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
        let seeds = facts_of(&decls, &graph);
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
    here.flat_map(|(body, facts)| context_errors(body, &facts.nodes))
        .collect()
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
    let mut out = Vec::new();
    for item in file_items(db, file).all_items() {
        if wrong.contains(&item.key) {
            continue;
        }
        let graph = body_graph(db, ItemId::new(db, item.key.clone()));
        for body in &graph.bodies {
            let errors = graph_errors(db, GraphScope::new(db, body.id.clone()));
            let errors = errors.iter();
            out.extend(errors.map(|error| told(&DbDecl { db }, &code_of, error)));
        }
    }
    out.into()
}
