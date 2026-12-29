//! [`LarosFile`], the handle of a project file that is Laros source, and the queries that read
//! a file as Laros, which take one.
//!
//! The project's [`FileList`](crate::FileList) holds every file, since an import can name any
//! of them: a binding file, a stylesheet, an image. Only Laros source is parsed and lowered
//! (Language specification → Modules → File kinds; Binding files, rule 4: "Laros reads only the
//! TypeScript the app imports", and never as Laros). Each query here takes a [`LarosFile`],
//! which only [`SourceFile::laros`] makes, so no other file can reach the parser.
//!
//! The functions here are thin: each hands the file to the tracked query of the same name,
//! which salsa keys by the [`SourceFile`], so those tracked queries are private to the crate.
//! Inside it, a tracked query that reads a file as Laros is called only from here, or by another
//! such query with its own key: every walk over the project's files goes through
//! [`laros_files`], and every lookup by path through [`SourceFile::laros`].

use std::sync::Arc;

use laros_diagnostics::Diagnostic;
use laros_hir::{FileExports, FileScope, ItemSourceMap, ItemTree, classify_file_kind};
use laros_syntax::{Parse, TokenList};

use crate::Db;
use crate::inputs::SourceFile;
use crate::queries;

/// A project file that is Laros source: one whose kind, which its path alone decides, isn't
/// [`laros_hir::FileKind::Ignored`]. Binding files, other TypeScript and JavaScript,
/// stylesheets, assets, and `.lr` files under `node_modules/` or a dot-folder are files of the
/// project too, but never this.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct LarosFile(SourceFile);

impl std::fmt::Debug for LarosFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("LarosFile").finish_non_exhaustive()
    }
}

impl LarosFile {
    /// The project file this is.
    #[must_use]
    pub const fn source(self) -> SourceFile {
        self.0
    }
}

impl SourceFile {
    /// This file as Laros source, or `None` when its path's kind isn't Laros source. The one way
    /// to make a [`LarosFile`].
    #[must_use]
    pub fn laros(self, db: &dyn Db) -> Option<LarosFile> {
        classify_file_kind(self.path(db))
            .kind
            .is_laros_source()
            .then_some(LarosFile(self))
    }
}

/// Every Laros file of the project, in path order.
pub(crate) fn laros_files(db: &dyn Db) -> impl Iterator<Item = LarosFile> + '_ {
    let files = db.file_list().files(db);
    (0..files.len()).filter_map(move |index| files[index].laros(db))
}

/// Parses `file` into its lossless tree (the tracked query [`queries::parse`]).
#[must_use]
pub fn parse(db: &dyn Db, file: LarosFile) -> Arc<Parse> {
    queries::parse(db, file.source())
}

/// `file`'s tokens, to quote its code from ([`queries::token_list`]).
#[must_use]
pub(crate) fn token_list(db: &dyn Db, file: LarosFile) -> TokenList {
    queries::token_list(db, file.source())
}

/// `file`'s syntax diagnostics: the parser's and the structural checks' ([`queries::validate`]).
#[must_use]
pub fn validate(db: &dyn Db, file: LarosFile) -> Arc<[Diagnostic]> {
    queries::validate(db, file.source())
}

/// `file`'s position-free [`ItemTree`] ([`queries::file_items`]).
#[must_use]
pub fn file_items(db: &dyn Db, file: LarosFile) -> Arc<ItemTree> {
    queries::file_items(db, file.source())
}

/// The source map beside [`file_items`] ([`queries::file_item_source_map`]).
#[must_use]
pub fn file_item_source_map(db: &dyn Db, file: LarosFile) -> Arc<ItemSourceMap> {
    queries::file_item_source_map(db, file.source())
}

/// What `file` shares with other files ([`queries::file_exports`]).
#[must_use]
pub fn file_exports(db: &dyn Db, file: LarosFile) -> Arc<FileExports> {
    queries::file_exports(db, file.source())
}

/// `file`'s resolved top-level scope ([`queries::file_scope`]).
#[must_use]
pub fn file_scope(db: &dyn Db, file: LarosFile) -> Arc<FileScope> {
    queries::file_scope(db, file.source())
}

/// The errors of `file`'s imports and of its names declared twice
/// ([`queries::file_scope_errors`]).
#[must_use]
pub fn file_scope_errors(db: &dyn Db, file: LarosFile) -> Arc<[Diagnostic]> {
    queries::file_scope_errors(db, file.source())
}

/// Every front-end diagnostic of `file`, unplaced ([`queries::front_end_diagnostics`]).
#[must_use]
pub fn front_end_diagnostics(db: &dyn Db, file: LarosFile) -> Arc<[Diagnostic]> {
    queries::front_end_diagnostics(db, file.source())
}

/// Every per-file diagnostic of `file`, unplaced ([`queries::file_diagnostics`]).
#[must_use]
pub fn file_diagnostics(db: &dyn Db, file: LarosFile) -> Arc<[Diagnostic]> {
    queries::file_diagnostics(db, file.source())
}
