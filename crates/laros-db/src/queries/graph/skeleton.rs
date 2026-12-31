//! What a route needs to know of a body to place it.

use std::sync::Arc;

use laros_base::ItemKey;
use laros_graph::body_graph::Node;
use laros_graph::facts::facts_of;
use laros_graph::skeleton::{PartSkeleton, SkeletonShape, shape_of, skeleton_of};
use laros_graph::summary::own;

use crate::Db;
use crate::inputs::ItemId;
use crate::queries::hir::{body, body_resolution};
use crate::queries::types::{DbDecl, infer, signature};

use super::body::body_graph;
use super::providers::reads_a_cookie;
use super::summary::summary;

/// The parts of `item`, and what each step of their ids is called. `None` for a declaration that shows nothing.
///
/// Firewall: it comes out equal as long as no part comes, goes or gets another name. A new value, another line in a
/// handler or a reworded text changes nothing in it.
#[salsa::tracked(returns(clone))]
pub fn skeleton_shape<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Option<Arc<SkeletonShape>> {
    let shape = shape_of(
        item.key(db),
        &signature(db, item),
        (&body(db, item), &body_resolution(db, item)),
        &body_graph(db, item),
    );
    shape.map(Arc::new)
}

/// What each part of `item` depends on, with a hole for all that only a route knows, what makes it ship by itself, and the
/// reads that it starts. `None` for a declaration that shows nothing.
///
/// Firewall: a value that comes from nowhere new, or a reworded text, leaves it equal.
#[salsa::tracked(returns(clone))]
pub fn part_skeleton<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Option<Arc<PartSkeleton>> {
    let shape = skeleton_shape(db, item)?;
    let (decls, graph) = (DbDecl { db }, body_graph(db, item));
    let summary_of = |_: &Node, called: &ItemKey| summary(db, ItemId::new(db, called.clone()));
    let reads_a_cookie = |item: &ItemKey| reads_a_cookie(db, ItemId::new(db, item.clone()));
    let seeds = facts_of(&decls, item.key(db), &graph, &reads_a_cookie);
    let own = own(&decls, &graph, seeds, &summary_of);
    let code = (&*body(db, item), &infer(db, item).block);
    let skeleton = skeleton_of(&decls, item.key(db), code, &graph, &own, &shape);
    Some(Arc::new(skeleton))
}
