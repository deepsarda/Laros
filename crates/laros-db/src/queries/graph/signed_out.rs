//! What an item does while nobody is signed in.

use laros_graph::body_graph::TypedBody;
use laros_graph::signed_out::{GuestRun, guest_run};

use crate::Db;
use crate::inputs::ItemId;
use crate::queries::hir::{body, body_resolution};
use crate::queries::types::{DbDecl, infer};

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
