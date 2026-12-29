//! Salsa input and interned key structs for [`crate::LarosDb`].

use std::sync::Arc;

use laros_base::{BadUtf8, FilePath, Name};
use laros_hir::ItemKey;
use laros_types::TypeDefId;

use crate::Db;

// The inputs' fields are the crate's own, so their setters are too: a file's text and the list
// of files change only through `LarosDb::set_file` and `LarosDb::remove_file`, which keep the
// list and the map by path in step and set each field's durability. Outside, each field reads
// through a getter of its own name, below.

/// One source file input tracked by Salsa (`Durability::LOW` for text edits).
#[salsa::input(debug)]
pub struct SourceFile {
    #[returns(ref)]
    #[get(stored_path)]
    pub(crate) path: FilePath,
    #[returns(clone)]
    #[get(stored_text)]
    pub(crate) text: Arc<str>,
    /// The first byte of the file as read that isn't part of any UTF-8 character: the text
    /// reads each broken sequence as U+FFFD.
    #[returns(clone)]
    #[get(stored_bad_utf8)]
    pub(crate) bad_utf8: Option<BadUtf8>,
}

impl SourceFile {
    /// The file's path from the project root.
    #[must_use]
    pub fn path(self, db: &dyn Db) -> &FilePath {
        self.stored_path(db)
    }

    /// The file's current text.
    #[must_use]
    pub fn text(self, db: &dyn Db) -> Arc<str> {
        self.stored_text(db)
    }

    /// The first bad byte of the file as read, when it wasn't valid UTF-8.
    #[must_use]
    pub fn bad_utf8(self, db: &dyn Db) -> Option<BadUtf8> {
        self.stored_bad_utf8(db)
    }
}

/// Complete sorted list of source files in the project (`Durability::MEDIUM`).
#[salsa::input(debug)]
pub struct FileList {
    #[returns(clone)]
    #[get(stored_files)]
    pub(crate) files: Arc<[SourceFile]>,
}

impl FileList {
    /// The project's files, sorted by path.
    #[must_use]
    pub fn files(self, db: &dyn Db) -> Arc<[SourceFile]> {
        self.stored_files(db)
    }
}

/// Interned project-relative file path key for [`crate::file_at`].
#[salsa::interned(debug)]
pub struct FilePathId<'db> {
    #[returns(ref)]
    pub path: FilePath,
}

/// Interned folder key for [`crate::files_in`]: a folder's path from the project root, written as
/// a file's is.
#[salsa::interned(debug)]
pub struct FolderPathId<'db> {
    #[returns(ref)]
    pub path: FilePath,
}

/// Interned name for [`crate::files_with_name`].
#[salsa::interned(debug)]
pub struct NameId<'db> {
    #[returns(ref)]
    pub name: Name,
}

/// Interned position-free item key (Compiler → 10. The front end → Name resolution → A file's items, exports and kind).
#[salsa::interned(debug)]
pub struct ItemId<'db> {
    #[returns(ref)]
    pub key: ItemKey,
}

/// Interned nominal type key for `impls_of` and `inhabited` (Compiler → 11. Type checking).
#[salsa::interned(debug)]
pub struct TypeDefKeyId<'db> {
    #[returns(ref)]
    pub def: TypeDefId,
}
