//! Where an `export` may stand (Language specification → Modules → What a module shares, rule 2):
//! in server, client and worker files alone, so an advice anywhere else writes what TypeScript
//! exports without it.

use laros_base::{FilePath, TextRange};
use laros_diagnostics::{Arg, NoteId, messages::S156};

use crate::parser::Parser;

/// The endings of the files whose declarations may have an `export`.
const ENDINGS: [&str; 3] = [".server.lr", ".client.lr", ".worker.lr"];

/// Whether a declaration of `file` may have an `export`, which the file's name alone tells. One in
/// another letter case counts as what it was meant to be.
#[must_use]
pub fn file_takes_export(file: &FilePath) -> bool {
    let name = file.file_name().to_ascii_lowercase();
    ENDINGS
        .iter()
        .any(|ending| name.len() > ending.len() && name.ends_with(ending))
}

/// [`file_takes_export`], for the file parsed.
pub(crate) fn takes_export(p: &Parser<'_>) -> bool {
    file_takes_export(p.file())
}

/// What an advice writes before a declaration that `is_exported`: `export `, or nothing.
pub(crate) fn export_before(p: &Parser<'_>, is_exported: bool) -> &'static str {
    if is_exported && takes_export(p) {
        "export "
    } else {
        ""
    }
}

/// Reports the `export` in `range`, `written` so in the message, which shares what's declared
/// elsewhere in a file that takes none.
pub(crate) fn report_needless_export(p: &mut Parser<'_>, range: TextRange, written: Arg) {
    let message = S156 {
        word: written,
        fix: NoteId::RemoveNeedlessExport,
    };
    p.error_at(message, range);
}
