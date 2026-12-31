//! What a declaration does while nobody is signed in.

use std::sync::Arc;

use laros_base::ItemKey;
use laros_diagnostics::Diagnostic;
use laros_graph::body_graph::TypedBody;
use laros_graph::signed_out::{self as graph, GuestRun, SignedOut, guest_run};
use laros_hir::Item;

use crate::Db;
use crate::inputs::ItemId;
use crate::queries::hir::{body, body_resolution};
use crate::queries::types::{DbDecl, infer};

use super::body::body_graph;

/// What `item` gives while nobody is signed in. Two functions that call each other are worked out together, in rounds
/// that begin with nothing.
///
/// Firewall: it comes out equal after an edit in the block that changes nothing about that, so no caller is looked at
/// again.
#[salsa::tracked(returns(clone), cycle_initial = nothing_yet)]
pub fn signed_out<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<SignedOut> {
    let of = TypedBody {
        body: &body(db, item),
        names: &body_resolution(db, item),
        types: &infer(db, item).block,
    };
    let view_of = |called: &ItemKey| signed_out(db, ItemId::new(db, called.clone()));
    let (decls, graph) = (DbDecl { db }, body_graph(db, item));
    laros_base::maybe_grow(|| {
        Arc::new(graph::signed_out(
            &decls,
            item.key(db),
            of,
            &graph,
            &view_of,
        ))
    })
}

fn nothing_yet<'db>(
    _db: &'db dyn Db,
    _id: salsa::Id,
    _last: Option<&Arc<SignedOut>>,
    _item: ItemId<'db>,
) -> Arc<SignedOut> {
    Arc::default()
}

/// The error of `item`, if it's `@public` and gives personal data to a visitor who isn't signed in.
pub(super) fn given_to_everyone(db: &dyn Db, item: &Item) -> Option<Diagnostic> {
    if !item.attrs.iter().any(|it| it.as_str() == "public") {
        return None;
    }
    let view = signed_out(db, ItemId::new(db, item.key.clone()));
    let given = view.gives_pii.as_ref()?;
    Some(graph::given_to_everyone(&item.key, given))
}

/// Which code of the block of `item` can run then, and what it gives.
#[must_use]
pub fn runs_for_a_guest<'db>(db: &'db dyn Db, item: ItemId<'db>) -> GuestRun {
    let of = TypedBody {
        body: &body(db, item),
        names: &body_resolution(db, item),
        types: &infer(db, item).block,
    };
    guest_run(&DbDecl { db }, item.key(db), of)
}
