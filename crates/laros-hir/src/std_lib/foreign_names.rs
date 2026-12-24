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
    /// An element of markup: `<Fragment>`.
    Element,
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
    /// For `this`: the value a method was called on is `self` in an `impl`. Anywhere else, a
    /// function is called on no value, and what's written after the `this.` has its own name.
    This,
    /// For C#'s `new()`: a value of the type that's declared for it.
    New,
    /// For `props`: in a component, what's written after the `props.` is a parameter's own name.
    /// Anywhere else it's an ordinary name.
    Props,
}

/// Where a name of [`NAMES_OF_REACT`] or [`NAMES_FROM_ELSEWHERE`] is the one of the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MeantWhere {
    Anywhere,
    /// Only where it's called. By itself `range` or `memo` is a variable that nobody declared, and
    /// what replaces a function would point away from that.
    Called,
    /// Only as the tag of a string.
    Tag,
    /// Only as an element of markup. By itself a capitalized name is a union's case.
    Element,
}

use InLaros::{Code, New, Note, Props, This};
use MeantWhere::{Anywhere, Called, Element, Tag};

/// The names people bring along from React, sorted by name (byte order).
const NAMES_OF_REACT: &[(&str, MeantWhere, NoteId)] = &[
    ("Fragment", Element, NoteId::UseWhatIsInside),
    ("createContext", Anywhere, NoteId::UseAStore),
    ("forwardRef", Anywhere, NoteId::UseTheComponent),
    ("memo", Called, NoteId::UseTheComponent),
    ("useCallback", Anywhere, NoteId::UseTheFunction),
    ("useContext", Anywhere, NoteId::UseAStore),
    ("useEffect", Anywhere, NoteId::UseEffectOrMount),
    ("useLayoutEffect", Anywhere, NoteId::UseEffectOrMount),
    ("useMemo", Anywhere, NoteId::UseDerived),
    ("useReducer", Anywhere, NoteId::UseMutAndReducer),
    ("useRef", Anywhere, NoteId::UseRefOrMut),
    ("useState", Anywhere, NoteId::UseMut),
];

/// The names people bring along from other languages, sorted by name (byte order). React's `props`
/// is one: it's no name of React's own, so none stands after a `React.`.
const NAMES_FROM_ELSEWHERE: &[(&str, MeantWhere, InLaros)] = &[
    ("f", Tag, Note(NoteId::UseStringWithHoles)),
    ("len", Called, Note(NoteId::UseLength)),
    ("new", Called, New),
    ("nil", Anywhere, Code("null")),
    ("not", Called, Note(NoteId::UseBang)),
    ("onMount", Called, Note(NoteId::UseEffectOrMount)),
    ("print", Anywhere, Note(NoteId::UseLogInfo)),
    ("printf", Anywhere, Note(NoteId::UseLogInfo)),
    ("println", Anywhere, Note(NoteId::UseLogInfo)),
    ("props", Anywhere, Props),
    ("range", Called, Note(NoteId::UseListRange)),
    ("require", Called, Note(NoteId::UseAnImport)),
    ("str", Called, Note(NoteId::UseStringOfOneHole)),
    ("super", Anywhere, Note(NoteId::UseNoInheritance)),
    ("this", Anywhere, This),
    ("typeof", Called, Note(NoteId::UseIs)),
    ("undefined", Anywhere, Code("null")),
];

/// What to write for the call of `name`, found nowhere, when it's a word of Laros's own: people call
/// one as they do React's hooks, JavaScript's timers and the `ref` of Vue.
pub(crate) fn own_word_called(name: &str) -> Option<NoteId> {
    Some(match name {
        "after" => NoteId::AfterBlock,
        "derived" => NoteId::WriteADerivedValue,
        "effect" => NoteId::EffectBlock,
        "every" => NoteId::EveryBlock,
        "everyFrame" => NoteId::EveryFrameBlock,
        "mount" => NoteId::EffectBlockOrMount,
        "ref" => NoteId::WriteMutOrRef,
        _ => return None,
    })
}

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
    let of_react = row_of(NAMES_OF_REACT, name).map(|(meant, note)| (meant, Note(note)));
    let (meant, in_laros) = of_react.or_else(|| row_of(NAMES_FROM_ELSEWHERE, name))?;
    let is_meant = match meant {
        Anywhere => true,
        Called => written == WrittenAs::Called,
        Tag => written == WrittenAs::Tag,
        Element => written == WrittenAs::Element,
    };
    is_meant.then_some(in_laros)
}

/// What Laros has for the `name` after a `React.`, wherever that stands: only React's own can be
/// meant there. `None` for one that the table doesn't have.
pub(crate) fn name_of_react(name: &str) -> Option<NoteId> {
    row_of(NAMES_OF_REACT, name).map(|(_, note)| note)
}

/// The row of `name` in `table`, which is sorted by name.
fn row_of<T: Copy>(table: &[(&str, MeantWhere, T)], name: &str) -> Option<(MeantWhere, T)> {
    let index = table
        .binary_search_by(|&(other, ..)| other.cmp(name))
        .ok()?;
    let (_, meant, in_laros) = table[index];
    Some((meant, in_laros))
}

#[cfg(test)]
mod tests {
    use laros_syntax::replaced_js_global;

    use super::*;

    /// Asserts that `table` is sorted by name with one row for each, as the search needs it, that each
    /// row is found by its name, and that none is a JavaScript global's, which has a table of its own.
    fn assert_is_searchable<T: Copy + PartialEq + std::fmt::Debug>(
        table: &[(&str, MeantWhere, T)],
    ) {
        for pair in table.windows(2) {
            assert!(
                pair[0].0 < pair[1].0,
                "{} must come before {}",
                pair[0].0,
                pair[1].0
            );
        }
        for &(name, meant, in_laros) in table {
            assert_eq!(row_of(table, name), Some((meant, in_laros)), "{name}");
            assert_eq!(replaced_js_global(name, None), None, "{name}");
        }
    }

    #[test]
    fn each_table_of_names_is_sorted_with_one_row_each_and_none_of_a_global() {
        assert_is_searchable(NAMES_OF_REACT);
        assert_is_searchable(NAMES_FROM_ELSEWHERE);
    }

    /// The first table that has a name decides what its error says, so a row in a second one would
    /// never be read.
    #[test]
    fn no_name_is_in_two_tables() {
        for (name, ..) in NAMES_FROM_ELSEWHERE {
            assert_eq!(row_of(NAMES_OF_REACT, name), None, "{name}");
            assert_eq!(own_word_called(name), None, "{name}");
        }
        for (name, ..) in NAMES_OF_REACT {
            assert_eq!(own_word_called(name), None, "{name}");
        }
    }
}
