//! Narrow Salsa-free query interface required by declaration-level type checking.
//!
//! Implemented over `laros_db::Db` in `crates/laros-db/src/queries/types.rs`.

use std::sync::Arc;

use laros_base::{FilePath, ItemKey};
use laros_hir::{Body, BodyResolution, FileExports, Item};
use laros_oxc::TsFile;

use crate::packages::{PackageExports, PackagePlaces};
use crate::ty::TypeDefId;

use super::{ImplsOf, InhabitedFn, ItemSignature, Provided, SignedIn, TypeDecl};

/// Narrow read-only view for declaration-level queries (`signature`, `type_decl`, `impls_of`,
/// `inhabited`, `decl_checks`).
///
/// Compile-time firewall: exposes NO `body` or `infer` methods, so declaration checks can never
/// depend on function/component bodies. Nor does it give a file's whole `ItemTree`, which any new name in
/// the file changes: what's about one declaration reads its `item`.
pub trait DeclDb {
    /// Returns the `FileExports` for `file`, preserving the cross-file firewall for namespace
    /// imports (`import * as m from "./m"`).
    fn file_exports(&self, file: &FilePath) -> Option<Arc<FileExports>>;

    /// Returns the `Item` summary for `key`, if it still exists.
    fn item(&self, key: &ItemKey) -> Option<Arc<Item>>;

    /// Returns the signature `Body` of `key` (written types, defaults, attribute arguments).
    fn signature_body(&self, key: &ItemKey) -> Arc<Body>;

    /// Returns the resolved names inside `key`'s signature `Body`.
    fn signature_resolution(&self, key: &ItemKey) -> Arc<BodyResolution>;

    /// Returns the cached `signature` of `key`.
    fn signature(&self, key: &ItemKey) -> Arc<ItemSignature>;

    /// Returns the cached `type_decl` of `key` (`None` for non-type items).
    fn type_decl(&self, key: &ItemKey) -> Option<Arc<TypeDecl>>;

    /// Returns the cached `impls_of` for `def` (local to `def`'s file).
    fn impls_of(&self, def: &TypeDefId) -> Arc<ImplsOf>;

    /// What the npm package in the import path `path` exports, or `None` where nobody has saved its types. A binding
    /// file goes by its [`path_of_binding_file`](crate::packages::path_of_binding_file).
    fn package_exports(&self, path: &str) -> Option<Arc<PackageExports>>;

    /// What the binding file `file` exports, in JavaScript's types as it writes them. `None` where it can't be read.
    fn binding_exports(&self, _file: &FilePath) -> Option<Arc<TsFile>> {
        None
    }

    /// Where the package whose saved file is `file` can run.
    fn package_places(&self, _file: &FilePath) -> Arc<PackagePlaces> {
        Arc::default()
    }

    /// Returns the cached `inhabited` DNF antichain for `def`.
    fn inhabited(&self, def: &TypeDefId) -> InhabitedFn;

    /// Returns what the project's provider of `def` gives. `None` if there's none.
    fn provided(&self, def: &TypeDefId) -> Option<Provided>;

    /// The function of the project that gives a `def` to whoever names one in a clause. `None` if there's none.
    fn provider_of(&self, _def: &TypeDefId) -> Option<ItemKey> {
        None
    }

    /// Returns what the project says about who is signed in.
    fn signed_in(&self) -> Arc<SignedIn>;
}
