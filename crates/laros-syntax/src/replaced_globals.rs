//! The JavaScript globals that are types there and stand for none of Laros's, each with what to write
//! instead (API reference → 3.10 JavaScript globals and what replaces them, its first table), for an advice
//! that writes a declaration out whose type names one. A name that's found nowhere has its row in the table of words
//! (`laros_diagnostics::words`).

use laros_diagnostics::NoteId;

/// What replaces a JavaScript global.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Replacement {
    /// The code to write instead, as a note of the catalogue.
    Use(NoteId),
    /// Nothing: Laros needs nothing in its place ("none" in the table).
    Nothing,
}

use Replacement::{Nothing, Use};

/// Every replaced global that stands for no type of Laros's, sorted by name (byte order).
const REPLACED_JS_GLOBALS: &[(&str, Replacement)] = &[
    ("BigInt", Nothing),
    ("Date", Use(NoteId::UseTime)),
    ("Error", Use(NoteId::UseResult)),
    ("Function", Nothing),
    ("Intl", Use(NoteId::UseFormat)),
    ("JSON", Use(NoteId::UseJson)),
    ("Math", Use(NoteId::UseMath)),
    ("Promise", Use(NoteId::UseAsync)),
    ("Proxy", Nothing),
    ("Reflect", Nothing),
    ("Symbol", Nothing),
    ("TextDecoder", Use(NoteId::UseStringFrom)),
    ("TextEncoder", Use(NoteId::UseBytesFrom)),
    ("URLSearchParams", Use(NoteId::UseUrlQuery)),
    ("WeakMap", Nothing),
    ("WeakRef", Nothing),
];

/// What replaces the JavaScript global `name`, if Laros replaces it.
#[must_use]
pub(crate) fn replaced_js_global(name: &str) -> Option<Replacement> {
    REPLACED_JS_GLOBALS
        .binary_search_by(|&(global, _)| global.cmp(name))
        .ok()
        .map(|index| REPLACED_JS_GLOBALS[index].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sorted_by_name_with_one_row_per_global() {
        for pair in REPLACED_JS_GLOBALS.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "{} must come before {}",
                pair[0].0,
                pair[1].0
            );
        }
    }
}
