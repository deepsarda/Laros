//! Two-tier diagnostic aggregation and placement.
//!
//! - [`file_diagnostics`] is the fast per-file path (used by LSP and per-file checks). Currently
//!   it forwards [`front_end_diagnostics`]; Phase 2 milestones add per-file type checking, match
//!   exhaustiveness, and parse-back here.
//! - [`project_and_route_diagnostics`] collects whole-project, route, and non-`.lr` diagnostics
//!   (import cycles, constant cycles, layout fit, project-level config checks, and `bindings/*.ts`).
//! - [`placed_diagnostics`] merges both tiers grouped by target file (including non-`.lr` files
//!   and `Anchor::Project`), applies `@allow(lint, "reason")` suppression, `one_per_line`, and
//!   rename quick fixes, then places and sorts the result.

mod allow;

use std::collections::BTreeMap;
use std::sync::Arc;

use laros_base::{BadUtf8, FilePath};
use laros_diagnostics::{
    Anchor, BodyPart, BodyRef, CommandKind, Diagnostic, Locate, PlacedDiagnostic, messages::S001,
    one_per_line, place_all,
};
use laros_hir::{
    Body, BodyResolution, ItemKind, ProjectModules, check_config, collections_named_elsewhere,
    misplaced_items,
};

use crate::Db;
use crate::inputs::{FilePathId, ItemId, SourceFile};
use crate::laros_file::{LarosFile, laros_files};
use crate::locate::DbLocate;

use super::files::{file_at, line_map};
use super::hir::{
    body, body_resolution, file_items, file_scope_errors, signature_body, signature_resolution,
};
use super::names_elsewhere::diagnostics_in_project;
use super::project::project_modules;
use super::renames::give_renames;
use super::syntax::{file_kind, validate};
use super::types::decl_checks;
use allow::suppress_allowed;
pub use allow::suppress_allowed as suppress_allowed_diagnostics;

/// Collects every front-end diagnostic of `file`, unplaced, in stage order: how its bytes read
/// (`S001`), `file_kind`, `validate` (lexer, parser and structural checks),
/// `file_scope_errors`, `collections_named_elsewhere`, `misplaced_items`, then each declaration's
/// `body` (`S094`), `body_resolution` and `signature_resolution`, and `check_config`.
///
/// Each stage's anchors name their nodes by id, so this list backdates across edits that move
/// code without changing it; [`crate::DbLocate`] places them when they're printed.
#[salsa::tracked(returns(clone))]
pub(crate) fn front_end_diagnostics(db: &dyn Db, file: SourceFile) -> Arc<[Diagnostic]> {
    let mut out: Vec<Diagnostic> = Vec::new();

    // 0. A file that isn't valid UTF-8, read with each broken sequence as U+FFFD (`S001`).
    if let Some(bad) = file.bad_utf8(db) {
        out.push(bad_utf8_diagnostic(file.path(db), bad));
    }

    // 1. The file's name and folder (`F014` to `F020`).
    out.extend(file_kind(db, file).diagnostics.iter().cloned());

    // 2. Syntax & structural validation diagnostics.
    out.extend(validate(db, file).iter().cloned());

    // 3. File-scope import & duplicate-declaration diagnostics. A collection's name is one of
    // the project's too, so only a content file reads the others' collections.
    let tree = file_items(db, file);
    out.extend(file_scope_errors(db, file).iter().cloned());
    if ProjectModules::is_content_file(file.path(db)) {
        out.extend(collections_named_elsewhere(&tree, &project_modules(db)));
    }

    // 4. What the file holds and what it lacks, by its kind (`F057` to `F060`).
    out.extend(misplaced_items(file.path(db), &file_kind(db, file), &tree));

    // 5. Per-item body & signature-body diagnostics.
    for item in tree.all_items() {
        let item_id = ItemId::new(db, item.key.clone());
        let block = BodyRef {
            item: item.key.clone(),
            part: BodyPart::Block,
        };
        push_body_diagnostics(
            &block,
            &body(db, item_id),
            &body_resolution(db, item_id),
            &mut out,
        );
        push_body_diagnostics(
            &BodyRef {
                item: item.key.clone(),
                part: BodyPart::Signature,
            },
            &signature_body(db, item_id),
            &signature_resolution(db, item_id),
            &mut out,
        );
    }

    // 6. The config's settings. What the check settles, name lookup has no error about.
    for item in tree
        .items
        .iter()
        .filter(|item| item.kind() == ItemKind::Config)
    {
        let item_id = ItemId::new(db, item.key.clone());
        let check = check_config(
            item,
            &body(db, item_id),
            &signature_body(db, item_id),
            &body_resolution(db, item_id),
        );
        out.retain(|error| !check.settled.contains(&error.anchor));
        out.extend(check.errors);
    }

    out.into()
}

/// Fast per-file diagnostic tier (for LSP and single-file checks).
///
/// Combines [`front_end_diagnostics`] with declaration-level type checks (`decl_checks`).
#[salsa::tracked(returns(clone))]
pub(crate) fn file_diagnostics(db: &dyn Db, file: SourceFile) -> Arc<[Diagnostic]> {
    let front_end = front_end_diagnostics(db, file);
    let tree = file_items(db, file);
    let mut out = front_end.to_vec();
    for item in tree.all_items() {
        let item_id = ItemId::new(db, item.key.clone());
        out.extend(decl_checks(db, item_id).iter().cloned());
    }
    out.into()
}

/// Whole-project, route, and non-`.lr` diagnostic tier (unplaced).
///
/// Currently empty; Phase 2 milestones will populate this with `import_cycles`,
/// `constant_cycles`, `layout_fit`, project-level config checks, and `bindings/*.ts` checks.
#[salsa::tracked(returns(clone))]
pub fn project_and_route_diagnostics(_db: &dyn Db) -> Arc<[Diagnostic]> {
    Arc::from([])
}

/// `S001` for a file that isn't valid UTF-8, at the whole file, with the line of its first bad byte.
fn bad_utf8_diagnostic(file: &FilePath, bad: BadUtf8) -> Diagnostic {
    Diagnostic::new(S001 { line: bad.line }, Anchor::File(file.clone()))
}

/// A body's lowering diagnostics, at their expressions in `at`, then its resolution's.
fn push_body_diagnostics(
    at: &BodyRef,
    body: &Body,
    resolution: &BodyResolution,
    out: &mut Vec<Diagnostic>,
) {
    out.extend(body.diagnostics.iter().map(|bd| bd.in_body(at)));
    out.extend(resolution.diagnostics.iter().cloned());
}

/// Every diagnostic of the project across both tiers, placed and in the order they're printed:
/// the project's first, then each file's by path (including non-`.lr` files), whole-file ones
/// first, then by line and column (API reference → 20.3 Diagnostics, What's printed).
#[must_use]
pub fn placed_diagnostics(db: &dyn Db, command: CommandKind) -> Vec<PlacedDiagnostic> {
    let locate = DbLocate::new(db);
    let mut by_file: BTreeMap<Option<FilePath>, Vec<Diagnostic>> = BTreeMap::new();

    for file in laros_files(db) {
        let diags = diagnostics_in_project(db, file);
        if !diags.is_empty() {
            by_file
                .entry(Some(file.source().path(db).clone()))
                .or_default()
                .extend(diags);
        }
    }

    for diag in project_and_route_diagnostics(db).iter() {
        by_file
            .entry(diag.anchor.file().cloned())
            .or_default()
            .push(diag.clone());
    }

    let mut all: Vec<Diagnostic> = Vec::new();
    for (target_file, diags) in by_file {
        let source = target_file.and_then(|path| file_at(db, FilePathId::new(db, path)));
        all.extend(finalize_file_diagnostics(db, &locate, source, diags));
    }

    place_all(&all, &locate, command)
}

/// The diagnostics of `file` that people see, of [all it has](diagnostics_in_project): `@allow`
/// suppression, [one for a line](one_per_line), and rename quick fixes for names with the wrong
/// first letter. It reads where code stands, so it's no query: only what shows errors asks for it.
#[must_use]
pub fn shown_diagnostics(db: &dyn Db, file: LarosFile) -> Vec<Diagnostic> {
    let locate = DbLocate::new(db);
    finalize_file_diagnostics(
        db,
        &locate,
        Some(file.source()),
        diagnostics_in_project(db, file),
    )
}

/// Applies `@allow` suppression, `one_per_line`, and (for Laros files) rename quick fixes to one
/// file's (or the project's) diagnostics.
fn finalize_file_diagnostics(
    db: &dyn Db,
    locate: &DbLocate<'_>,
    source: Option<SourceFile>,
    mut diags: Vec<Diagnostic>,
) -> Vec<Diagnostic> {
    suppress_allowed(db, &mut diags);
    if diags.is_empty() {
        return diags;
    }
    if let Some(source) = source {
        let lines = line_map(db, source);
        diags = one_per_line(diags, |error| locate.range(&error.anchor), &lines);
        if let Some(laros_file) = source.laros(db) {
            give_renames(db, laros_file, &mut diags);
        }
    }
    diags
}
