//! Two-tier diagnostic aggregation and placement.
//!
//! - [`file_diagnostics`] is the fast per-file path (used by LSP and per-file checks):
//!   [`front_end_diagnostics`], then of each declaration its [`decl_checks`], the types in its bodies
//!   ([`infer`]), its `match`es ([`match_report`]), and its markup ([`parse_back`] and [`fit_checks`]).
//! - [`project_and_route_diagnostics`] collects whole-project, route, and non-`.lr` diagnostics
//!   (what an app has twice and may have only once, two things for one address, links that lead nowhere, pages that
//!   don't fit into their layouts, constant cycles, project-level config checks, and `bindings/*.ts`).
//! - [`placed_diagnostics`] merges both tiers grouped by target file (including non-`.lr` files
//!   and `Anchor::Project`), applies `@allow(lint, "reason")` suppression, `one_per_line`, and
//!   rename quick fixes, then places and sorts the result.

mod allow;

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use laros_base::{BadUtf8, FilePath};
use laros_diagnostics::{
    Anchor, CommandKind, Diagnostic, Locate, PlacedDiagnostic, messages::S001, one_per_line,
    place_all,
};
use laros_hir::{
    ItemKey, ItemKind, ProjectModules, check_config, collections_named_elsewhere, misplaced_items,
};

use laros_types::keys_in_source;

use crate::Db;
use crate::inputs::{FilePathId, ItemId, SourceFile};
use crate::laros_file::{LarosFile, laros_files};
use crate::locate::DbLocate;

use super::files::{file_at, line_map};
use super::graph::calls::constant_cycles;
use super::graph::routes::{RouteId, layout_fit, link_checks, route_table};
use super::hir::{
    bodies_of, body, body_resolution, file_item_source_map, file_items, file_scope_errors,
    signature_body,
};
use super::markup::{fit_checks, parse_back};
use super::names_elsewhere::diagnostics_in_project;
use super::project::project_modules;
use super::renames::give_renames;
use super::syntax::{file_kind, places_of_syntax_errors, validate};
use super::types::{DbDecl, decl_checks, infer, match_report, once_per_app};
use super::types_of_params::give_types;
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
    for body in tree.all_items().flat_map(|item| bodies_of(db, &item.key)) {
        let lowered = body.body();
        let of_lowering = lowered.diagnostics.iter();
        out.extend(of_lowering.map(|error| error.in_body(&body.at)));
        out.extend(body.resolution().diagnostics.iter().cloned());
        out.extend(keys_in_source(&lowered, &body.at));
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
/// Combines [`front_end_diagnostics`] with what the types and the markup of each declaration have wrong, in the
/// order of the declarations. The types in a body wait until its declaration [is written right](written_wrong).
/// The types also settle some names that name lookup found nowhere, whose errors go.
#[salsa::tracked(returns(clone))]
pub(crate) fn file_diagnostics(db: &dyn Db, file: SourceFile) -> Arc<[Diagnostic]> {
    let front_end = front_end_diagnostics(db, file);
    let tree = file_items(db, file);
    let wrong = written_wrong(db, file, &front_end);
    let mut out = front_end.to_vec();
    for item in tree.all_items() {
        let item_id = ItemId::new(db, item.key.clone());
        out.extend(decl_checks(db, item_id).iter().cloned());
        let types = infer(db, item_id);
        for name in types.block.settled.iter().chain(&types.signature.settled) {
            out.retain(|error| error.anchor != *name);
        }
        if !wrong.contains(&item.key) {
            out.extend(types.diagnostics.iter().cloned());
            out.extend(match_report(db, item_id).diagnostics.iter().cloned());
        }
        out.extend(parse_back(db, item_id).iter().cloned());
        out.extend(fit_checks(db, item_id).iter().cloned());
    }
    out.into()
}

/// The declarations of `file` with one of the syntax errors in `found`. What the types say there may only follow from
/// it: in `let amount = 0`, `amount` is no variable.
pub(super) fn written_wrong(
    db: &dyn Db,
    file: SourceFile,
    found: &[Diagnostic],
) -> HashSet<ItemKey> {
    let errors = found.iter().filter(|error| error.code().is_syntax());
    let in_an_item = errors.filter_map(|error| match &error.anchor {
        Anchor::Item { item, .. } => Some(item.clone()),
        Anchor::Body { body, .. } => Some(body.item.clone()),
        Anchor::Syntax { .. }
        | Anchor::Text { .. }
        | Anchor::Import { .. }
        | Anchor::File(_)
        | Anchor::Project => None,
    });
    let mut wrong: HashSet<ItemKey> = in_an_item.collect();
    let places = places_of_syntax_errors(found);
    // Reading the map only here keeps an edit that moves the code of a file without one cheap.
    if !places.is_empty() {
        let map = file_item_source_map(db, file);
        wrong.extend(map.items_around(&places).into_iter().cloned());
    }
    wrong
}

/// Whole-project, route, and non-`.lr` diagnostic tier (unplaced).
///
/// So far, what an app has twice and may have only once, providers that need each other, two things that answer one address, links that lead nowhere,
/// pages that don't fit into their layouts, and constants that need themselves. It's also the place for project-level
/// config checks, and `bindings/*.ts` checks.
#[salsa::tracked(returns(clone))]
pub fn project_and_route_diagnostics(db: &dyn Db) -> Arc<[Diagnostic]> {
    let twice = once_per_app(db);
    let routes = route_table(db);
    let constants = constant_cycles(db);
    let mut all: Vec<Diagnostic> = twice.repeated.to_vec();
    all.extend(twice.circles(&DbDecl { db }));
    all.extend(routes.diagnostics.iter().cloned());
    all.extend(constants.iter().cloned());
    for route in &routes.routes {
        let page = ItemId::new(db, route.page.clone());
        for error in &*layout_fit(db, RouteId::new(db, page)) {
            // What doesn't fit of a layout is found on each route that has it.
            if !all.contains(error) {
                all.push(error.clone());
            }
        }
    }
    for file in laros_files(db) {
        let tree = file_items(db, file.source());
        for item in tree.all_items() {
            let item = ItemId::new(db, item.key.clone());
            all.extend(link_checks(db, item).iter().cloned());
        }
    }
    all.into()
}

/// `S001` for a file that isn't valid UTF-8, at the whole file, with the line of its first bad byte.
fn bad_utf8_diagnostic(file: &FilePath, bad: BadUtf8) -> Diagnostic {
    Diagnostic::new(S001 { line: bad.line }, Anchor::File(file.clone()))
}

/// Every diagnostic of the project across both tiers, placed and in the order they're printed:
/// the project's first, then each file's by path (including non-`.lr` files), whole-file ones
/// first, then by line and column (API reference → 20.3 Diagnostics, What's printed).
#[must_use]
pub fn placed_diagnostics(db: &dyn Db, command: CommandKind) -> Vec<PlacedDiagnostic> {
    place_all(&shown_in_project(db), &DbLocate::new(db), command)
}

/// The diagnostics of the whole project that people see, across both tiers.
#[must_use]
pub fn shown_in_project(db: &dyn Db) -> Vec<Diagnostic> {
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
    all
}

/// The diagnostics of `file` that people see: those that [`shown_in_project`] has for it. It reads where code stands,
/// so it's no query: only what shows errors asks for it.
#[must_use]
pub fn shown_diagnostics(db: &dyn Db, file: LarosFile) -> Vec<Diagnostic> {
    let path = file.source().path(db);
    let mut found = diagnostics_in_project(db, file);
    for error in project_and_route_diagnostics(db).iter() {
        if error.anchor.file() == Some(path) {
            found.push(error.clone());
        }
    }
    as_shown(db, file, found)
}

/// What people see of `found` in `file`: `@allow` suppression, [one for a line](one_per_line), and rename
/// quick fixes for names with the wrong first letter.
#[must_use]
pub fn as_shown(db: &dyn Db, file: LarosFile, found: Vec<Diagnostic>) -> Vec<Diagnostic> {
    finalize_file_diagnostics(db, &DbLocate::new(db), Some(file.source()), found)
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
            give_types(db, laros_file, &mut diags);
        }
    }
    diags
}
