//! `const m = new Map<string, number>()`: the `<` after a class's name opens its type arguments and
//! compares nothing, so the advice has no `boolean` for it. "A type that isn't written, and that the
//! value doesn't tell, is `…`" (Language specification → Declarations → The order of parts). The
//! same values with no `new` are rows of `types_told_by_a_value.rs`.

use laros_diagnostics::Code;

use crate::around::{around, assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// A value, the type that it tells, and the call that it's in Laros.
const VALUES: [(&str, &str, &str); 5] = [
    (
        "new Cache<string, number>()",
        "…",
        "Cache<string, number>()",
    ),
    ("new Cache<string>(1)", "…", "Cache<string>(1)"),
    (
        "new Cache<string, List<number>>(1)",
        "…",
        "Cache<string, List<number>>(1)",
    ),
    (
        "[new Cache<string, number>()]",
        "List<…>",
        "Cache<string, number>()",
    ),
    (
        "[1, new Cache<string, number>()]",
        "List<…>",
        "Cache<string, number>()",
    ),
];

/// `S156` at `word`, which starts at `start`.
fn no_word(start: usize, word: &str, fix: &str) -> Diag {
    let message = format!("Laros has no `{word}`");
    diag(Code::S156, start..start + word.len(), word, &message, fix)
}

/// `S149` at the `new` that starts at `start`: "`new Todo(title)`" is "`Todo(title)`" (Language
/// specification → Lexical structure → Operators and punctuation).
fn no_new(start: usize, call: &str) -> Diag {
    diag(
        Code::S149,
        start..start + "new".len(),
        "new",
        "Laros has no `new`",
        &format!("Call the class's name: {call}."),
    )
}

/// Where a value is declared, the word that declares it there, and what that is in Laros.
const PLACES: [(Entry, &str, &str, &str); 5] = [
    (Entry::File, "§\nrecord R { string s }\n", "const", ""),
    (
        Entry::File,
        "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
        "var",
        "mut ",
    ),
    (
        Entry::File,
        "function void f() {\n  §\n  g()\n}\n",
        "let",
        "mut ",
    ),
    (Entry::Body, "§\ny = 2\n", "const", ""),
    (Entry::Body, "§;\ny = 2\n", "let", "mut "),
];

/// What's wrong with `written` in the `§` of `text`, if anything: `is_right` isn't so for its errors, or
/// the tree around it isn't the tree around `right`, which is valid there.
#[track_caller]
fn wrong_with(
    (entry, text): (Entry, &str),
    written: &str,
    right: &str,
    is_right: impl Fn(&[Diag]) -> bool,
) -> Option<String> {
    let start = text.find('§').expect("a place");
    let input = text.replace('§', written);
    let checked = check(entry, &input);
    let meant = check(entry, &text.replace('§', right));
    assert_eq!(meant.diags, [], "{right:?} in {text:?}");
    let same = around(&checked.root(), &(start..start + written.len()))
        == around(&meant.root(), &(start..start + right.len()));
    if is_right(&checked.diags) && same {
        return None;
    }
    let tree = if same {
        ""
    } else {
        "\n  another tree around it"
    };
    Some(format!("{input:?}{tree}\n  {:?}", checked.diags))
}

/// The `new` is a mistake of its own, which the advice for the word doesn't put right. It shows on a line
/// of its own, since a line shows its first error (docs/errors.md → One error for a line).
#[test]
fn a_new_with_type_arguments_is_no_comparison_in_the_advice() {
    let mut wrong = Vec::new();
    for (entry, text, word, mutable) in PLACES {
        let start = text.find('§').expect("a place");
        for (value, ty, call) in VALUES {
            let written = format!("{word} v =\n  {value}");
            let before = written.find("new").expect("a `new`");
            let expected = [
                no_word(start, word, &format!("Write a type, like {mutable}{ty} v.")),
                no_new(start + before, call),
            ];
            let place = (entry, text);
            wrong.extend(wrong_with(place, &written, "number v = 1", |found| {
                found == expected
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * VALUES.len());
}

/// JavaScript's `new Map()` is `{}` in Laros, and not a call (API reference → 3.10 JavaScript globals
/// and what replaces them). How the `new` is reported isn't what this asserts.
#[test]
fn a_new_map_with_type_arguments_is_no_comparison_in_the_advice() {
    let mut wrong = Vec::new();
    for (entry, text, word, mutable) in PLACES {
        let start = text.find('§').expect("a place");
        for (value, ty) in MAPS {
            let written = format!("{word} v =\n  {value}");
            let input = text.replace('§', &written);
            let new = start + written.find("new").expect("a `new`");
            let like = format!("Write a type, like {mutable}{ty} v.");
            let found = check(entry, &input).diags;
            let is_right = matches!(
                &found[..],
                [first, second]
                    if *first == no_word(start, word, &like) && second.at == (new..new + 3)
            );
            if !is_right {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * MAPS.len());
}

/// JavaScript's maps with type arguments, and the type that each tells.
const MAPS: [(&str, &str); 2] = [
    ("new Map<string, number>()", "…"),
    ("[new Map<string, number>()]", "List<…>"),
];

/// A prop taken apart "is one error over it, with its default values" (Declarations → The order of
/// parts), so the `new` in it is no second one.
#[test]
fn a_new_with_type_arguments_is_no_comparison_as_a_default() {
    let mut wrong = Vec::new();
    let place = (
        Entry::File,
        "component Card(§) {\n  <p>a</p>\n}\nrecord R { string s }\n",
    );
    let values = VALUES.iter().map(|&(value, ty, _)| (value, ty));
    for (value, ty) in values.chain(MAPS) {
        let written = format!("{{ v = {value} }}");
        wrong.extend(differs(place, &written, "Point p", |start| {
            diag(
                Code::S108,
                start..start + written.len(),
                &written,
                &format!("`{written}` can't stand in for a parameter, which is a type and a name"),
                &format!("Write a parameter for each prop, like `component Card({ty} v = …)`."),
            )
        }));
    }
    assert_none(&wrong, VALUES.len() + MAPS.len());
}

/// Calls from React with `§` for a value, on a line of its own, and the advice for each with `TYPE` for
/// what that tells.
const FROM_REACT: [(&str, &str); 2] = [
    (
        "const [v, setV] = useState(\n§\n)",
        "Write `mut TYPE v = …`, and `v = …` for `setV(…)`.",
    ),
    (
        "const v = useMemo(() =>\n§, [])",
        "Write `derived TYPE v = …`.",
    ),
];

/// A call from React is one error with its `const` (API reference → 3.10 JavaScript globals and what
/// replaces them). Its advice leaves the value to stand as it's written, so the `new` in that is
/// still a mistake once it's followed, and has an error of its own.
#[test]
fn a_new_with_type_arguments_in_a_call_from_react_is_no_comparison_and_an_error_of_its_own() {
    let mut wrong = Vec::new();
    let text = "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n";
    let start = text.find('§').expect("a place");
    let calls = VALUES.map(|(value, ty, call)| (value, ty, Some(call)));
    // How the `new` of a map is reported isn't what this asserts.
    let maps = MAPS.map(|(value, ty)| (value, ty, None));
    for (written, advice) in FROM_REACT {
        for (value, ty, call) in calls.into_iter().chain(maps) {
            let written = written.replace('§', value);
            let new = start + written.find("new").expect("a `new`");
            let word = no_word(start, "const", &advice.replace("TYPE", ty));
            let place = (Entry::File, text);
            wrong.extend(wrong_with(place, &written, "number a = 1", |found| {
                let [first, second] = found else {
                    return false;
                };
                let is_new = match call {
                    Some(call) => *second == no_new(new, call),
                    None => second.at == (new..new + "new".len()),
                };
                *first == word && is_new
            }));
        }
    }
    assert_none(&wrong, FROM_REACT.len() * (VALUES.len() + MAPS.len()));
}

#[test]
fn the_trees_of_values_with_type_arguments() {
    let input = concat!(
        "const a =\n  new Cache<string, number>()\n",
        "const b = make<string, number>(1)\n",
        "const c = [Map<string, number>()]\n",
        "const d = 1 < 2\n",
        "const e = [a < b, c > d]\n",
        "number n = 1\n",
    );
    let word = |nth, like: &str| {
        let fix = format!("Write a type, like {like}.");
        no_word(at(input, "const", nth).start, "const", &fix)
    };
    assert_parse(
        "values_with_type_arguments",
        Entry::File,
        input,
        &[
            word(0, "… a"),
            no_new(at(input, "new", 0).start, "Cache<string, number>()"),
            word(1, "… b"),
            word(2, "List<…> c"),
            word(3, "boolean d"),
            word(4, "List<boolean> e"),
        ],
    );
}
