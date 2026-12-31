//! What stands on a route, put together from the skeletons of its bodies.

use std::sync::Arc;

use laros_base::ItemKey;
use laros_graph::placed::{RouteGraph, place};

use crate::Db;
use crate::inputs::ItemId;

use super::routes::{RouteId, route_entry};
use super::skeleton::skeleton_shape;

/// Every body and every part that's shown on `route`. `None` if there's no such route any more.
///
/// It reads the skeletons without what their parts depend on, so a new handler or another value in a component places
/// nothing again.
#[salsa::tracked(returns(clone))]
pub fn route_graph<'db>(db: &'db dyn Db, route: RouteId<'db>) -> Option<Arc<RouteGraph>> {
    let route = route_entry(db, route)?;
    let shape_of = |item: &ItemKey| skeleton_shape(db, ItemId::new(db, item.clone()));
    Some(Arc::new(place(&route, &shape_of)))
}
