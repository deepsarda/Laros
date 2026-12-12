//! File lookup, CST parsing, structural validation, and path-based file-kind classification.

use std::sync::Arc;

use laros_base::FilePath;
use laros_diagnostics::{Anchor, Change, Diagnostic, Edit, Place};
use laros_hir::{FileKindResult, classify_file_kind};
use laros_syntax::{Parse, parse_file, validate as validate_cst};
use salsa::Database as SalsaDatabase;

use crate::inputs::{FileList, FilePathId, SourceFile};

/// Looks up one [`SourceFile`] by exact [`FilePathId`] (`docs/design.md:28957, 28978`).
///
/// When an unrelated file is added or removed, `file_at` re-runs for queried paths and
/// returns the identical `Some(SourceFile)` (or `None`), backdating every `file_scope`
/// that does not import the changed path!
#[salsa::tracked(returns(clone))]
pub fn file_at<'db>(
    db: &'db dyn SalsaDatabase,
    file_list: FileList,
    path_id: FilePathId<'db>,
) -> Option<SourceFile> {
    let target = path_id.path(db);
    let files = file_list.files(db);
    files
        .binary_search_by(|sf| sf.path(db).cmp(target))
        .ok()
        .map(|idx| files[idx])
}

/// Parses a `.lr` file into an immutable lossless CST (`docs/design.md:28958`).
#[salsa::tracked(returns(clone))]
pub fn parse(db: &dyn SalsaDatabase, file: SourceFile) -> Arc<Parse> {
    let text = file.text(db);
    Arc::new(parse_file(&text))
}

/// Runs CST parsing + structural validation (`head` first, `style` last, `@{ }` purity)
/// and returns all syntax diagnostics with `Anchor::Syntax` (`docs/design.md:28959`).
#[salsa::tracked(returns(clone))]
pub fn validate(db: &dyn SalsaDatabase, file: SourceFile) -> Arc<[Diagnostic]> {
    let parsed = parse(db, file);
    let path = file.path(db);
    let mut diags: Vec<Diagnostic> = Vec::new();

    for err in parsed.errors() {
        diags.push(syntax_error_to_diagnostic(path, err));
    }
    for err in validate_cst(&parsed.syntax()) {
        diags.push(syntax_error_to_diagnostic(path, &err));
    }
    diags.into()
}

/// Classifies a file's kind from its path alone — NEVER reads `file.text(db)`!
/// (`docs/design.md:28649, 28960`)
#[salsa::tracked(returns(clone))]
pub fn file_kind(db: &dyn SalsaDatabase, file: SourceFile) -> Arc<FileKindResult> {
    Arc::new(classify_file_kind(file.path(db)))
}

fn syntax_error_to_diagnostic(path: &FilePath, err: &laros_syntax::SyntaxError) -> Diagnostic {
    let anchor = Anchor::Syntax {
        file: path.clone(),
        range: err.range,
    };
    let mut diag = Diagnostic::new(err.code, anchor.clone(), err.args.to_vec());
    if let Some(repl) = &err.safe_replacement {
        diag = diag.with_edit(Edit {
            changes: vec![Change::Text {
                at: anchor,
                place: Place::Replace,
                text: repl.clone(),
            }]
            .into(),
            safe: true,
        });
    }
    diag
}
