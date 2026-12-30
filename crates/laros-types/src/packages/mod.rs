//! The types of npm packages, read as Laros's own (API reference → 7.3 npm packages and JavaScript).
//!
//! `laros add` saves JavaScript's types of a package in one file ([`SavedPackage`](laros_oxc::js::SavedPackage)), and one translator makes declarations
//! of them ([`translate`]) that are asked for as any others are: a [`TypeDecl`] for each class, interface and union,
//! and an [`ItemSignature`] for each way to call a function. The file of their keys is the saved file.

mod translate;

use std::collections::BTreeMap;
use std::sync::Arc;

use laros_base::{FilePath, ItemKey, Name};

use crate::decl::{ItemSignature, TypeDecl};
use crate::ty::{Ty, TypeDefId};

/// Where the saved files are.
const FOLDER: &str = ".laros/npm/";

/// The path by which the types of the browser are looked up, as those of a package are.
pub(crate) const DOM: &str = "dom";

/// The types of one package.
#[derive(Debug, PartialEq, Eq)]
pub struct PackageTypes {
    exports: Arc<PackageExports>,
    decls: BTreeMap<Name, Arc<TypeDecl>>,
    signatures: BTreeMap<ItemKey, Arc<ItemSignature>>,
}

/// What each entry point of a package exports. It names types and doesn't say what they have, so it changes only
/// with the exports themselves.
#[derive(Debug, PartialEq, Eq)]
pub struct PackageExports(BTreeMap<String, BTreeMap<Name, PackageExport>>);

/// What an exported name means where a type is written, and where a value is. A class is both.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PackageExport {
    pub ty: Option<Ty>,
    pub value: Option<Ty>,
}

impl PackageTypes {
    /// Reads the text of the saved file `file`. `None` for one that no `laros add` wrote.
    #[must_use]
    pub fn read(file: &FilePath, text: &str) -> Option<Self> {
        let saved = serde_json::from_str(text).ok()?;
        Some(translate::translate(file, &saved))
    }

    #[must_use]
    pub fn exports(&self) -> &Arc<PackageExports> {
        &self.exports
    }

    /// The declaration of the type `key`.
    #[must_use]
    pub fn type_decl(&self, key: &ItemKey) -> Option<Arc<TypeDecl>> {
        self.decls.get(key.name.ident()?).cloned()
    }

    /// The signature of the type or the function `key`.
    #[must_use]
    pub fn signature(&self, key: &ItemKey) -> Option<Arc<ItemSignature>> {
        self.signatures.get(key).cloned()
    }
}

impl PackageExports {
    /// What `import { name } from "path"` brings in. A default export is called `default`, and what's in one goes by
    /// both names: `default.Checkout.Session`.
    #[must_use]
    pub fn get(&self, path: &str, name: &str) -> Option<&PackageExport> {
        let entry = path.strip_prefix(package_of(path))?;
        self.0.get(&format!(".{entry}"))?.get(name)
    }
}

/// The package that an import's path is in: `@scope/name` for `@scope/name/part`.
#[must_use]
pub fn package_of(path: &str) -> &str {
    let names = if path.starts_with('@') { 2 } else { 1 };
    let end = path.match_indices('/').nth(names - 1);
    end.map_or(path, |(at, _)| &path[..at])
}

/// The saved file of the package that an import's path is in.
#[must_use]
pub fn saved_file_of(path: &str) -> Option<FilePath> {
    FilePath::new(&format!("{FOLDER}{}.json", package_of(path))).ok()
}

/// Whether `file` is a package's saved file.
#[must_use]
pub fn is_saved_file(file: &FilePath) -> bool {
    file.as_str().starts_with(FOLDER)
}

/// Whether `def` is a type of a package.
pub(crate) fn is_of_a_package(def: &TypeDefId) -> bool {
    def.key().is_some_and(|key| is_saved_file(&key.file))
}
