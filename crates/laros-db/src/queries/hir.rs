//! HIR lowering, exports, scopes, docs, name resolution, body kinds, and style CSS queries.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use laros_base::{Container, FilePath, Name};
use laros_diagnostics::{BodyPart, BodyRef, Diagnostic, Message, NoteId};
use laros_hir::{
    Body, BodyKinds, BodyOwner, BodyResolution, BodySourceMap, FileExports, FileKind, FileScope,
    ImportTarget, Item, ItemKey, ItemSourceMap, ItemTree, LibraryFile, NamesToOffer,
    ProjectModules, ProjectNames, ProjectView, Signature, StyleCss, classify_file_kind,
    compute_body_kinds, compute_file_exports, docs_for_item, lower_body, lower_item_tree,
    lower_signature_body, mark_lost_parts, resolve_body, resolve_file_scope,
    resolve_signature_body,
};
use laros_types::{error_of_import, package_of, saved_file_of};

use crate::Db;
use crate::inputs::{FilePathId, ItemId, SourceFile};
use crate::laros_file::{self as laros, LarosFile};

use super::files::file_at;
use super::project::{destination_names, project_modules};
use super::syntax::{file_kind, parse, places_of_syntax_errors, validate};
use super::types::{DbDecl, binding_exports, package_exports};

/// The Laros file an item's key names, if it's still in the project (a stale [`ItemId`]
/// outlives the file it named when that file is removed).
fn source_of(db: &dyn Db, key: &ItemKey) -> Option<LarosFile> {
    laros_file_at(db, &key.file)
}

/// The kind of the file an item's key names. It comes from the path alone, so a stale item's is still
/// its file's.
pub(super) fn kind_of_file(db: &dyn Db, key: &ItemKey) -> FileKind {
    // A file of the standard library is in no project, so it isn't looked for in one: a lookup
    // that finds nothing runs again whenever any file comes or goes.
    let in_project = match LibraryFile::at(&key.file) {
        Some(_) => None,
        None => source_of(db, key),
    };
    in_project.map_or_else(
        || classify_file_kind(&key.file).kind,
        |file| file_kind(db, file.source()).kind,
    )
}

/// The file at `path`, when it's in the project and is Laros source.
pub(super) fn laros_file_at(db: &dyn Db, path: &FilePath) -> Option<LarosFile> {
    file_at(db, FilePathId::new(db, path.clone()))?.laros(db)
}

/// The answer for an item whose file or declaration is gone: an empty body and source map.
fn empty_body_pair() -> (Arc<Body>, Arc<BodySourceMap>) {
    let (body, map) = Body::empty_pair();
    (Arc::new(body), Arc::new(map))
}

#[salsa::tracked(returns(clone))]
fn file_items_with_map(db: &dyn Db, file: SourceFile) -> (Arc<ItemTree>, Arc<ItemSourceMap>) {
    let parsed = parse(db, file);
    let path = file.path(db);
    let root = parsed.syntax();
    let (mut tree, smap) = lower_item_tree(path, &root);
    let errors = places_of_syntax_errors(&validate(db, file));
    mark_lost_parts(&mut tree, &smap, &root, errors);
    (Arc::new(tree), Arc::new(smap))
}

/// Position-free [`ItemTree`] for `file` (Compiler → 10. The front end → Name resolution → A file's items, exports and kind).
///
/// Backdates across comment, whitespace, doc-comment, and body-only edits!
#[salsa::tracked(returns(clone))]
pub(crate) fn file_items(db: &dyn Db, file: SourceFile) -> Arc<ItemTree> {
    file_items_with_map(db, file).0
}

/// Source pointer map corresponding to [`file_items`] (kept separate so positions never
/// invalidate downstream queries).
#[salsa::tracked(returns(clone))]
pub(crate) fn file_item_source_map(db: &dyn Db, file: SourceFile) -> Arc<ItemSourceMap> {
    file_items_with_map(db, file).1
}

/// Module export table for `file` (Compiler → 10. The front end → Name resolution → A file's items, exports and kind; Language specification → Modules → What a module shares).
///
/// Backdates across body edits AND signature edits that keep the same exported names & kinds!
#[salsa::tracked(returns(clone))]
pub(crate) fn file_exports(db: &dyn Db, file: SourceFile) -> Arc<FileExports> {
    let fk = file_kind(db, file);
    let items = file_items(db, file);
    Arc::new(compute_file_exports(fk.kind, &items))
}

/// The top-level scope of `file` and its errors, for [`file_scope`] and [`file_scope_errors`].
///
/// Looks files up by exact path through [`file_at`], so adding or removing an unrelated file
/// doesn't run it again. The whole file list is read only when an import names no file, to find
/// the path in another letter case and a near name.
#[salsa::tracked(returns(clone))]
fn file_scope_with_errors(db: &dyn Db, file: SourceFile) -> (Arc<FileScope>, Arc<[Diagnostic]>) {
    let path = file.path(db);
    let fk = file_kind(db, file);
    let tree = file_items(db, file);
    let (scope, errors) = resolve_file_scope(path, fk.kind, &tree, &DbProject { db });
    (Arc::new(scope), errors.into())
}

/// Resolved top-level scope of `file` (Compiler → 10. The front end → Name resolution →
/// Imports).
///
/// Backdates when only an error's text changes: an import that names no file still declares its
/// names, so the bodies that use them resolve as before.
#[salsa::tracked(returns(clone))]
pub(crate) fn file_scope(db: &dyn Db, file: SourceFile) -> Arc<FileScope> {
    file_scope_with_errors(db, file).0
}

/// The errors of [`file_scope`], kept apart from its names: those of the imports and of names
/// declared twice.
#[salsa::tracked(returns(clone))]
pub(crate) fn file_scope_errors(db: &dyn Db, file: SourceFile) -> Arc<[Diagnostic]> {
    file_scope_with_errors(db, file).1
}

/// One declaration, out of the [`file_items`] of its file. `None` if it's gone.
///
/// Firewall: comes out equal when only others of the file change. A query about one declaration reads this,
/// and never the whole file's.
#[salsa::tracked(returns(clone))]
pub fn item<'db>(db: &'db dyn Db, id: ItemId<'db>) -> Option<Arc<Item>> {
    let key = id.key(db);
    let items = laros::file_items(db, source_of(db, key)?);
    items.find_item(key).cloned().map(Arc::new)
}

/// The names a use of a case may have ([`names_of_cases`](laros_hir::UnionSig::names_of_cases)), of the
/// unions `file` declares or imports.
#[salsa::tracked(returns(clone))]
fn own_cases(db: &dyn Db, file: SourceFile) -> Arc<BTreeSet<Name>> {
    let mut cases = BTreeSet::new();
    for union in file_scope(db, file).unions() {
        if let Some(union) = item(db, ItemId::new(db, union.clone()))
            && let Signature::Union(sig) = &union.signature
        {
            cases.extend(sig.names_of_cases());
        }
    }
    Arc::new(cases)
}

/// What `self` has in `function`, one of an `impl` ([`ItemTree::members_of`]). Apart from its file's items, so
/// an edit of another declaration there resolves no body that asks for it again.
#[salsa::tracked(returns(clone))]
fn members_of_self<'db>(db: &'db dyn Db, function: ItemId<'db>) -> Arc<BTreeMap<Name, NoteId>> {
    let key = function.key(db);
    let (Some(file), Some(Container::Impl(of))) = (source_of(db, key), &key.container) else {
        return Arc::default();
    };
    Arc::new(laros::file_items(db, file).members_of(of.type_name()))
}

/// What the names `file` declares and imports offer one that's found nowhere. Its bodies ask only
/// when they have such a name, and share the answer.
#[salsa::tracked(returns(clone))]
fn names_to_offer(db: &dyn Db, file: SourceFile) -> Arc<NamesToOffer> {
    Arc::new(NamesToOffer::of(&file_scope(db, file)))
}

/// The project as [`file_scope`] reads it, through queries.
struct DbProject<'db> {
    db: &'db dyn Db,
}

impl ProjectView for DbProject<'_> {
    fn has_file(&self, path: &FilePath) -> bool {
        file_at(self.db, FilePathId::new(self.db, path.clone())).is_some()
    }

    fn all_files(&self) -> Vec<FilePath> {
        let files = self.db.file_list().files(self.db);
        files.iter().map(|sf| sf.path(self.db).clone()).collect()
    }

    fn exports_of(&self, path: &FilePath) -> Option<Arc<FileExports>> {
        let file = laros_file_at(self.db, path)?;
        Some(laros::file_exports(self.db, file))
    }

    fn unreadable_package<'p>(&self, path: &'p str) -> Option<&'p str> {
        let saved = file_at(self.db, FilePathId::new(self.db, saved_file_of(path)?))?;
        let is_read = package_exports(self.db, saved).is_some();
        (!is_read).then(|| package_of(path))
    }

    fn broken_line_of(&self, path: &FilePath) -> Option<u32> {
        let file = file_at(self.db, FilePathId::new(self.db, path.clone()))?;
        Some(binding_exports(self.db, file).err()?.line)
    }

    fn error_of_import(
        &self,
        target: &ImportTarget,
        name: &Name,
        local: &Name,
    ) -> Option<(Message, Option<Name>)> {
        error_of_import(&DbDecl { db: self.db }, target, name, Some(local))
    }
}

/// The project as the resolution of a body of `file` reads it. Each answer is a query of its own,
/// read only when the code names something it settles: a new `db/` file resolves again just the
/// bodies that name `db`, `content` or `env`.
struct ProjectOf<'db> {
    db: &'db dyn Db,
    file: LarosFile,
    /// The declaration the body is of.
    item: ItemId<'db>,
}

impl ProjectNames for ProjectOf<'_> {
    fn modules(&self) -> Arc<ProjectModules> {
        project_modules(self.db)
    }

    fn destination_names(&self) -> Option<Arc<BTreeSet<Name>>> {
        destination_names(self.db)
    }

    fn shared_by(&self, path: &FilePath) -> Option<Arc<FileExports>> {
        DbProject { db: self.db }.exports_of(path)
    }

    fn error_of_name_in(
        &self,
        target: &ImportTarget,
        name: &Name,
    ) -> Option<(Message, Option<Name>)> {
        error_of_import(&DbDecl { db: self.db }, target, name, None)
    }

    fn own_cases(&self) -> Arc<BTreeSet<Name>> {
        own_cases(self.db, self.file.source())
    }

    fn members_of_self(&self) -> Arc<BTreeMap<Name, NoteId>> {
        members_of_self(self.db, self.item)
    }

    fn signature(&self) -> Option<Arc<Body>> {
        Some(signature_body(self.db, self.item))
    }

    fn names_to_offer(&self, _scope: &FileScope) -> Arc<NamesToOffer> {
        names_to_offer(self.db, self.file.source())
    }
}

/// Documentation comment directly above `item`, on lines of its own, kept separate from [`file_items`] so
/// editing a comment rebuilds only hover (Compiler → 10. The front end → Name resolution → A file's items, exports and kind: `docs(item)`).
#[salsa::tracked(returns(clone))]
pub fn docs<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Option<Arc<str>> {
    let key = item.key(db);
    let file = source_of(db, key)?;
    let parsed = laros::parse(db, file);
    let ptr = laros::file_item_source_map(db, file).item_ptr(key)?;
    docs_for_item(&parsed.syntax(), &ptr).map(Arc::from)
}

/// Lowers one of `key`'s two bodies with `lower`, from its declaration's node in the current
/// tree. A declaration that's gone, or whose node owns no body, has an empty pair.
fn lower_item_body(
    db: &dyn Db,
    key: &ItemKey,
    lower: fn(&BodyOwner, &[Name]) -> (Body, BodySourceMap),
) -> (Arc<Body>, Arc<BodySourceMap>) {
    let lowered = source_of(db, key).and_then(|file| {
        let items = laros::file_item_source_map(db, file);
        let node = items
            .item_ptr(key)?
            .to_node(&laros::parse(db, file).syntax());
        Some(lower(&BodyOwner::cast(node)?, items.refused_around(key)))
    });
    lowered.map_or_else(empty_body_pair, |(body, map)| {
        (Arc::new(body), Arc::new(map))
    })
}

#[salsa::tracked(returns(clone))]
fn lowered_body_pair<'db>(db: &'db dyn Db, item: ItemId<'db>) -> (Arc<Body>, Arc<BodySourceMap>) {
    lower_item_body(db, item.key(db), lower_body)
}

/// Position-free HIR [`Body`] for `item` (Compiler → 10. The front end → Bodies).
///
/// Backdates across comments, blank lines, and edits to other declarations!
#[salsa::tracked(returns(clone))]
pub fn body<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<Body> {
    lowered_body_pair(db, item).0
}

/// Source pointer map for [`body`], read only by diagnostics and editor hover/goto
/// (Compiler → 10. The front end → Bodies).
#[salsa::tracked(returns(clone))]
pub fn body_source_map<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<BodySourceMap> {
    lowered_body_pair(db, item).1
}

#[salsa::tracked(returns(clone))]
fn lowered_signature_body_pair<'db>(
    db: &'db dyn Db,
    item: ItemId<'db>,
) -> (Arc<Body>, Arc<BodySourceMap>) {
    lower_item_body(db, item.key(db), lower_signature_body)
}

/// Position-free signature [`Body`]: attribute arguments, parameters' and fields' defaults, and
/// the types the signature writes (Compiler → 10. The front end → Bodies).
#[salsa::tracked(returns(clone))]
pub fn signature_body<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<Body> {
    lowered_signature_body_pair(db, item).0
}

/// Source pointer map for [`signature_body`].
#[salsa::tracked(returns(clone))]
pub fn signature_body_source_map<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<BodySourceMap> {
    lowered_signature_body_pair(db, item).1
}

/// Position-free name resolution for `item`'s body (Compiler → 10. The front end → Name resolution → Scopes inside a body).
///
/// Reads ONLY position-free inputs (`body`, `file_kind`, `file_scope`, and what [`ProjectOf`]
/// answers for the names in the body that need the rest of the project), so comment and
/// whitespace edits NEVER re-execute `body_resolution`!
#[salsa::tracked(returns(clone))]
pub fn body_resolution<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<BodyResolution> {
    let key = item.key(db);
    let Some(file) = source_of(db, key) else {
        return Arc::new(BodyResolution::default());
    };
    let fk = file_kind(db, file.source());
    let scope = laros::file_scope(db, file);
    let b = body(db, item);
    let project = ProjectOf { db, file, item };
    Arc::new(resolve_body(key, fk.kind, &b, &scope, &project))
}

/// Position-free name resolution for `item`'s signature body: its attribute arguments, defaults
/// and written types. It reads the same inputs as [`body_resolution`].
#[salsa::tracked(returns(clone))]
pub fn signature_resolution<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<BodyResolution> {
    let key = item.key(db);
    let Some(file) = source_of(db, key) else {
        return Arc::new(BodyResolution::default());
    };
    let fk = file_kind(db, file.source());
    let scope = laros::file_scope(db, file);
    let sb = signature_body(db, item);
    let project = ProjectOf { db, file, item };
    Arc::new(resolve_signature_body(key, fk.kind, &sb, &scope, &project))
}

/// One of an item's two bodies, for what goes through both. Neither query runs until it's asked for.
pub(super) struct ItemBody<'db> {
    db: &'db dyn Db,
    item: ItemId<'db>,
    /// Which one it is, for the anchors in it.
    pub(super) at: BodyRef,
}

impl<'db> ItemBody<'db> {
    pub(super) fn new(db: &'db dyn Db, at: BodyRef) -> Self {
        let item = ItemId::new(db, at.item.clone());
        Self { db, item, at }
    }

    /// [`body`] or [`signature_body`].
    pub(super) fn body(&self) -> Arc<Body> {
        match self.at.part {
            BodyPart::Block => body(self.db, self.item),
            BodyPart::Signature => signature_body(self.db, self.item),
        }
    }

    /// [`body_resolution`] or [`signature_resolution`].
    pub(super) fn resolution(&self) -> Arc<BodyResolution> {
        match self.at.part {
            BodyPart::Block => body_resolution(self.db, self.item),
            BodyPart::Signature => signature_resolution(self.db, self.item),
        }
    }
}

/// The two bodies of `item`: its block's, then its signature's.
pub(super) fn bodies_of<'db>(db: &'db dyn Db, item: &ItemKey) -> [ItemBody<'db>; 2] {
    [BodyPart::Block, BodyPart::Signature].map(|part| {
        let item = item.clone();
        ItemBody::new(db, BodyRef { item, part })
    })
}

/// Execution kind (`WaitedCalls`, `Lifetime`, `Test`) for `item`'s root and inner bodies
/// (Compiler → 10. The front end → Queries, and what an edit rebuilds).
#[salsa::tracked(returns(clone))]
pub fn body_kinds<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Arc<BodyKinds> {
    let key = item.key(db);
    let fk = kind_of_file(db, key);
    let b = body(db, item);
    let res = body_resolution(db, item);

    Arc::new(compute_body_kinds(key.kind, fk, &b, &res))
}

/// Extracted CSS and file-offset map for `item`'s `style { ... }` block (Compiler → 10. The front end → Queries, and what an edit rebuilds).
#[salsa::tracked(returns(clone))]
pub fn style_css<'db>(db: &'db dyn Db, item: ItemId<'db>) -> Option<Arc<StyleCss>> {
    let key = item.key(db);
    let file = source_of(db, key)?;
    let parsed = laros::parse(db, file);
    let smap = body_source_map(db, item);
    let (_, style_ptr) = smap.style_map.iter().next()?;
    let style_node = style_ptr.to_node(&parsed.syntax());
    StyleCss::try_from_node(&style_node).map(Arc::new)
}
