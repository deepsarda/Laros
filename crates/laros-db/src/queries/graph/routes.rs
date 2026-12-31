//! What's worked out for the project's routes and links (Compiler → 14. Keys and the route graph → Routes).

use std::sync::Arc;

use laros_base::{FilePath, ItemKey, ItemKind};
use laros_graph::routes::RouteTable;
use laros_hir::classify_file_kind;

use crate::Db;
use crate::inputs::{FilePathId, FolderPathId};
use crate::queries::files::{file_at, files_in};
use crate::queries::hir::file_items;

/// The app's routes, from the names of the files under `routes/` and of the page or the layout in each. It never reads
/// a body, so nothing runs again when the text of a page changes.
#[salsa::tracked(returns(clone))]
pub fn route_table(db: &dyn Db) -> Arc<RouteTable> {
    let folder = FilePath::new("routes").expect("a normalized path");
    let files = files_in(db, FolderPathId::new(db, folder));
    let declared: Vec<ItemKey> = files
        .iter()
        .filter_map(|it| page_or_layout(db, it))
        .collect();
    Arc::new(RouteTable::new(&declared))
}

/// The page or the layout in the file `path`, if it's a file for one. A second one in it has an error (`F058`).
fn page_or_layout(db: &dyn Db, path: &FilePath) -> Option<ItemKey> {
    let kind = classify_file_kind(path).kind;
    if !kind.is_route_file() || kind.is_server_file() {
        return None;
    }
    let file = file_at(db, FilePathId::new(db, path.clone()))?;
    let tree = file_items(db, file);
    let mut items = tree.items.iter();
    let first = items.find(|it| matches!(it.kind(), ItemKind::Page | ItemKind::Layout))?;
    Some(first.key.clone())
}
