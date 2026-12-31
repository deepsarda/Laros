//! What a declaration is for whoever calls it.

use std::sync::Arc;

use laros_graph::summary::Summary;

use crate::Db;
use crate::inputs::ItemId;

use super::calls::{from_ring, of_ring};
use super::facts::{body_facts, facts_with};

/// What the block of `item` reads, does and needs, as its callers see it.
///
/// Firewall: it comes out equal after an edit in the block that changes nothing a caller depends on, so no caller is
/// looked at again.
#[salsa::tracked(returns(clone))]
pub fn summary<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<Summary> {
    // Each call of a long chain of functions asks for the next one's summary from in here.
    laros_base::maybe_grow(|| {
        let known = from_ring(db, item, summaries_of_ring);
        known.unwrap_or_else(|| Arc::new(body_facts(db, item).summary()))
    })
}

/// The summaries of all in the ring of `first`, each of which needs the others'.
#[salsa::tracked(returns(clone))]
fn summaries_of_ring<'db>(db: &'db dyn Db, first: ItemId<'db>) -> Arc<[Arc<Summary>]> {
    of_ring(db, first, summary, |db, item, summary_of| {
        Arc::new(facts_with(db, item, summary_of).summary())
    })
}
