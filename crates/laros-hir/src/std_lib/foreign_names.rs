//! The names people bring along from React and from other languages, each with what Laros has for it
//! (API reference → 3.10 JavaScript globals and what replaces them, its second table). The first
//! table, of the JavaScript globals, is [`replaced_js_global`](laros_syntax::replaced_js_global)'s.
//! The compiler knows these spellings only to say what to write where it would otherwise report an
//! unknown name (Language specification → Modules → Replaced JavaScript built-ins, rule 1).

use laros_diagnostics::NoteId;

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
    ("useReducer", Anywhere, Note(NoteId::UseMutAndReducer)),
    ("useRef", Anywhere, Note(NoteId::UseRefOrMut)),
    ("useState", Anywhere, Note(NoteId::UseMut)),
];

/// The cases of Laros's own unions that have the name of a replaced global, each with its
/// union, as the names table lists them (Language specification → Modules → Replaced JavaScript
/// built-ins, rule 2).
const LAROS_CASES: [(&str, &str); 2] = [("Error", "LogLevel"), ("Symbol", "MoneyDisplay")];

/// Whether `name` is a case of one of Laros's own unions, as well as a replaced global.
pub(crate) fn is_laros_case(name: &str) -> bool {
    LAROS_CASES.iter().any(|&(case, _)| case == name)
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
    use laros_syntax::replaced_js_global;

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
}
