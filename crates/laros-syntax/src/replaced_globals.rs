//! The JavaScript globals that Laros replaces, each with what to write instead (API reference → 3.10
//! JavaScript globals and what replaces them, its first table), for the parser: it reads the class
//! behind a `new`, which Laros has none of. A name that's found nowhere has its row in the table of
//! words (`laros_diagnostics::words`).

use laros_diagnostics::NoteId;

/// What replaces a JavaScript global, or one of its members.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Replacement {
    /// The code to write instead, as a note of the catalogue.
    Use(NoteId),
    /// The code to write instead, as a note whose hole is the member written:
    /// `Math.max` is `math.max`.
    UseMember(NoteId),
    /// Nothing: Laros needs nothing in its place ("none" in the table, and `structuredClone`,
    /// since values never change).
    Nothing,
}

use Replacement::{Nothing, Use, UseMember};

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

/// The members the table names apart from their global, sorted by global, then member (byte
/// order).
const REPLACED_JS_MEMBERS: &[(&str, &str, Replacement)] = &[
    ("Date", "now", Use(NoteId::UseTimeNow)),
    ("Intl", "Collator", Use(NoteId::UseTextCompare)),
    ("Intl", "DateTimeFormat", Use(NoteId::UseFormatMember)),
    ("Intl", "ListFormat", Use(NoteId::UseFormatMember)),
    ("Intl", "NumberFormat", Use(NoteId::UseFormatMember)),
    ("Intl", "RelativeTimeFormat", Use(NoteId::UseFormatMember)),
    ("Intl", "Segmenter", Use(NoteId::UseTextGraphemes)),
    ("JSON", "parse", Use(NoteId::UseJsonParse)),
    ("JSON", "stringify", Use(NoteId::UseJsonStringify)),
    ("Math", "random", Use(NoteId::UseRandom)),
    ("Math", "round", Use(NoteId::UseMathRound)),
    ("Number", "MAX_SAFE_INTEGER", Use(NoteId::UseMaxSafeWhole)),
    ("Number", "isFinite", Use(NoteId::UseIsFinite)),
    ("Number", "isInteger", Use(NoteId::UseIsWhole)),
    ("Number", "isNaN", Use(NoteId::UseIsNaN)),
    ("Number", "parseFloat", Use(NoteId::UseNumberParse)),
    ("Number", "parseInt", Use(NoteId::UseNumberParse)),
];

/// What replaces the JavaScript global `name`, used as `name.member` when `member` is given, if
/// Laros replaces it: the member's own row when the table names it apart, `math.<member>` for
/// a function of `Math` (`Math.floor` and the rest), and otherwise the global's row.
#[must_use]
pub(crate) fn replaced_js_global(name: &str, member: Option<&str>) -> Option<Replacement> {
    if let Some(member) = member {
        if let Ok(index) = REPLACED_JS_MEMBERS
            .binary_search_by(|&(global, written, _)| (global, written).cmp(&(name, member)))
        {
            return Some(REPLACED_JS_MEMBERS[index].2);
        }
        if name == "Math" && member.starts_with(|c: char| c.is_ascii_lowercase()) {
            return Some(UseMember(NoteId::UseMathMember));
        }
    }
    REPLACED_JS_GLOBALS
        .binary_search_by(|&(global, _)| global.cmp(name))
        .ok()
        .map(|index| REPLACED_JS_GLOBALS[index].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_member_table_is_sorted_with_one_row_per_member() {
        for pair in REPLACED_JS_MEMBERS.windows(2) {
            assert!(
                (pair[0].0, pair[0].1) < (pair[1].0, pair[1].1),
                "{}.{} must come before {}.{}",
                pair[0].0,
                pair[0].1,
                pair[1].0,
                pair[1].1
            );
        }
    }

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
