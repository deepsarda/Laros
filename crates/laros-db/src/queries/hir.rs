//! HIR lowering, exports, scopes, docs, name resolution, body kinds, and style CSS queries.

use std::collections::BTreeMap;
use std::sync::Arc;

use laros_base::FilePath;
use laros_hir::{
    Body, BodyKinds, BodyResolution, BodySourceMap, FileExports, FileKind, FileScope,
    ItemSourceMap, ItemTree, ProjectModules, StyleCss, compute_body_kinds, compute_file_exports,
    docs_for_item, lower_body, lower_item_tree, lower_signature_body, resolve_body,
    resolve_file_scope_with_lookup, resolve_signature_body,
};
use laros_syntax::SyntaxKind;
use salsa::Database as SalsaDatabase;

use crate::inputs::{FileList, FilePathId, ItemId, SourceFile};

use super::syntax::{file_at, file_kind, parse};

#[salsa::tracked(returns(clone))]
fn file_items_with_map(
    db: &dyn SalsaDatabase,
    file: SourceFile,
) -> (Arc<ItemTree>, Arc<ItemSourceMap>) {
    let parsed = parse(db, file);
    let path = file.path(db);
    let (tree, smap) = lower_item_tree(path, &parsed.syntax());
    (Arc::new(tree), Arc::new(smap))
}

/// Position-free [`ItemTree`] for `file` (`docs/design.md:28650, 28961`).
///
/// Backdates across comment, whitespace, doc-comment, and body-only edits!
#[salsa::tracked(returns(clone))]
pub fn file_items(db: &dyn SalsaDatabase, file: SourceFile) -> Arc<ItemTree> {
    file_items_with_map(db, file).0
}

/// Source pointer map corresponding to [`file_items`] (kept separate so positions never
/// invalidate downstream queries).
#[salsa::tracked(returns(clone))]
pub fn file_item_source_map(db: &dyn SalsaDatabase, file: SourceFile) -> Arc<ItemSourceMap> {
    file_items_with_map(db, file).1
}

/// Module export table for `file` (`docs/design.md:28651, 28962`).
///
/// Backdates across body edits AND signature edits that keep the same exported names & kinds!
#[salsa::tracked(returns(clone))]
pub fn file_exports(db: &dyn SalsaDatabase, file: SourceFile) -> Arc<FileExports> {
    let fk = file_kind(db, file);
    let items = file_items(db, file);
    Arc::new(compute_file_exports(fk.kind, &items))
}

/// Resolved top-level scope of `file` (`docs/design.md:28678-28708, 28965`).
///
/// Uses [`file_at`] for exact-case import lookups so adding/removing unrelated files
/// backdates cleanly without re-running `file_scope`!
#[salsa::tracked(returns(clone))]
pub fn file_scope(db: &dyn SalsaDatabase, file_list: FileList, file: SourceFile) -> Arc<FileScope> {
    let path = file.path(db);
    let fk = file_kind(db, file);
    let tree = file_items(db, file);

    let scope = resolve_file_scope_with_lookup(
        path,
        fk.kind,
        &tree,
        |target| {
            let pid = FilePathId::new(db, target.clone());
            file_at(db, file_list, pid).is_some()
        },
        || {
            file_list
                .files(db)
                .iter()
                .map(|sf| sf.path(db).clone())
                .collect()
        },
        |target| {
            let pid = FilePathId::new(db, target.clone());
            file_at(db, file_list, pid).map(|sf| file_exports(db, sf))
        },
    );
    Arc::new(scope)
}

/// Project-generated standard modules (`db`, `content`, `env`) (`docs/design.md:28704, 28966`).
#[salsa::tracked(returns(clone))]
pub fn project_modules(db: &dyn SalsaDatabase, file_list: FileList) -> Arc<ProjectModules> {
    let files = file_list.files(db);
    let paths: Vec<FilePath> = files.iter().map(|sf| sf.path(db).clone()).collect();
    let mut relevant_trees: BTreeMap<FilePath, Arc<ItemTree>> = BTreeMap::new();

    for &sf in files.iter() {
        let fk = file_kind(db, sf);
        if matches!(
            fk.kind,
            FileKind::Database | FileKind::Content | FileKind::Config
        ) {
            relevant_trees.insert(sf.path(db).clone(), file_items(db, sf));
        }
    }

    let modules = ProjectModules::build(&paths, |p| relevant_trees.get(p).map(Arc::as_ref));
    Arc::new(modules)
}

/// Documentation comment immediately above `item`, kept separate from [`file_items`] so
/// editing a comment rebuilds only hover (`docs/design.md:28652, 28967`).
#[salsa::tracked(returns(clone))]
pub fn docs<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    item: ItemId<'db>,
) -> Option<Arc<str>> {
    let key = item.key(db);
    let pid = FilePathId::new(db, key.file.clone());
    let sf = file_at(db, file_list, pid)?;
    let parsed = parse(db, sf);
    let smap = file_item_source_map(db, sf);
    let ptr = smap.item_ptr(key)?;
    docs_for_item(&parsed.syntax(), &ptr).map(Arc::from)
}

#[salsa::tracked(returns(clone))]
fn lowered_body_pair<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    item: ItemId<'db>,
) -> (Arc<Body>, Arc<BodySourceMap>) {
    let key = item.key(db);
    let pid = FilePathId::new(db, key.file.clone());
    let Some(sf) = file_at(db, file_list, pid) else {
        let (b, m) = Body::empty_pair();
        return (Arc::new(b), Arc::new(m));
    };
    let parsed = parse(db, sf);
    let tree = file_items(db, sf);
    let smap = file_item_source_map(db, sf);
    let Some(item_data) = tree.find_item(key) else {
        let (b, m) = Body::empty_pair();
        return (Arc::new(b), Arc::new(m));
    };
    let Some(ptr) = smap.item_ptr(key) else {
        let (b, m) = Body::empty_pair();
        return (Arc::new(b), Arc::new(m));
    };
    let decl_node = ptr.to_node(&parsed.syntax());
    let (b, m) = lower_body(
        item_data.kind,
        &decl_node,
        item_data.signature.is_void_return,
    );
    (Arc::new(b), Arc::new(m))
}

/// Position-free HIR [`Body`] for `item` (`docs/design.md:28925, 28968`).
///
/// Backdates across comments, blank lines, and edits to other declarations!
#[salsa::tracked(returns(clone))]
pub fn body<'db>(db: &'db dyn SalsaDatabase, file_list: FileList, item: ItemId<'db>) -> Arc<Body> {
    lowered_body_pair(db, file_list, item).0
}

/// Source pointer map for [`body`], read only by diagnostics and editor hover/goto
/// (`docs/design.md:28925, 28970`).
#[salsa::tracked(returns(clone))]
pub fn body_source_map<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    item: ItemId<'db>,
) -> Arc<BodySourceMap> {
    lowered_body_pair(db, file_list, item).1
}

#[salsa::tracked(returns(clone))]
fn lowered_signature_body_pair<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    item: ItemId<'db>,
) -> (Arc<Body>, Arc<BodySourceMap>) {
    let key = item.key(db);
    let pid = FilePathId::new(db, key.file.clone());
    let Some(sf) = file_at(db, file_list, pid) else {
        let (b, m) = Body::empty_pair();
        return (Arc::new(b), Arc::new(m));
    };
    let parsed = parse(db, sf);
    let smap = file_item_source_map(db, sf);
    let Some(ptr) = smap.item_ptr(key) else {
        let (b, m) = Body::empty_pair();
        return (Arc::new(b), Arc::new(m));
    };
    let decl_node = ptr.to_node(&parsed.syntax());
    let (b, m) = lower_signature_body(key.kind, &decl_node);
    (Arc::new(b), Arc::new(m))
}

/// Position-free signature [`Body`] (attribute arguments, parameter/field defaults)
/// (`docs/design.md:28908-28920, 28969`).
#[salsa::tracked(returns(clone))]
pub fn signature_body<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    item: ItemId<'db>,
) -> Arc<Body> {
    lowered_signature_body_pair(db, file_list, item).0
}

/// Source pointer map for [`signature_body`].
#[salsa::tracked(returns(clone))]
pub fn signature_body_source_map<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    item: ItemId<'db>,
) -> Arc<BodySourceMap> {
    lowered_signature_body_pair(db, file_list, item).1
}

/// Position-free name resolution for `item`'s body (`docs/design.md:28771, 28971`).
///
/// Reads ONLY position-free inputs (`body`, `file_kind`, `file_scope`), so comment and
/// whitespace edits NEVER re-execute `body_resolution`!
#[salsa::tracked(returns(clone))]
pub fn body_resolution<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    item: ItemId<'db>,
) -> Arc<BodyResolution> {
    let key = item.key(db);
    let pid = FilePathId::new(db, key.file.clone());
    let Some(sf) = file_at(db, file_list, pid) else {
        return Arc::new(BodyResolution::default());
    };
    let fk = file_kind(db, sf);
    let scope = file_scope(db, file_list, sf);
    let b = body(db, file_list, item);
    Arc::new(resolve_body(key.kind, fk.kind, &b, &scope))
}

/// Position-free name resolution for `item`'s signature body (attribute arguments & defaults).
#[salsa::tracked(returns(clone))]
pub fn signature_resolution<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    item: ItemId<'db>,
) -> Arc<BodyResolution> {
    let key = item.key(db);
    let pid = FilePathId::new(db, key.file.clone());
    let Some(sf) = file_at(db, file_list, pid) else {
        return Arc::new(BodyResolution::default());
    };
    let fk = file_kind(db, sf);
    let scope = file_scope(db, file_list, sf);
    let sb = signature_body(db, file_list, item);
    Arc::new(resolve_signature_body(key.kind, fk.kind, &sb, &scope))
}

/// Execution kind (`WaitedCalls`, `Lifetime`, `Test`) for `item`'s root and inner bodies
/// (`docs/design.md:28923, 28972`).
#[salsa::tracked(returns(clone))]
pub fn body_kinds<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    item: ItemId<'db>,
) -> Arc<BodyKinds> {
    let key = item.key(db);
    let pid = FilePathId::new(db, key.file.clone());
    let fk = file_at(db, file_list, pid)
        .map(|sf| file_kind(db, sf).kind)
        .unwrap_or(FileKind::Ordinary);
    let b = body(db, file_list, item);
    let res = body_resolution(db, file_list, item);
    Arc::new(compute_body_kinds(key.kind, fk, &b, &res))
}

/// Extracted CSS and file-offset map for `item`'s `style { ... }` block (`docs/design.md:28973`).
#[salsa::tracked(returns(clone))]
pub fn style_css<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    item: ItemId<'db>,
) -> Option<Arc<StyleCss>> {
    let key = item.key(db);
    let pid = FilePathId::new(db, key.file.clone());
    let sf = file_at(db, file_list, pid)?;
    let parsed = parse(db, sf);
    let smap = body_source_map(db, file_list, item);
    let (_, style_ptr) = smap.style_map.iter().next()?;
    let style_node = style_ptr.to_node(&parsed.syntax());
    if style_node.kind() != SyntaxKind::STYLE_BLOCK {
        return None;
    }
    Some(Arc::new(StyleCss::from_style_block(&style_node)))
}
