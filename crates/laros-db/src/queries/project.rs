//! The modules made from the project, `db`, `content` and `env`, and the config file's `env`
//! names they read.

use std::collections::BTreeSet;
use std::sync::Arc;

use laros_base::{FilePath, Name};
use laros_hir::{EnvVarInfo, ItemTree, ProjectModules};

use crate::Db;
use crate::inputs::FolderPathId;
use crate::laros_file::{self as laros, LarosFile};

use super::files::{content_files, files_in};
use super::hir::laros_file_at;

/// Project-generated standard modules (`db`, `content`, `env`) (Compiler → 10. The front end → Name resolution → Imports, item 3).
///
/// Reads only what holds their names: the files in `db/`, the content files, the items of each,
/// and [`env_names`]. A file of any other kind that comes or goes, and an edit to anything else
/// in the config file, never runs it again.
#[salsa::tracked(returns(clone))]
pub fn project_modules(db: &dyn Db) -> Arc<ProjectModules> {
    let in_database_folder = files_in(db, database_folder(db));
    let content = content_files(db);
    let database = in_database_folder
        .iter()
        .filter(|path| ProjectModules::is_database_file(path));
    let files: Vec<(&FilePath, Arc<ItemTree>)> = database
        .chain(content.iter())
        .filter_map(|path| Some((path, laros::file_items(db, laros_file_at(db, path)?))))
        .collect();
    let files = files.iter().map(|(path, tree)| (*path, tree.as_ref()));
    Arc::new(ProjectModules::new(files, &env_names(db)))
}

/// The `env` entries as the config file writes them, read from its syntax alone: each name, and
/// whether it's `public`. Never from the config's settings, whose values may read `env`
/// themselves (Compiler → 9. Incremental builds and the 50 ms target → Queries no other section
/// holds). Empty in a project with no config file.
#[salsa::tracked(returns(clone))]
pub fn env_names(db: &dyn Db) -> Arc<[EnvVarInfo]> {
    config_file(db)
        .map(|file| ProjectModules::env_names(&laros::file_items(db, file)))
        .unwrap_or_default()
        .into()
}

/// The names of the config file's `destinations`, read from its syntax alone like [`env_names`].
///
/// Where the config can't tell, it's `None` and such a tag gets no error: the file has a syntax error, a
/// destination without a name, `destinations` with nothing in it, or a setting that Laros doesn't have, which
/// may be a misspelled `destinations`.
#[salsa::tracked(returns(clone))]
pub fn destination_names(db: &dyn Db) -> Option<Arc<BTreeSet<Name>>> {
    let Some(file) = config_file(db) else {
        return Some(Arc::default());
    };
    if !laros::parse(db, file).errors().is_empty() {
        return None;
    }
    ProjectModules::destination_names(&laros::file_items(db, file)).map(Arc::new)
}

/// The project's config file. The whole file list is read only when no file has its exact name,
/// to find one in another letter case, which the compiler checks as the config file until it's
/// renamed (Language specification → Modules → Imports, "Where a file is found").
pub(super) fn config_file(db: &dyn Db) -> Option<LarosFile> {
    let exact = FilePath::new(ProjectModules::CONFIG_FILE).expect("a normalized path");
    laros_file_at(db, &exact).or_else(|| {
        let files = db.file_list().files(db);
        files
            .iter()
            .find(|sf| ProjectModules::is_config_file(sf.path(db)))?
            .laros(db)
    })
}

fn database_folder(db: &dyn Db) -> FolderPathId<'_> {
    let folder = FilePath::new(ProjectModules::DATABASE_FOLDER).expect("a normalized path");
    FolderPathId::new(db, folder)
}
