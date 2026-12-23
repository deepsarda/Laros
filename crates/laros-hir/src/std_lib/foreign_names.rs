//! The names people bring along from elsewhere, each with what Laros has for it: the JavaScript
//! globals it replaces, and the names of React and of other languages (API reference → 3.10
//! JavaScript globals and what replaces them, its two tables). The compiler knows these spellings
//! only to say what to write where it would otherwise report an unknown name (Language
//! specification → Modules → Replaced JavaScript built-ins, rule 1).

use laros_diagnostics::NoteId;

/// What replaces a JavaScript global, or one of its members.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Replacement {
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

/// What a name found nowhere is written as, which says whether it's one of another language's
/// functions or may be a variable of the program's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WrittenAs {
    /// What's called: `len(items)`.
    Called,
    /// The tag of a string: `f"hi {name}"`.
    Tag,
    /// Anything else.
    Value,
}

/// What Laros has for a name of React's or of another language's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InLaros {
    /// This code, which means the same: `laros fix` writes it in the name's place.
    Code(&'static str),
    /// What the note says.
    Note(NoteId),
}

/// Where a name of [`NAMES_FROM_ELSEWHERE`] is the one of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MeantWhere {
    Anywhere,
    /// Only where it's called. By itself `range` or `memo` is a variable that nobody declared, and
    /// what replaces a function would point away from that.
    Called,
    /// Only as the tag of a string.
    Tag,
}

use InLaros::{Code, Note};
use MeantWhere::{Anywhere, Called, Tag};

/// The names people bring along from React and from other languages, sorted by name (byte order).
const NAMES_FROM_ELSEWHERE: &[(&str, MeantWhere, InLaros)] = &[
    ("createContext", Anywhere, Note(NoteId::UseAStore)),
    ("f", Tag, Note(NoteId::UseStringWithHoles)),
    ("forwardRef", Anywhere, Note(NoteId::UseTheComponent)),
    ("len", Called, Note(NoteId::UseLength)),
    ("memo", Called, Note(NoteId::UseTheComponent)),
    ("nil", Anywhere, Code("null")),
    ("print", Anywhere, Note(NoteId::UseLogInfo)),
    ("printf", Anywhere, Note(NoteId::UseLogInfo)),
    ("println", Anywhere, Note(NoteId::UseLogInfo)),
    ("range", Called, Note(NoteId::UseListRange)),
    ("require", Called, Note(NoteId::UseAnImport)),
    ("str", Called, Note(NoteId::UseStringOfOneHole)),
    ("undefined", Anywhere, Code("null")),
    ("useCallback", Anywhere, Note(NoteId::UseTheFunction)),
    ("useContext", Anywhere, Note(NoteId::UseAStore)),
    ("useEffect", Anywhere, Note(NoteId::UseEffectOrMount)),
    ("useLayoutEffect", Anywhere, Note(NoteId::UseEffectOrMount)),
    ("useMemo", Anywhere, Note(NoteId::UseDerived)),
    ("useRef", Anywhere, Note(NoteId::UseRefOrMut)),
    ("useState", Anywhere, Note(NoteId::UseMut)),
];

/// The cases of Laros's own unions that have the name of a global replaced here, each with its
/// union, as the names table lists them (Language specification → Modules → Replaced JavaScript
/// built-ins, rule 2).
const LAROS_CASES: [(&str, &str); 2] = [("Error", "LogLevel"), ("Symbol", "MoneyDisplay")];

/// Whether `name` is a case of one of Laros's own unions, as well as a global replaced here.
pub(crate) fn is_laros_case(name: &str) -> bool {
    LAROS_CASES.iter().any(|&(case, _)| case == name)
}

/// What replaces the JavaScript global `name`, used as `name.member` when `member` is given, if
/// Laros replaces it: the member's own row when the table names it apart, `math.<member>` for
/// a function of `Math` (`Math.floor` and the rest), and otherwise the global's row.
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

/// What Laros has for `name`, one that people bring along from React or from another language,
/// when it's found nowhere and is `written` so.
pub(crate) fn name_from_elsewhere(name: &str, written: WrittenAs) -> Option<InLaros> {
    let index = NAMES_FROM_ELSEWHERE
        .binary_search_by(|&(other, ..)| other.cmp(name))
        .ok()?;
    let (_, meant, in_laros) = NAMES_FROM_ELSEWHERE[index];
    let is_meant = match meant {
        Anywhere => true,
        Called => written == WrittenAs::Called,
        Tag => written == WrittenAs::Tag,
    };
    is_meant.then_some(in_laros)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_from_elsewhere_are_sorted_with_one_row_each_and_none_of_a_global() {
        for pair in NAMES_FROM_ELSEWHERE.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "{} must come before {}",
                pair[0].0,
                pair[1].0
            );
        }
        for (name, ..) in NAMES_FROM_ELSEWHERE {
            assert_eq!(replaced_js_global(name, None), None, "{name}");
        }
    }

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
