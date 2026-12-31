//! The checks that look at one declaration as a whole.

use std::sync::Arc;

use laros_base::ItemKey;
use laros_diagnostics::Diagnostic;
use laros_graph::checks::{broken_promises, idle_calls, nothing_to_pass_on};
use laros_graph::facts::told;
use laros_graph::stale::gone_stale;

use crate::Db;
use crate::inputs::ItemId;
use crate::queries::hir::{self, body};
use crate::queries::types::{DbDecl, infer};

use super::body::body_graph;
use super::facts::{body_facts, code_of, known};
use super::providers::uncovered_calls;
use super::signed_out::given_to_everyone;
use super::slots::page_diagnostics;

/// What `item` has wrong as a whole. A new check of this kind gets a line in here.
///
/// Firewall: some of the checks read the body, so this runs again after each edit in there. An error names its place
/// without a position, so what comes out is equal unless an error came, went or changed, and the file's other
/// declarations aren't asked again.
#[salsa::tracked(returns(clone))]
pub fn checks_of<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<[Diagnostic]> {
    let Some(declared) = hir::item(db, item) else {
        return Arc::default();
    };
    let key = item.key(db);
    let code_of = |item: &ItemKey| code_of(db, item);
    let known_of = |item: &ItemKey| known(db, item);
    let mut out = Vec::new();
    out.extend(given_to_everyone(db, &declared));
    out.extend(gone_stale(key, &code_of));
    out.extend(broken_promises(&DbDecl { db }, key, &code_of, &known_of));
    let types = &infer(db, item).block;
    let body = body(db, item);
    let idle = nothing_to_pass_on(types, &body, &known_of(key));
    let idle = idle.iter();
    out.extend(idle.map(|it| told(&DbDecl { db }, &code_of, it, &[])));
    let (graph, facts) = (body_graph(db, item), body_facts(db, item));
    out.extend(idle_calls(&graph, &facts, &body, types));
    out.extend(uncovered_calls(db, item).iter().cloned());
    out.extend(page_diagnostics(db, key));
    out.into()
}
