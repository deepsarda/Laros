//! What a function needs of whoever calls it, or learns about them, and doesn't say.

use std::sync::Arc;

use laros_diagnostics::Diagnostic;
use laros_graph::body_graph::TypedBody;
use laros_graph::checks::{
    clauses_behind_identity, known_through_calls, limits_without_an_address, needs_of_calls,
    uncovered,
};
use laros_graph::facts;
use laros_types::DeclDb;
use laros_types::decl::is_marked;

use crate::Db;
use crate::inputs::ItemId;
use crate::queries::hir::{body, body_resolution};
use crate::queries::types::{DbDecl, infer};

use super::body::body_graph;
use super::facts::body_facts;

/// The errors of the calls in `item` that its clauses don't cover: one that only works for some people, or with an
/// address, where `item` also runs without, and one that tells a provider who is signed in.
///
/// Firewall: it reads the block only where a call needs something that the clauses of `item` leave open.
#[salsa::tracked(returns(clone))]
pub fn uncovered_calls<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<[Diagnostic]> {
    let decls = DbDecl { db };
    let Some(declared) = decls.item(item.key(db)) else {
        return Arc::default();
    };
    let graph = body_graph(db, item);
    let mut errors = limits_without_an_address(&decls, &declared, &graph);
    let needs = needs_of_calls(&decls, &declared, &graph);
    if !needs.is_empty() {
        let (block, names, types) = (body(db, item), body_resolution(db, item), infer(db, item));
        let of = TypedBody {
            body: &block,
            names: &names,
            types: &types.block,
        };
        errors.extend(uncovered(&decls, &declared, of, &needs));
    }
    if is_marked(&declared, "provides") {
        let facts = body_facts(db, item);
        errors.extend(known_through_calls(
            &decls, &declared, &graph, &facts, &needs,
        ));
    }
    errors.extend(clauses_behind_identity(&decls, &declared, &graph));
    errors.into()
}

/// Whether the provider `item` reads a cookie itself.
///
/// Firewall: whoever names its value in a clause is worked out again only once this changes.
#[salsa::tracked(returns(copy))]
pub fn reads_a_cookie<'db>(db: &'db dyn Db, item: ItemId<'db>) -> bool {
    facts::reads_a_cookie(&body_graph(db, item))
}
