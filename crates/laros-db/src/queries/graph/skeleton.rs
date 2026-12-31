//! What a route needs to know of a body to place it.

use std::sync::Arc;

use laros_graph::skeleton::{SkeletonShape, shape_of};

use crate::Db;
use crate::inputs::ItemId;
use crate::queries::hir::body;
use crate::queries::types::signature;

use super::body::body_graph;

/// The parts of `item`, and what each step of their ids is called. `None` for a declaration that shows nothing.
///
/// Firewall: it comes out equal as long as no part comes, goes or gets another name. A new value, another line in a
/// handler or a reworded text changes nothing in it.
#[salsa::tracked(returns(clone))]
pub fn skeleton_shape<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Option<Arc<SkeletonShape>> {
    let shape = shape_of(
        item.key(db),
        &signature(db, item),
        &body(db, item),
        &body_graph(db, item),
    );
    shape.map(Arc::new)
}
