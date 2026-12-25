//! Front-end diagnostic aggregation: collects each stage's position-free diagnostics for one
//! file, in the one shape every stage reports.

use std::sync::Arc;

use laros_base::{BadUtf8, TextRange};
use laros_diagnostics::{
    Anchor, Arg, BodyPart, BodyRef, Code, CommandKind, Diagnostic, Locate, PlacedDiagnostic,
    one_per_line, place_all,
};
use laros_hir::{
    Body, BodyResolution, BodySourceMap, ItemKind, ProjectModules, calls_of_statements,
    check_config, collections_named_elsewhere, misplaced_items,
};

use crate::Db;
use crate::inputs::{ItemId, SourceFile};
use crate::laros_file::{self as laros, LarosFile, laros_files};
use crate::locate::DbLocate;

use super::files::line_map;
use super::hir::{
    body, body_resolution, body_source_map, file_items, file_scope_errors, signature_body,
    signature_body_source_map, signature_resolution,
};
use super::project::project_modules;
use super::syntax::{file_kind, parse, validate};

/// Collects every front-end diagnostic of `file`, unplaced, in stage order: how its bytes read
/// (`S001`), `file_kind`, `validate` (lexer, parser and structural checks),
/// `file_scope_errors`, `misplaced_items`, then each declaration's `body` (`S030`),
/// `body_resolution` and `signature_resolution`.
///
/// One in [the head of a lambda](heads_of_replaced_lambdas) that goes with its call
/// [repeats](Diagnostic::repeats) the call's.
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
        let check = check_config(item, &body(db, item_id), &body_resolution(db, item_id));
        out.retain(|error| !check.settled.contains(&error.anchor));
        out.extend(check.errors);
    }

    // The head of a lambda that no function takes goes with the call.
    let heads = heads_of_replaced_lambdas(db, file);
    if !heads.is_empty() {
        let locate = DbLocate::new(db);
        let is_in_one = |error: &Diagnostic| {
            let range = locate.range(&error.anchor);
            range.is_some_and(|range| heads.iter().any(|head| head.contains_range(range)))
        };
        for error in &mut out {
            error.repeats |= is_in_one(error);
        }
    }
    out.into()
}

/// Where the lambdas in `file` that are given to a call which a statement stands for have what
/// stands before their bodies ([`calls_of_statements`]). The error about the call covers that. In a file
/// with no such call, nothing here reads where code stands.
fn heads_of_replaced_lambdas(db: &dyn Db, file: SourceFile) -> Vec<TextRange> {
    let mut heads = Vec::new();
    let mut add =
        |body: &Body, resolution: &BodyResolution, map: &dyn Fn() -> Arc<BodySourceMap>| {
            let calls = calls_of_statements(body, resolution);
            if calls.is_empty() {
                return;
            }
            let (root, map) = (parse(db, file).syntax(), map());
            for call in calls {
                heads.extend(map.lambda_heads(&root, call));
            }
        };
    for item in file_items(db, file).all_items() {
        let item = ItemId::new(db, item.key.clone());
        add(&body(db, item), &body_resolution(db, item), &|| {
            body_source_map(db, item)
        });
        add(
            &signature_body(db, item),
            &signature_resolution(db, item),
            &|| signature_body_source_map(db, item),
        );
    }
    heads
}

/// `S001` for a file that isn't valid UTF-8, at the whole file: its first bad byte, written as
/// hex (`0xE9`), and that byte's line.
fn bad_utf8_diagnostic(file: &laros_base::FilePath, bad: BadUtf8) -> Diagnostic {
    Diagnostic::new(
        Code::S001,
        Anchor::File(file.clone()),
        [
            Arg::Text(format!("0x{:02X}", bad.byte).into()),
            Arg::Count(bad.line),
        ],
    )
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

/// Every front-end diagnostic of the project, placed and in the order they're printed: the
/// project's first, then each file's by path, whole-file ones first, then by line and column
/// (API reference → 20.3 Diagnostics, What's printed). Only Laros files have any: the rest are
/// never read as Laros.
#[must_use]
pub fn placed_diagnostics(db: &dyn Db, command: CommandKind) -> Vec<PlacedDiagnostic> {
    let all: Vec<Diagnostic> = laros_files(db)
        .flat_map(|file| shown_diagnostics(db, file))
        .collect();
    place_all(&all, &DbLocate::new(db), command)
}

/// The front-end diagnostics of `file` that people see, of [all it has](laros::front_end_diagnostics):
/// [one for a line](one_per_line). It reads where code stands, so it's no query: only what shows errors
/// asks for it.
#[must_use]
pub fn shown_diagnostics(db: &dyn Db, file: LarosFile) -> Vec<Diagnostic> {
    let found = laros::front_end_diagnostics(db, file);
    if found.is_empty() {
        return Vec::new();
    }
    let locate = DbLocate::new(db);
    let lines = line_map(db, file.source());
    one_per_line(found.to_vec(), |error| locate.range(&error.anchor), &lines)
}
