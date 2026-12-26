//! The JavaScript globals that Laros replaces, each with what to write instead (API reference → 3.10
//! JavaScript globals and what replaces them, its first table), for an advice that writes a declaration out
//! whose type names one. A name that's found nowhere has its row in the table of words
//! (`laros_diagnostics::words`).

use laros_diagnostics::NoteId;

/// What replaces a JavaScript global.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Replacement {
    /// The code to write instead, as a note of the catalogue.
    Use(NoteId),
    /// Nothing: Laros needs nothing in its place ("none" in the table, and `structuredClone`,
    /// since values never change).
    Nothing,
}

use Replacement::{Nothing, Use};

/// Every replaced global, sorted by name (byte order).
const REPLACED_JS_GLOBALS: &[(&str, Replacement)] = &[
    ("Array", Use(NoteId::UseListOrSet)),
    ("BigInt", Nothing),
    ("Date", Use(NoteId::UseTime)),
    ("Error", Use(NoteId::UseResult)),
    ("Function", Nothing),
    ("Intl", Use(NoteId::UseFormat)),
    ("JSON", Use(NoteId::UseJson)),
    ("Math", Use(NoteId::UseMath)),
    ("Number", Use(NoteId::UseNumberAndMath)),
    ("Object", Use(NoteId::UseMapOrWith)),
    ("Promise", Use(NoteId::UseAsync)),
    ("Proxy", Nothing),
    ("Reflect", Nothing),
    ("RegExp", Use(NoteId::UseRegex)),
    ("Symbol", Nothing),
    ("TextDecoder", Use(NoteId::UseStringFrom)),
    ("TextEncoder", Use(NoteId::UseBytesFrom)),
    ("URL", Use(NoteId::UseUrl)),
    ("URLSearchParams", Use(NoteId::UseUrlQuery)),
    ("WeakMap", Nothing),
    ("WeakRef", Nothing),
    ("atob", Use(NoteId::UseBytesFromBase64)),
    ("btoa", Use(NoteId::UseToBase64)),
    ("console", Use(NoteId::UseLog)),
    ("decodeURIComponent", Use(NoteId::UseUrlDecode)),
    ("document", Use(NoteId::UseDomDocument)),
    ("encodeURIComponent", Use(NoteId::UseUrlEncode)),
    ("eval", Nothing),
    ("fetch", Use(NoteId::UseHttp)),
    ("globalThis", Nothing),
    ("isFinite", Use(NoteId::UseIsFinite)),
    ("isNaN", Use(NoteId::UseIsNaN)),
    ("localStorage", Use(NoteId::UseLocalMut)),
    ("navigator", Use(NoteId::UseDomNavigator)),
    ("parseFloat", Use(NoteId::UseNumberParse)),
    ("parseInt", Use(NoteId::UseNumberParse)),
    ("performance", Use(NoteId::UseElapsed)),
    ("queueMicrotask", Nothing),
    ("requestAnimationFrame", Use(NoteId::UseEveryFrame)),
    ("sessionStorage", Use(NoteId::UseLocalMut)),
    ("setInterval", Use(NoteId::UseEvery)),
    ("setTimeout", Use(NoteId::UseAfter)),
    ("structuredClone", Nothing),
    ("window", Use(NoteId::UseDomWindow)),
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
