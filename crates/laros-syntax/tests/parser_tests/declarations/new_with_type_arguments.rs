//! `const m = new Map<string, number>()`: the `<` after a class's name opens its type arguments and
//! compares nothing. So the declaration and the `new` have an error each, and the lines around them
//! none. "A type that isn't written, and that the value doesn't tell, is `…`" (Language specification →
//! Declarations → The order of parts): in an advice with the type, it's no `boolean`.

use laros_diagnostics::words::Place::Statement;
use laros_diagnostics::{
    NoteId,
    messages::{S108, S149},
};

use crate::around::{around, assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag, of_word};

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

/// `S149` at the `new` that starts at `start`: "`new Todo(title)`" is "`Todo(title)`" (Language
/// specification → Lexical structure → Operators and punctuation).
fn no_new(start: usize, call: &str) -> Diag {
    let fix = NoteId::CallTheClassName.with([call, ""]);
    diag(S149 { word: "new", fix }, start..start + "new".len(), "new")
}

/// Where a value is declared, and the word that declares it there.
const PLACES: [(Entry, &str, &str); 5] = [
    (Entry::File, "§\nrecord R { string s }\n", "const"),
    (
        Entry::File,
        "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
        "var",
    ),
    (Entry::File, "function void f() {\n  §\n  g()\n}\n", "let"),
    (Entry::Body, "§\ny = 2\n", "const"),
    (Entry::Body, "§;\ny = 2\n", "let"),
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

/// The `new` is a mistake of its own. It shows on a line of its own, since a line shows its first error
/// (docs/errors.md → One error for a line).
#[test]
fn a_new_with_type_arguments_behind_a_declaring_word_is_an_error_beside_the_words() {
    let mut wrong = Vec::new();
    let calls = VALUES.map(|(value, _, call)| (value, Some(call)));
    // JavaScript's `new Map()` is `{}` in Laros, and not a call. How that `new` is reported isn't what this
    // asserts.
    let maps = MAPS.map(|(value, _)| (value, None));
    for (entry, text, word) in PLACES {
        let start = text.find('§').expect("a place");
        for (value, call) in calls.into_iter().chain(maps) {
            let written = format!("{word} v =\n  {value}");
            let new = start + written.find("new").expect("a `new`");
            let of_the_word = of_word(word, Statement, start..start + word.len());
            wrong.extend(wrong_with(
                (entry, text),
                &written,
                "number v = 1",
                |found| {
                    let [first, second] = found else {
                        return false;
                    };
                    let is_new = match call {
                        Some(call) => *second == no_new(new, call),
                        None => second.at == (new..new + "new".len()),
                    };
                    *first == of_the_word && is_new
                },
            ));
        }
    }
    assert_none(&wrong, PLACES.len() * (VALUES.len() + MAPS.len()));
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
                S108::Parameter {
                    found: &written,
                    fix: NoteId::WriteAParameterForEach
                        .with([format!("component Card({ty} v = …)")]),
                },
                start..start + written.len(),
                &written,
            )
        }));
    }
    assert_none(&wrong, VALUES.len() + MAPS.len());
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
    let word = |nth| of_word("const", Statement, at(input, "const", nth));
    assert_parse(
        "values_with_type_arguments",
        Entry::File,
        input,
        &[
            word(0),
            no_new(at(input, "new", 0).start, "Cache<string, number>()"),
            word(1),
            word(2),
            word(3),
            word(4),
        ],
    );
}
