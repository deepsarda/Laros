//! Salsa input and interned key structs for [`crate::LarosDb`].

use std::sync::Arc;

use laros_base::FilePath;
use laros_hir::ItemKey;

/// One source file input tracked by Salsa (`Durability::LOW` for text edits).
#[salsa::input]
pub struct SourceFile {
    #[returns(ref)]
    pub path: FilePath,
    #[returns(clone)]
    pub text: Arc<str>,
}

/// Complete sorted list of source files in the project (`Durability::MEDIUM`).
#[salsa::input]
pub struct FileList {
    #[returns(clone)]
    pub files: Arc<[SourceFile]>,
}

/// One saved `.laros/npm/` package description file (`Durability::MEDIUM`).
#[salsa::input]
pub struct PackageFile {
    #[returns(ref)]
    pub name: String,
    #[returns(clone)]
    pub text: Arc<str>,
}

/// Interned project-relative file path key for [`crate::file_at`].
#[salsa::interned]
pub struct FilePathId<'db> {
    #[returns(ref)]
    pub path: FilePath,
}

/// Interned position-free item key (`docs/design.md:28670-28674`).
#[salsa::interned]
pub struct ItemId<'db> {
    #[returns(ref)]
    pub key: ItemKey,
}
