//! What's worked out for the project's routes and links (Compiler → 14. Keys and the route graph → Routes).

use std::sync::Arc;

use laros_base::{FilePath, ItemKind};
use laros_diagnostics::{BodyPart, Diagnostic};
use laros_graph::body_graph::TypedBody;
use laros_graph::links::{self, LinkSite};
use laros_graph::routes::{Answer, Route, RouteTable};
use laros_hir::{FileKind, ProjectModules, RouteSegment, classify_file_kind};
use laros_parse_back::WrittenMarkup;

use crate::Db;
use crate::inputs::{FolderPathId, ItemId};
use crate::laros_file as laros;
use crate::queries::files::files_in;
use crate::queries::hir::{
    body, body_resolution, laros_file_at, signature_body, signature_resolution,
};
use crate::queries::markup::{DbBodies, errors_in};
use crate::queries::project::config_file;
use crate::queries::types::{DbDecl, infer};

/// The app's routes and all else that answers an address: from the names of the files under `routes/` and `static/`, and
/// of the declarations in a route's file, and from the `redirects` of the config. It never reads a body, so nothing runs
/// again when the text of a page changes.
#[salsa::tracked(returns(clone))]
pub fn route_table(db: &dyn Db) -> Arc<RouteTable> {
    let files = |folder| {
        let folder = FilePath::new(folder).expect("a normalized path");
        files_in(db, FolderPathId::new(db, folder))
    };
    let (mut declared, mut unwritten) = (Vec::new(), Vec::new());
    let mut others: Vec<Answer> = files("static").iter().map(Answer::of_static_file).collect();
    for path in files("routes").iter() {
        let kind = classify_file_kind(path).kind;
        let Some(file) = laros_file_at(db, path).filter(|_| kind.is_route_file()) else {
            continue;
        };
        let tree = laros::file_items(db, file);
        if kind == FileKind::RouteServer {
            others.extend(tree.items.iter().flat_map(Answer::of_function));
            continue;
        }
        // A second one in the file has an error (`F058`).
        let mut items = tree.items.iter();
        let first = items.find(|it| matches!(it.kind(), ItemKind::Page | ItemKind::Layout));
        match first {
            Some(item) => declared.push(item.key.clone()),
            None => unwritten.push(path.clone()),
        }
    }
    if let Some(file) = config_file(db) {
        let config = laros::file_items(db, file);
        let redirects = ProjectModules::redirects(&config).into_iter();
        others.extend(redirects.map(|(address, at)| Answer::of_redirect(address, at)));
    }
    Arc::new(RouteTable::new(&declared, others, &unwritten))
}

/// A route, by its page.
#[salsa::interned(debug)]
pub struct RouteId<'db> {
    pub page: ItemId<'db>,
}

/// One route of [`route_table`]. It comes out equal when another one is new or moves.
#[salsa::tracked(returns(clone))]
pub fn route_entry<'db>(db: &'db dyn Db, route: RouteId<'db>) -> Option<Arc<Route>> {
    let page = route.page(db).key(db);
    let table = route_table(db);
    let entry = table.routes.iter().find(|it| it.page == *page)?;
    Some(Arc::new(entry.clone()))
}

/// The errors of a page, and of each layout around it, that doesn't fit where the layout above shows its `children`.
/// Each stands in the layout that wrote the elements around it.
#[salsa::tracked(returns(clone))]
pub fn layout_fit<'db>(db: &'db dyn Db, route: RouteId<'db>) -> Arc<[Diagnostic]> {
    let Some(route) = route_entry(db, route) else {
        return Arc::default();
    };
    let bodies: Vec<_> = route.layouts.iter().chain([&route.page]).cloned().collect();
    let mut errors = Vec::new();
    for (n, layout) in route.layouts.iter().enumerate() {
        let misfits = laros_parse_back::layout_fit(&bodies[n..], &DbBodies { db });
        let layout = ItemId::new(db, layout.clone());
        errors.extend(errors_in(
            db,
            layout,
            BodyPart::Block,
            &misfits,
            |markup, (shape, it)| WrittenMarkup { shape, ..*markup }.error_between(it),
        ));
    }
    errors.into()
}

/// The links that `item` writes to places in the app, those of its signature first.
#[salsa::tracked(returns(clone))]
pub fn link_sites<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<[LinkSite]> {
    let types = infer(db, item);
    let signature = TypedBody {
        body: &signature_body(db, item),
        names: &signature_resolution(db, item),
        types: &types.signature,
    };
    let block = TypedBody {
        body: &body(db, item),
        names: &body_resolution(db, item),
        types: &types.block,
    };
    let mut sites = links::link_sites(BodyPart::Signature, signature);
    sites.extend(links::link_sites(BodyPart::Block, block));
    sites.extend(links::links_of_config(block.body));
    sites.into()
}

/// The errors of the links that `item` writes. It reads the routes only for a declaration with a link, so a new page
/// types no body again.
#[salsa::tracked(returns(clone))]
pub fn link_checks<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<[Diagnostic]> {
    let sites = link_sites(db, item);
    if sites.is_empty() {
        return Arc::default();
    }
    let target_of = |address: &[RouteSegment]| {
        let config = laros::file_items(db, config_file(db)?);
        let mut items = config.items.iter();
        let block = items.find(|it| it.kind() == ItemKind::Config)?;
        links::target_of_redirect(&body(db, ItemId::new(db, block.key.clone())), address)
    };
    let decls = DbDecl { db };
    links::link_errors(&decls, item.key(db), &sites, &route_table(db), &target_of).into()
}
