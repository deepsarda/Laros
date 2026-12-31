//! Narrow Salsa-free query interface for body type inference and automatic dependency tracking.
//!
//! Compile-time firewall: `InferDb` exposes NO `body`, `body_resolution`, or `infer` methods for
//! other items. The single item being inferred is handed directly to [`super::infer_body`].

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::sync::Arc;

use laros_base::{FilePath, ItemKey};
use laros_hir::{Body, BodyResolution, FileExports, Item, LibraryFile};
use laros_oxc::TsFile;

use crate::decl::{DeclDb, ImplsOf, InhabitedFn, ItemSignature, Provided, SignedIn, TypeDecl};
use crate::packages::{PackageExports, PackagePlaces};
use crate::ty::TypeDefId;

/// Narrow read-only query view for body type inference (`infer`).
///
/// Extends [`DeclDb`] so `fits` and `join_types` can read type declarations directly while still
/// keeping every other item's body and inference result completely unreachable.
pub trait InferDb: DeclDb {}

/// Blanket impl: any [`DeclDb`] satisfies [`InferDb`] because inference adds no cross-item queries.
impl<T: DeclDb + ?Sized> InferDb for T {}

/// Wraps a `&dyn InferDb` and automatically records every queried [`ItemKey`] into
/// `compiled_against` (deterministic [`BTreeSet`]).
pub(super) struct TrackingInferDb<'a> {
    inner: &'a dyn InferDb,
    compiled_against: RefCell<BTreeSet<ItemKey>>,
}

impl<'a> TrackingInferDb<'a> {
    pub(super) fn new(inner: &'a dyn InferDb) -> Self {
        Self {
            inner,
            compiled_against: RefCell::new(BTreeSet::new()),
        }
    }

    pub(super) fn record(&self, key: &ItemKey) {
        // No edit changes the library's declarations.
        if LibraryFile::at(&key.file).is_none() {
            self.compiled_against.borrow_mut().insert(key.clone());
        }
    }

    pub(super) fn into_compiled_against(self) -> BTreeSet<ItemKey> {
        self.compiled_against.into_inner()
    }
}

impl DeclDb for TrackingInferDb<'_> {
    fn file_exports(&self, file: &FilePath) -> Option<Arc<FileExports>> {
        self.inner.file_exports(file)
    }

    fn item(&self, key: &ItemKey) -> Option<Arc<Item>> {
        self.record(key);
        self.inner.item(key)
    }

    fn signature_body(&self, key: &ItemKey) -> Arc<Body> {
        self.record(key);
        self.inner.signature_body(key)
    }

    fn signature_resolution(&self, key: &ItemKey) -> Arc<BodyResolution> {
        self.record(key);
        self.inner.signature_resolution(key)
    }

    fn signature(&self, key: &ItemKey) -> Arc<ItemSignature> {
        self.record(key);
        self.inner.signature(key)
    }

    fn type_decl(&self, key: &ItemKey) -> Option<Arc<TypeDecl>> {
        self.record(key);
        self.inner.type_decl(key)
    }

    fn impls_of(&self, def: &TypeDefId) -> Arc<ImplsOf> {
        if let TypeDefId::Item(key) = def {
            self.record(key);
        }
        self.inner.impls_of(def)
    }

    fn package_exports(&self, path: &str) -> Option<Arc<PackageExports>> {
        self.inner.package_exports(path)
    }

    fn binding_exports(&self, file: &FilePath) -> Option<Arc<TsFile>> {
        self.inner.binding_exports(file)
    }

    fn package_places(&self, file: &FilePath) -> Arc<PackagePlaces> {
        self.inner.package_places(file)
    }

    fn inhabited(&self, def: &TypeDefId) -> InhabitedFn {
        if let TypeDefId::Item(key) = def {
            self.record(key);
        }
        self.inner.inhabited(def)
    }

    fn provided(&self, def: &TypeDefId) -> Option<Provided> {
        self.inner.provided(def)
    }

    fn provider_of(&self, def: &TypeDefId) -> Option<ItemKey> {
        self.inner.provider_of(def)
    }

    fn signed_in(&self) -> Arc<SignedIn> {
        self.inner.signed_in()
    }
}
