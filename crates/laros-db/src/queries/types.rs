//! Tracked declaration-level type queries (`signature`, `type_decl`, `impls_of`, `inhabited`,
//! `provided`, `decl_checks`) backed by the Salsa-free core in `laros-types`.

use std::sync::Arc;

use laros_base::{FilePath, ItemKey, ItemKind};
use laros_diagnostics::{BodyPart, Diagnostic};
use laros_hir::{
    Body, BodyResolution, FileExports, Item, LibraryFile, classify_file_kind, compute_body_kinds,
};
use laros_types::{
    Broken, DeclDb, ImplsOf, InferenceResult, InhabitedFn, ItemSignature, MatchReport, OncePerApp,
    PackageExports, PackagePlaces, PackageTypes, Provided, ReadBody, SignedIn, TsFile, TypeDecl,
    TypeDefId, check_matches, compute_decl_checks, compute_impls_of, compute_inhabited,
    compute_signature, compute_store_decl, compute_type_decl, has_foreign_types, infer_body,
    is_binding_file, package_saved_in, read_typescript, saved_file_of, type_declared_in,
};

use crate::Db;
use crate::inputs::{FilePathId, ItemId, SourceFile, TypeDefKeyId};
use crate::laros_file as laros;

use super::files::file_at;
use super::hir::{
    body, body_kinds, body_resolution, item, kind_of_file, laros_file_at, signature_body,
    signature_resolution,
};
use super::project::config_file;

/// Maximum Salsa fixed-point rounds for `inhabited` before conservatively widening to `TRUE`
/// (well below Salsa's 200-round panic threshold).
const MAX_INHABITED_ROUNDS: u32 = 100;

/// Thin adapter exposing ONLY declaration-level queries to `laros-types`.
///
/// Compile-time firewall: never exposes `body` or `body_resolution`.
pub(super) struct DbDecl<'db> {
    pub(super) db: &'db dyn Db,
}

/// The signature of a declaration of the standard library, whose files no project has.
fn library_signature(key: &ItemKey) -> Option<&'static (Arc<Body>, Arc<BodyResolution>)> {
    LibraryFile::at(&key.file)?.signature(key)
}

impl DeclDb for DbDecl<'_> {
    fn item(&self, key: &ItemKey) -> Option<Arc<Item>> {
        match LibraryFile::at(&key.file) {
            Some(library) => library.items().find_item(key).cloned().map(Arc::new),
            None => item(self.db, ItemId::new(self.db, key.clone())),
        }
    }

    fn file_exports(&self, file: &FilePath) -> Option<Arc<FileExports>> {
        let laros_file = laros_file_at(self.db, file)?;
        Some(laros::file_exports(self.db, laros_file))
    }

    fn signature_body(&self, key: &ItemKey) -> Arc<Body> {
        match library_signature(key) {
            Some((body, _)) => body.clone(),
            None => signature_body(self.db, ItemId::new(self.db, key.clone())),
        }
    }

    fn signature_resolution(&self, key: &ItemKey) -> Arc<BodyResolution> {
        match library_signature(key) {
            Some((_, names)) => names.clone(),
            None => signature_resolution(self.db, ItemId::new(self.db, key.clone())),
        }
    }

    fn signature(&self, key: &ItemKey) -> Arc<ItemSignature> {
        signature(self.db, ItemId::new(self.db, key.clone()))
    }

    fn type_decl(&self, key: &ItemKey) -> Option<Arc<TypeDecl>> {
        type_decl(self.db, ItemId::new(self.db, key.clone()))
    }

    fn impls_of(&self, def: &TypeDefId) -> Arc<ImplsOf> {
        impls_of(self.db, TypeDefKeyId::new(self.db, def.clone()))
    }

    fn package_exports(&self, path: &str) -> Option<Arc<PackageExports>> {
        let file = FilePathId::new(self.db, saved_file_of(path)?);
        if type_declared_in(file.path(self.db)).is_some() {
            return Some(browser_type(self.db, file)?.exports().clone());
        }
        package_exports(self.db, file_at(self.db, file)?)
    }

    fn binding_exports(&self, file: &FilePath) -> Option<Arc<TsFile>> {
        let file = is_binding_file(file).then(|| file.clone())?;
        binding_exports(self.db, file_at(self.db, FilePathId::new(self.db, file))?).ok()
    }

    fn package_places(&self, file: &FilePath) -> Arc<PackagePlaces> {
        package_places(self.db, FilePathId::new(self.db, file.clone()))
    }

    fn inhabited(&self, def: &TypeDefId) -> InhabitedFn {
        inhabited(self.db, TypeDefKeyId::new(self.db, def.clone()))
    }

    fn provided(&self, def: &TypeDefId) -> Option<Provided> {
        provided(self.db, TypeDefKeyId::new(self.db, def.clone()))
    }

    fn provider_of(&self, def: &TypeDefId) -> Option<ItemKey> {
        provider_of(self.db, TypeDefKeyId::new(self.db, def.clone()))
    }

    fn signed_in(&self) -> Arc<SignedIn> {
        signed_in(self.db)
    }
}

/// What the binding file `file` exports, with the types that it writes.
///
/// Firewall: comes out equal unless an export or a written type changes, so an edit inside a function stops here.
#[salsa::tracked(returns(clone))]
pub fn binding_exports(db: &dyn Db, file: SourceFile) -> Result<Arc<TsFile>, Broken> {
    read_typescript(&file.text(db)).map(Arc::new)
}

/// The types of the package whose saved file is `file`, or of a binding file. `None` for a file that can't be read as
/// one.
#[salsa::tracked(returns(clone))]
fn package_types(db: &dyn Db, file: SourceFile) -> Option<Arc<PackageTypes>> {
    let path = file.path(db);
    let types = if is_binding_file(path) {
        let exports = binding_exports(db, file).ok()?;
        PackageTypes::of_binding_file(&DbDecl { db }, path, &exports)
    } else {
        PackageTypes::read(path, &file.text(db))?
    };
    Some(Arc::new(types))
}

/// The type of the browser that's declared in `file`, which no edit changes.
#[salsa::tracked(returns(clone))]
fn browser_type<'db>(db: &'db dyn Db, file: FilePathId<'db>) -> Option<Arc<PackageTypes>> {
    PackageTypes::of_browser(file.path(db)).map(Arc::new)
}

/// What the package whose saved file is `file` exports, or a binding file.
///
/// Firewall: it names types and doesn't say what they have, so a new field in one doesn't change it.
#[salsa::tracked(returns(clone))]
pub fn package_exports(db: &dyn Db, file: SourceFile) -> Option<Arc<PackageExports>> {
    Some(package_types(db, file)?.exports().clone())
}

/// Where the package whose saved file is `file` can run: as the config says, or as `laros add` found out.
///
/// Firewall: it says nothing of the package's types, so new ones leave every fact alone.
#[salsa::tracked(returns(clone))]
pub fn package_places<'db>(db: &'db dyn Db, file: FilePathId<'db>) -> Arc<PackagePlaces> {
    let in_config = || {
        let config = laros::file_items(db, config_file(db)?);
        let config = config
            .items
            .iter()
            .find(|it| it.key.kind == ItemKind::Config)?;
        let config = body(db, ItemId::new(db, config.key.clone()));
        PackagePlaces::in_config(&config, package_saved_in(file.path(db))?)
    };
    let saved = || PackagePlaces::read(&file_at(db, file)?.text(db)).into();
    Arc::new(in_config().or_else(saved).unwrap_or_default())
}

/// The types of the package that declares `key`, or of the browser, if one of them does.
fn package_of_key(db: &dyn Db, key: &ItemKey) -> Option<Arc<PackageTypes>> {
    let file = has_foreign_types(&key.file).then(|| key.file.clone())?;
    let is_of_browser = type_declared_in(&file).is_some();
    let file = FilePathId::new(db, file);
    if is_of_browser {
        return browser_type(db, file);
    }
    package_types(db, file_at(db, file)?)
}

/// Declaration signature query (Compiler → 11. Type checking → What it takes, and what it gives).
///
/// Firewall: references other types strictly by [`TypeDefId`], never expanding their fields or
/// union members.
#[salsa::tracked(returns(clone))]
pub fn signature<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<ItemSignature> {
    let key = item.key(db);
    if let Some(signature) = package_of_key(db, key).and_then(|types| types.signature(key)) {
        return signature;
    }
    Arc::new(compute_signature(
        &DbDecl { db },
        key,
        kind_of_file(db, key),
    ))
}

/// Type declaration body query (record fields, union cases + tags, newtype base, interface
/// methods, collection fields, the values and functions of a store, a component, a page and a layout).
///
/// Firewall: a store's members are written in its block, so this reads the block of that store. It comes out
/// equal after an edit inside one of its functions, and what uses the store doesn't run again. The same goes for the
/// others, which are asked only for a tag that gives a component a `Password`, and for the names of `url` fields.
#[salsa::tracked(returns(clone))]
pub fn type_decl<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Option<Arc<TypeDecl>> {
    let key = item.key(db);
    if let Some(types) = package_of_key(db, key) {
        return types.type_decl(key);
    }
    let decls = DbDecl { db };
    let decl = if key.kind.has_component_body() {
        compute_store_decl(&decls, key, &body(db, item), &body_resolution(db, item))
    } else {
        compute_type_decl(&decls, key)
    };
    decl.map(Arc::new)
}

/// Local `impl` blocks for `def` (Language specification → Types → Where an impl block goes).
#[salsa::tracked(returns(clone))]
pub fn impls_of<'db>(db: &'db dyn Db, def: TypeDefKeyId<'db>) -> Arc<ImplsOf> {
    let TypeDefId::Item(ty) = def.def(db) else {
        return Arc::default();
    };
    let items = match LibraryFile::at(&ty.file) {
        Some(library) => Some(library.items().clone()),
        None => laros_file_at(db, &ty.file).map(|file| laros::file_items(db, file)),
    };
    let impls = items.map(|items| compute_impls_of(&DbDecl { db }, &items, ty));
    Arc::new(impls.unwrap_or_default())
}

/// Salsa fixed-point type-inhabitation query returning a canonical DNF antichain of minimal
/// required type-parameter bitmasks.
#[salsa::tracked(
    returns(clone),
    cycle_fn = inhabited_cycle_fn,
    cycle_initial = inhabited_initial
)]
pub fn inhabited<'db>(db: &'db dyn Db, def: TypeDefKeyId<'db>) -> InhabitedFn {
    compute_inhabited(&DbDecl { db }, def.def(db))
}

fn inhabited_initial<'db>(
    _db: &'db dyn Db,
    _id: salsa::Id,
    _last_provisional: Option<&InhabitedFn>,
    _def: TypeDefKeyId<'db>,
) -> InhabitedFn {
    InhabitedFn::FALSE
}

fn inhabited_cycle_fn<'db>(
    _db: &'db dyn Db,
    cycle: &salsa::Cycle,
    last_provisional: &InhabitedFn,
    value: InhabitedFn,
    _def: TypeDefKeyId<'db>,
) -> InhabitedFn {
    let next = last_provisional.or(&value);
    if &next == last_provisional {
        next
    } else if cycle.iteration() >= MAX_INHABITED_ROUNDS {
        InhabitedFn::always_true()
    } else {
        next
    }
}

/// What the project's one provider of `def` gives, or `None` if it has none. Comes out equal when another
/// provider comes, goes or changes.
#[salsa::tracked(returns(clone))]
pub fn provided<'db>(db: &'db dyn Db, def: TypeDefKeyId<'db>) -> Option<Provided> {
    once_per_app(db).provided(def.def(db))
}

/// The function that provides `def`. Comes out equal when another provider comes, goes or changes.
#[salsa::tracked(returns(clone))]
pub fn provider_of<'db>(db: &'db dyn Db, def: TypeDefKeyId<'db>) -> Option<ItemKey> {
    once_per_app(db).provider_of(def.def(db)).cloned()
}

/// The project's session, what its `@identity` provider gives, and which provided values depend on that. Comes out
/// equal when anything else in a server file changes.
#[salsa::tracked(returns(clone))]
pub fn signed_in(db: &dyn Db) -> Arc<SignedIn> {
    Arc::new(once_per_app(db).signed_in())
}

/// What an app may have only once, like its session and a provider for each type, with the errors at each further one.
/// Reads the declarations of the server files, and the signatures of the sessions and the providers alone.
#[salsa::tracked(returns(clone))]
pub(crate) fn once_per_app(db: &dyn Db) -> Arc<OncePerApp> {
    let decls = DbDecl { db };
    let mut found = OncePerApp::default();
    let is_server = |file: &laros::LarosFile| {
        let kind = classify_file_kind(file.source().path(db)).kind;
        kind.is_server_file()
    };
    for file in laros::laros_files(db).filter(is_server) {
        for item in &laros::file_items(db, file).items {
            found.add(&decls, item);
        }
    }
    Arc::new(found)
}

/// Declaration-level checks for `item` (strictly never reads block bodies or `body_resolution`).
#[salsa::tracked(returns(clone))]
pub fn decl_checks<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<[Diagnostic]> {
    let key = item.key(db);
    compute_decl_checks(&DbDecl { db }, key).into()
}

/// Body type inference query (Compiler → 11. Type checking).
///
/// Firewall: reads the two bodies and their resolutions and kinds strictly for `item` itself, its signature's
/// only where that has code. Every cross-item read goes through `DbDecl` (declarations/signatures only) and is
/// recorded in [`InferenceResult::compiled_against`].
#[salsa::tracked(returns(clone))]
pub fn infer<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<InferenceResult> {
    let key = item.key(db);
    let block = body(db, item);
    let block = ReadBody {
        body: &block,
        resolution: &body_resolution(db, item),
        kinds: &body_kinds(db, item),
    };
    let of_signature = signature(db, item).has_code.then(|| {
        let (body, names) = (signature_body(db, item), signature_resolution(db, item));
        let kinds = compute_body_kinds(key.kind, kind_of_file(db, key), &body, &names);
        (body, names, kinds)
    });
    let of_signature = of_signature
        .as_ref()
        .map(|(body, resolution, kinds)| ReadBody {
            body,
            resolution,
            kinds,
        });
    Arc::new(infer_body(&DbDecl { db }, key, block, of_signature))
}

/// The check of every `match` in `item`, one in a default too: what its arms leave out, and which can never
/// match (Compiler → 11. Type checking → The match check).
///
/// Firewall: reads `body`, `infer` and, where the signature has code, `signature_body` for `item` itself, and
/// the declarations of the matched types.
#[salsa::tracked(returns(clone))]
pub fn match_report<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<MatchReport> {
    let inferred = infer(db, item);
    let check = |part, body: &Body, res: &BodyResolution| {
        let decl = DbDecl { db };
        check_matches(&decl, item.key(db), part, body, res, inferred.of(part))
    };
    let mut report = check(BodyPart::Block, &body(db, item), &body_resolution(db, item));
    if !inferred.signature.expr_ty.is_empty() {
        let of_signature = check(
            BodyPart::Signature,
            &signature_body(db, item),
            &signature_resolution(db, item),
        );
        report.diagnostics.extend(of_signature.diagnostics);
    }
    Arc::new(report)
}
