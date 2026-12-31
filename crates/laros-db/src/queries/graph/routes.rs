//! What's worked out for the project's routes and links (Compiler → 14. Keys and the route graph → Routes).

use std::sync::Arc;

use laros_base::{FilePath, ItemKind};
use laros_graph::routes::{Answer, RouteTable};
use laros_hir::{FileKind, ProjectModules, classify_file_kind};

use crate::Db;
use crate::inputs::FolderPathId;
use crate::laros_file as laros;
use crate::queries::files::files_in;
use crate::queries::hir::laros_file_at;
use crate::queries::project::config_file;

/// The app's routes and all else that answers an address: from the names of the files under `routes/` and `static/`, and
/// of the declarations in a route's file, and from the `redirects` of the config. It never reads a body, so nothing runs
/// again when the text of a page changes.
#[salsa::tracked(returns(clone))]
pub fn route_table(db: &dyn Db) -> Arc<RouteTable> {
    let files = |folder| {
        let folder = FilePath::new(folder).expect("a normalized path");
        files_in(db, FolderPathId::new(db, folder))
    };
    let mut declared = Vec::new();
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
        declared.extend(first.map(|it| it.key.clone()));
    }
    if let Some(file) = config_file(db) {
        let config = laros::file_items(db, file);
        let redirects = ProjectModules::redirects(&config).into_iter();
        others.extend(redirects.map(|(address, at)| Answer::of_redirect(address, at)));
    }
    Arc::new(RouteTable::new(&declared, others))
}
