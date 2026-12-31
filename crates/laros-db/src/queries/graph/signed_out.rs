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
use super::calls::{from_ring, of_ring};

/// What `item` gives while nobody is signed in.
///
/// Firewall: it comes out equal after an edit in the block that changes nothing about that, so no caller is looked at
/// again.
#[salsa::tracked(returns(clone))]
pub fn signed_out<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<SignedOut> {
    let view_of = |called: &ItemKey| signed_out(db, ItemId::new(db, called.clone()));
    laros_base::maybe_grow(|| {
        let known = from_ring(db, item, signed_out_of_ring);
        known.unwrap_or_else(|| signed_out_with(db, item, &view_of))
    })
}

/// What each declaration in the ring of `first` gives then. The first personal data that's found in one stays: two that
/// give what the other one gives could otherwise swap their finds for ever.
#[salsa::tracked(returns(clone))]
fn signed_out_of_ring<'db>(db: &'db dyn Db, first: ItemId<'db>) -> Arc<[Arc<SignedOut>]> {
    of_ring(db, first, signed_out, |db, item, view_of| {
        let last = view_of(item.key(db));
        if last.gives_pii.is_some() {
            return last;
        }
        signed_out_with(db, item, view_of)
    })
}

/// Works it out for `item`, with `view_of` for what it calls.
fn signed_out_with(
    db: &dyn Db,
    item: ItemId<'_>,
    view_of: &dyn Fn(&ItemKey) -> Arc<SignedOut>,
) -> Arc<SignedOut> {
    let of = TypedBody {
        body: &body(db, item),
        names: &body_resolution(db, item),
        types: &infer(db, item).block,
    };
    let (decls, graph) = (DbDecl { db }, body_graph(db, item));
    let given = graph::signed_out(&decls, item.key(db), of, &graph, view_of);
    Arc::new(given)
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
