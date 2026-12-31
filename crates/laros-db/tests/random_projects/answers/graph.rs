//! What the graph knows of a project. None of it holds a position, so an edit that only moves code leaves it alone.

use std::sync::Arc;

use laros_base::ItemKey;
use laros_db::graph::body::body_graph;
use laros_db::graph::calls::{call_groups, callees};
use laros_db::graph::facts::body_facts;
use laros_db::graph::routes::{link_sites, route_table};
use laros_db::graph::skeleton::skeleton_shape;
use laros_db::graph::summary::summary;
use laros_db::{ItemId, LarosDb};
use laros_graph::body_graph::ItemGraph;
use laros_graph::calls::CallGroups;
use laros_graph::links::LinkSite;
use laros_graph::routes::RouteTable;
use laros_graph::skeleton::SkeletonShape;
use laros_graph::summary::{Solved, Summary};

use super::Finder;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GraphOfDeclaration {
    nodes: Arc<ItemGraph>,
    facts: Arc<Solved>,
    summary: Arc<Summary>,
    callees: Arc<[ItemKey]>,
    skeleton: Option<Arc<SkeletonShape>>,
    links: Arc<[LinkSite]>,
}

impl GraphOfDeclaration {
    pub(super) fn of(db: &LarosDb, item: ItemId<'_>) -> Self {
        Self {
            nodes: body_graph(db, item),
            facts: body_facts(db, item),
            summary: summary(db, item),
            callees: callees(db, item),
            skeleton: skeleton_shape(db, item),
            links: link_sites(db, item),
        }
    }

    pub(super) fn compare(&self, other: &Self, whose: &str, finder: &mut Finder) {
        finder.compare("a body's graph", whose, &self.nodes, &other.nodes);
        finder.compare("the facts of a body", whose, &self.facts, &other.facts);
        finder.compare("a summary", whose, &self.summary, &other.summary);
        finder.compare("who is called", whose, &self.callees, &other.callees);
        finder.compare("a skeleton", whose, &self.skeleton, &other.skeleton);
        finder.compare("the links", whose, &self.links, &other.links);
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct GraphOfProject {
    routes: Arc<RouteTable>,
    rings: Arc<CallGroups>,
}

impl GraphOfProject {
    pub(super) fn of(db: &LarosDb) -> Self {
        Self {
            routes: route_table(db),
            rings: call_groups(db),
        }
    }

    pub(super) fn compare(&self, other: &Self, finder: &mut Finder) {
        finder.compare("the routes", "", &self.routes, &other.routes);
        finder.compare("the rings of calls", "", &self.rings, &other.rings);
    }
}
