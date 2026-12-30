//! CST parsing, structural validation, and path-based file-kind classification.

use std::sync::Arc;

use laros_base::TextRange;
use laros_diagnostics::{Anchor, Diagnostic};
use laros_hir::{FileKindResult, check_attributes, classify_file_kind};
use laros_syntax::{
    Parse, TokenList, parse_file, validate as validate_cst, validate_layouts, validate_words,
};

use crate::Db;
use crate::inputs::SourceFile;

/// Parses a Laros file into an immutable lossless CST. `file` is Laros source: it comes from a
/// [`crate::LarosFile`].
///
/// Declared `no_eq` (`docs/design.md`, The front end, query table row 2): any edit to the
/// text gives a new tree, so comparing old and new trees would cost a full (and, on
/// pathologically deep trees, deeply recursive) walk for nothing. The firewalls are the
/// queries built from the tree (`file_items`, `body`, ...), which do compare equal.
#[salsa::tracked(returns(clone), no_eq)]
pub(crate) fn parse(db: &dyn Db, file: SourceFile) -> Arc<Parse> {
    let text = file.text(db);
    Arc::new(parse_file(file.path(db), &text))
}

/// `file`'s tokens, to quote its code from, listed once however many errors quote it. Only placing
/// a diagnostic that quotes code asks for them, so a file with none never lists its tokens.
///
/// Declared `no_eq`, like [`parse`]: it holds the whole text, so no edit leaves it as it was.
#[salsa::tracked(returns(clone), no_eq)]
pub(crate) fn token_list(db: &dyn Db, file: SourceFile) -> TokenList {
    TokenList::new(&parse(db, file), file.text(db))
}

/// Runs CST parsing + structural validation (`head` first, `style` last, `@{ }` purity), checks each `await`
/// and each attribute, and returns all syntax diagnostics with `Anchor::Syntax` (Compiler → 10. The front
/// end → The typed layer over the tree).
#[salsa::tracked(returns(clone))]
pub(crate) fn validate(db: &dyn Db, file: SourceFile) -> Arc<[Diagnostic]> {
    let parsed = parse(db, file);
    let path = file.path(db);
    let root = parsed.syntax();
    let mut diags = parsed.errors().to_vec();
    diags.extend(validate_cst(path, &root));
    diags.extend(validate_words(path, &root));
    diags.extend(check_attributes(path, &root));
    if diags.is_empty() {
        diags.extend(validate_layouts(path, &root));
    }
    diags.into()
}

/// Classifies a file's kind from its path alone — NEVER reads `file.text(db)`!
/// (Language specification → Modules → File kinds; Compiler → 10. The front end → Name resolution → A file's items, exports and kind)
#[salsa::tracked(returns(clone))]
pub fn file_kind(db: &dyn Db, file: SourceFile) -> Arc<FileKindResult> {
    Arc::new(classify_file_kind(file.path(db)))
}

/// Where each of the errors in `found` stands that is about how a file is written.
pub(super) fn places_of_syntax_errors(found: &[Diagnostic]) -> Vec<TextRange> {
    let errors = found.iter().filter(|error| error.code().is_syntax());
    let places = errors.filter_map(|error| match &error.anchor {
        Anchor::Syntax { range, .. } => Some(*range),
        Anchor::Text { .. }
        | Anchor::Item { .. }
        | Anchor::Import { .. }
        | Anchor::Body { .. }
        | Anchor::File(_)
        | Anchor::Project => None,
    });
    places.collect()
}
