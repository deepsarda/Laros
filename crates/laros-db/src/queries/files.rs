//! The project's file list, cut to what one reader needs: a path ([`file_at`]), a folder
//! ([`files_in`]) or the content files ([`content_files`]). Each is a firewall: a file that comes
//! or goes runs it again, and it comes out equal unless the file is one of its own (Compiler →
//! 9. Incremental builds and the 50 ms target → A new or removed file). And one file's line map
//! ([`line_map`]).

use std::sync::Arc;

use laros_base::FilePath;
use laros_diagnostics::LineMap;
use laros_hir::ProjectModules;

use crate::Db;
use crate::inputs::{FilePathId, FolderPathId, SourceFile};

/// Looks up one [`SourceFile`] by exact [`FilePathId`] (Compiler → 10. The front end → Queries, and what an edit rebuilds, **Adding or removing a file**).
///
/// When an unrelated file is added or removed, `file_at` re-runs for queried paths and
/// returns the identical `Some(SourceFile)` (or `None`), backdating every `file_scope`
/// that does not import the changed path!
#[salsa::tracked(returns(clone))]
pub fn file_at<'db>(db: &'db dyn Db, path_id: FilePathId<'db>) -> Option<SourceFile> {
    let target = path_id.path(db);
    let files = db.file_list().files(db);
    files
        .binary_search_by(|sf| sf.path(db).cmp(target))
        .ok()
        .map(|idx| files[idx])
}

/// The line map of `file`'s text, made once however many places of the file are printed
/// (Compiler → 12. Diagnostics → Two counts of a column). Only placing a diagnostic reads it.
#[salsa::tracked(returns(clone))]
pub(crate) fn line_map(db: &dyn Db, file: SourceFile) -> LineMap {
    LineMap::new(&file.text(db))
}

/// The project's files in `folder`, those in the folders inside it included, sorted by path
/// (Compiler → 9. Incremental builds and the 50 ms target → Queries no other section holds).
#[salsa::tracked(returns(clone))]
pub fn files_in<'db>(db: &'db dyn Db, folder: FolderPathId<'db>) -> Arc<[FilePath]> {
    let files = db.file_list().files(db);
    // The list is sorted, so what shares the folder's path as a prefix stands together.
    let prefix = format!("{}/", folder.path(db));
    let first = files.partition_point(|sf| sf.path(db).as_str() < prefix.as_str());
    files[first..]
        .iter()
        .map(|sf| sf.path(db))
        .take_while(|path| path.as_str().starts_with(&prefix))
        .cloned()
        .collect()
}

/// The project's content files, sorted by path: a collection may be declared in any folder
/// (Compiler → 9. Incremental builds and the 50 ms target → Queries no other section holds, its
/// row `files_in`).
#[salsa::tracked(returns(clone))]
pub fn content_files(db: &dyn Db) -> Arc<[FilePath]> {
    let files = db.file_list().files(db);
    files
        .iter()
        .map(|sf| sf.path(db))
        .filter(|path| ProjectModules::is_content_file(path))
        .cloned()
        .collect()
}
