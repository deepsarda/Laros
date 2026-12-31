//! The types of npm packages, read as Laros's own (API reference → 7.3 npm packages and JavaScript).
//!
//! `laros add` saves JavaScript's types of a package in one file ([`SavedPackage`](laros_oxc::js::SavedPackage)), and one translator makes declarations
//! of them ([`translate`]) that are asked for as any others are: a [`TypeDecl`] for each class, interface and union,
//! and an [`ItemSignature`] for each way to call a function. The file of their keys is the saved file.
//!
//! A binding file's types are read the same way. Its exports are looked up by the path [`path_of_binding_file`], as if
//! the project were a package called `~`, and the file of their keys is the binding file itself. The types of the
//! browser are read this way too ([`dom`]).

mod dom;
mod parents;
mod places;
mod translate;
mod unions;
mod written_out;

use std::collections::BTreeMap;
use std::sync::Arc;

use laros_base::{FilePath, ItemKey, Name};
use laros_hir::{FileBinding, ImportTarget, Resolution, is_local_path, path_in_project};
use laros_oxc::TsFile;
use laros_oxc::js::{JsExport, JsField, JsObject, JsType, SavedPackage};

use crate::cases::Union;
use crate::decl::{DeclDb, ItemSignature, TypeDecl, TypeDeclKind};
use crate::ty::{Ty, TypeDefId};

pub use dom::type_declared_in;
pub(crate) use dom::{
    is_list_of_elements, names_of_types, type_of_browser, word_of_browser, written,
};
pub use places::{PackageBuild, PackagePlaces};
pub(crate) use unions::is_unlisted;
pub use written_out::error_of_import;

/// Where the saved files are.
const FOLDER: &str = ".laros/npm/";

/// The name of what `import * as …` brings in: everything that a package or a binding file exports.
pub(crate) const WHOLE: &str = "*";

/// The types of one package.
#[derive(Debug, PartialEq, Eq)]
pub struct PackageTypes {
    exports: Arc<PackageExports>,
    decls: BTreeMap<ItemKey, Arc<TypeDecl>>,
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
    /// Whether the value can be another one later, as that of an `export let` can.
    pub can_change: bool,
}

impl PackageTypes {
    /// Reads the text of the saved file `file`. `None` for one that no `laros add` wrote.
    #[must_use]
    pub fn read(file: &FilePath, text: &str) -> Option<Self> {
        let mut saved: SavedPackage = serde_json::from_str(text).ok()?;
        let package = package_saved_in(file);
        for (entry, exports) in &mut saved.exports {
            // `clsx` exports a function whose type has that name, so the whole package is `npm:clsx`.
            let entry = entry.trim_start_matches('.');
            let name = format!("npm:{}{entry}", package.unwrap_or_default());
            export_whole(name, exports, &mut saved.types);
        }
        Some(translate::translate(file, &saved, None))
    }

    /// The type of the browser that's declared in `file`.
    #[must_use]
    pub fn of_browser(file: &FilePath) -> Option<Self> {
        let saved = dom::read(type_declared_in(file)?)?;
        Some(translate::translate(file, &saved, None))
    }

    /// The types of the binding file `file`, of which `read` was read. What it imports is looked up in `db`.
    #[must_use]
    pub fn of_binding_file(db: &dyn DeclDb, file: &FilePath, read: &TsFile) -> Self {
        let (mut exports, mut types) = (read.exports.clone(), read.types.clone());
        if !read.exports_more {
            export_whole(file.as_str().to_owned(), &mut exports, &mut types);
        }
        let entry = format!("./{}", file.as_str());
        let exports = BTreeMap::from([(entry, exports)]);
        translate::translate(file, &SavedPackage { exports, types }, Some(db))
    }

    #[must_use]
    pub fn exports(&self) -> &Arc<PackageExports> {
        &self.exports
    }

    /// The declaration of the type `key`.
    #[must_use]
    pub fn type_decl(&self, key: &ItemKey) -> Option<Arc<TypeDecl>> {
        self.decls.get(key).cloned()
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
        self.entry(path)?.get(name)
    }

    fn entry(&self, path: &str) -> Option<&BTreeMap<Name, PackageExport>> {
        let entry = path.strip_prefix(package_of(path))?;
        self.0.get(&format!(".{entry}"))
    }

    /// The names that `import { … } from "path"` can bring in.
    fn names(&self, path: &str) -> Option<impl Iterator<Item = &Name>> {
        let names = self.entry(path)?.keys();
        Some(names.filter(|name| name.as_str() != WHOLE && !name.as_str().contains('.')))
    }

    /// The names that stand behind `name` and a dot: `Session` for `Stripe.Checkout`, and `Checkout` for `Stripe`.
    pub(crate) fn names_in(&self, path: &str, name: &str) -> impl Iterator<Item = &str> {
        let exports = self.entry(path).into_iter().flatten();
        exports.filter_map(move |(it, _)| {
            let behind = it.as_str().strip_prefix(name)?.strip_prefix('.')?;
            behind.split('.').next()
        })
    }

    /// The type that [`Self::get`] finds, with the type arguments `args` that are written behind it.
    pub(crate) fn type_with(&self, path: &str, name: &str, args: Vec<Ty>) -> Ty {
        let ty = self.get(path, name).and_then(|export| export.ty.as_ref());
        ty.map_or(Ty::Unknown, |ty| with_args(ty, args))
    }
}

/// Adds [`WHOLE`] to `exports`: an object of the new type `name`, with every value among them. A name with a dot is a type
/// in one of them.
fn export_whole(
    name: String,
    exports: &mut BTreeMap<String, JsExport>,
    types: &mut BTreeMap<String, JsObject>,
) {
    let mut whole = JsObject::default();
    for (name, export) in exports.iter().filter(|(name, _)| !name.contains('.')) {
        whole.fields.extend(export.value.clone().map(|ty| JsField {
            name: name.clone(),
            ty,
            optional: false,
        }));
    }
    types.insert(name.clone(), whole);
    let args = Vec::new();
    let whole = JsExport {
        ty: None,
        value: Some(JsType::Named { name, args }),
        can_change: false,
    };
    exports.insert(WHOLE.to_owned(), whole);
}

/// The exported type `ty` with `args` for its first type parameters. The others keep what they are by default.
fn with_args(ty: &Ty, args: Vec<Ty>) -> Ty {
    if let Ty::Adt(adt) = ty
        && let Some(by_default) = adt.args.get(args.len()..)
    {
        let args: Vec<Ty> = args.iter().chain(by_default).cloned().collect();
        return Ty::adt(adt.def.clone(), args);
    }
    ty.clone()
}

/// The package that an import's path is in: `@scope/name` for `@scope/name/part`.
#[must_use]
pub fn package_of(path: &str) -> &str {
    let names = if path.starts_with('@') { 2 } else { 1 };
    let end = path.match_indices('/').nth(names - 1);
    end.map_or(path, |(at, _)| &path[..at])
}

/// The package whose saved file is `file`.
#[must_use]
pub fn package_saved_in(file: &FilePath) -> Option<&str> {
    file.as_str().strip_prefix(FOLDER)?.strip_suffix(".json")
}

/// The file with the types of what an import's path names: the saved file of its package, or the binding file itself.
#[must_use]
pub fn saved_file_of(path: &str) -> Option<FilePath> {
    match path.strip_prefix("~/") {
        Some(own) => FilePath::new(own).ok(),
        None => FilePath::new(&format!("{FOLDER}{}.json", package_of(path))).ok(),
    }
}

/// The path by which the exports of the binding file `file` are looked up.
pub(crate) fn path_of_binding_file(file: &FilePath) -> String {
    format!("~/{}", file.as_str())
}

/// Where what `binding` brings in from a package is looked up: the path of the import, and the name there.
pub(crate) fn place_of_import(binding: &FileBinding) -> Option<(String, &str)> {
    match binding {
        FileBinding::PackageImport {
            package,
            export_name,
        } => {
            let name = export_name.as_ref().map_or("default", Name::as_str);
            Some((package.clone(), name))
        }
        FileBinding::BindingFileExport { file, export_name } => {
            Some((path_of_binding_file(file), export_name.as_str()))
        }
        FileBinding::ImportedNamespace {
            target: ImportTarget::BindingFile(file),
        } => Some((path_of_binding_file(file), WHOLE)),
        FileBinding::ImportedNamespace {
            target: ImportTarget::Package(package),
        } => Some((package.clone(), WHOLE)),
        FileBinding::LocalItem(_)
        | FileBinding::ImportedItem(_)
        | FileBinding::ImportedNamespace { .. }
        | FileBinding::Asset { .. }
        | FileBinding::ImportError => None,
    }
}

/// The type of the project or of the library that a name `means`, or the union of a package that it means with the
/// names `behind` it: `shop.Shape`.
pub(crate) fn type_named<'n>(
    db: &dyn DeclDb,
    means: &'n Resolution,
    behind: impl IntoIterator<Item = &'n Name>,
) -> Option<TypeDefId> {
    let Resolution::External(binding) = means else {
        return TypeDefId::named_by(means);
    };
    let ty = imported_type(db, binding, behind)?;
    Some(Union::of(db, ty.behind_null())?.def().clone())
}

/// The type of a package that the import `binding` means with the names `behind` it: `Chart.Bar`.
pub(crate) fn imported_type<'n>(
    db: &dyn DeclDb,
    binding: &'n FileBinding,
    behind: impl IntoIterator<Item = &'n Name>,
) -> Option<Ty> {
    let (path, first) = place_of_import(binding)?;
    let first = Some(first).filter(|first| *first != WHOLE);
    let names = first
        .into_iter()
        .chain(behind.into_iter().map(Name::as_str));
    let name = names.collect::<Vec<_>>().join(".");
    let exports = db.package_exports(&path)?;
    Some(exports.type_with(&path, &name, Vec::new()))
}

/// The binding file that the path of an import in the binding file `importer` names. TypeScript takes one without
/// its ending too, and with the `.js` that the file becomes.
fn binding_file_at(importer: &FilePath, path: &str) -> Option<FilePath> {
    if !is_local_path(path) {
        return None;
    }
    let ending = [".ts", ".js"];
    let stem = ending.iter().find_map(|ending| path.strip_suffix(ending));
    path_in_project(importer, &format!("{}.ts", stem.unwrap_or(path)))
}

#[must_use]
pub fn is_binding_file(file: &FilePath) -> bool {
    let name = file.as_str().strip_prefix("bindings/");
    let ending = name.and_then(|name| name.rsplit_once('.'));
    ending.is_some_and(|(_, ending)| ending.eq_ignore_ascii_case("ts"))
}

/// Whether the types of `file` are JavaScript's: those of a package's saved file, of a binding file or of the browser.
#[must_use]
pub fn has_foreign_types(file: &FilePath) -> bool {
    let in_a_folder = file.as_str().starts_with(FOLDER) || type_declared_in(file).is_some();
    in_a_folder || is_binding_file(file)
}

/// Whether `def` is a type of a package. A binding file counts as the packages that it uses.
pub(crate) fn is_of_a_package(def: &TypeDefId) -> bool {
    def.key().is_some_and(|key| has_foreign_types(&key.file))
}

/// Whether `ty` is the type of a class itself, and not that of its objects: `typeof Figure`.
pub(crate) fn is_class_itself(ty: &Ty) -> bool {
    matches!(ty, Ty::Adt(adt) if is_of_a_package(&adt.def) && adt.def.name().starts_with(dom::VALUE))
}

/// Whether `ty` is a class that its own file exports, so that calling it makes one.
pub(crate) fn is_class(db: &dyn DeclDb, ty: &Ty) -> bool {
    let Ty::Adt(adt) = ty else { return false };
    let Some(key) = adt.def.key().filter(|_| is_of_a_package(&adt.def)) else {
        return false;
    };
    let package = key.file.as_str().strip_prefix(FOLDER);
    let package = package.and_then(|name| name.strip_suffix(".json"));
    let path = package.map_or_else(|| path_of_binding_file(&key.file), str::to_owned);
    let makes_one = |value: &Ty| {
        let Ty::Adt(value) = value else { return false };
        let decl = value.def.key().and_then(|key| db.type_decl(key));
        let kind = decl.as_ref().map(|decl| &decl.kind);
        matches!(kind, Some(TypeDeclKind::Foreign { is_class: true, .. }))
    };
    let exports = db.package_exports(&path);
    let mut exports = exports.iter().flat_map(|it| it.0.values().flatten());
    exports.any(|(_, export)| {
        matches!(&export.ty, Some(Ty::Adt(it)) if it.def == adt.def)
            && export.value.as_ref().is_some_and(makes_one)
    })
}

/// The class of a package that `ty` is, or another type of its objects. A union of them isn't one.
pub(crate) fn class_of_a_package<'t>(db: &dyn DeclDb, ty: &'t Ty) -> Option<&'t TypeDefId> {
    let Ty::Adt(adt) = ty else { return None };
    (is_of_a_package(&adt.def) && Union::of(db, ty).is_none()).then_some(&adt.def)
}

/// Whether what a `ty` is, only JavaScript's `instanceof` and `typeof` tell: a package's object, or a `JsValue`.
pub(crate) fn is_told_by_javascript(db: &dyn DeclDb, ty: &Ty) -> bool {
    *ty == Ty::JsValue || class_of_a_package(db, ty).is_some()
}

/// Whether each object of a package's `class` is one of the class `of` too.
pub(crate) fn is_or_extends(db: &dyn DeclDb, class: &TypeDefId, of: &TypeDefId) -> bool {
    let decl = class.key().and_then(|key| db.type_decl(key));
    let kind = decl.as_ref().map(|decl| &decl.kind);
    class == of
        || matches!(kind, Some(TypeDeclKind::Foreign { extends, .. }) if extends.contains(of))
}
