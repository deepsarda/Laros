//! What a declaration is for whoever calls it.

use std::sync::Arc;

use laros_graph::summary::Summary;

use crate::Db;
use crate::inputs::ItemId;

use super::facts::body_facts;

/// What the block of `item` reads, does and needs, as its callers see it. Two that call each other are worked out
/// together, in rounds that begin with nothing.
///
/// Firewall: it comes out equal after an edit in the block that changes nothing a caller depends on, so no caller is
/// looked at again.
#[salsa::tracked(returns(clone), cycle_initial = nothing_yet)]
pub fn summary<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<Summary> {
    // Each call of a long chain of functions asks for the next one's summary from in here.
    laros_base::maybe_grow(|| Arc::new(body_facts(db, item).summary()))
}

fn nothing_yet<'db>(
    _db: &'db dyn Db,
    _id: salsa::Id,
    _last: Option<&Arc<Summary>>,
    _item: ItemId<'db>,
) -> Arc<Summary> {
    Arc::default()
}
