//! C#'s and JavaScript's keys in `[ ]`, in a map: `{ ["a"] = 1 }` is `{ "a": 1 }`. The `=` is the mistake,
//! as after a name (`S173`), and the advice has no `[ ]`, which would make a list of the key. With a `:`,
//! `{ ["a"]: 1 }` is right, since `MapEntry = Expression ":" Expression` (Language specification →
//! Expressions → Literals) and a list is an expression.

use laros_diagnostics::{Arg, NoteId, messages::S173};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at the `=` of byte `start`, whose entry is `laros`.
fn no_equals(start: usize, laros: impl Into<Arg>) -> Diag {
    diag(S173::Key { fix: laros }, start..start + 1, "=")
}

const PLACES: [(Entry, &str); 4] = [
    (Entry::Body, "Map<string, number> m = §\nz = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "x = [§, c]\nz = 1\n"),
    (Entry::File, "Map<string, number> m = §\nnumber z = 1\n"),
];

/// "`laros fix` writes the `:`" where the braces can't be a block's: behind a key that's a value for itself, or
/// with another entry beside it.
#[test]
fn an_equals_sign_behind_a_key_in_brackets_is_one_error_that_writes_the_entry() {
    let mut wrong = Vec::new();
    let maps = [
        (
            "{ [\"a\"] = 1 }",
            "{ \"a\": 1 }",
            NoteId::WriteAColon.with(["\"a\"", "1"]),
            Some("\"a\" :"),
        ),
        (
            "{ [k] = 1 }",
            "{ k: 1 }",
            NoteId::WriteAColon.with(["k", "1"]),
            None,
        ),
        (
            "{ [k] = 1, \"b\": 2 }",
            "{ k: 1, \"b\": 2 }",
            NoteId::WriteAColon.with(["k", "1"]),
            Some("k :"),
        ),
    ];
    for place in PLACES {
        for (written, right, laros, edit) in maps.clone() {
            wrong.extend(differs(place, written, right, |start| {
                let sign = start + written.find('=').expect("a sign");
                let error = no_equals(sign, laros.clone());
                match edit {
                    Some(edit) => error.safe_over(start + 2..sign + 1, edit),
                    None => error,
                }
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * maps.len());
}

#[test]
fn the_tree_of_a_map_with_its_keys_in_brackets() {
    let input = "x = {\n  [\"a\"] = 1,\n  [k] = 2,\n}\n";
    let error = |nth: usize, laros: Arg, of: &str, edit: &str| {
        let sign = at(input, " = ", nth).start + 1;
        no_equals(sign, laros).safe_over(at(input, of, 0).start..sign + 1, edit)
    };
    assert_parse(
        "map_keys_in_brackets",
        Entry::Body,
        input,
        &[
            error(
                1,
                NoteId::WriteAColon.with(["\"a\"", "1"]),
                "[\"a\"]",
                "\"a\" :",
            ),
            error(2, NoteId::WriteAColon.with(["k", "2"]), "[k]", "k :"),
        ],
    );
}

#[test]
fn a_maps_keys_before_a_colon_have_no_error() {
    for map in [
        "{ \"a\": 1 }",
        "{ k: 1 }",
        "{ [\"a\"]: 1 }",
        "{ [k]: 1 }",
        "{ [\"a\", \"b\"]: 1, [k]: 2 }",
        "{ xs[0]: 1 }",
    ] {
        for (entry, place) in PLACES {
            let input = place.replace('§', map);
            assert_eq!(check(entry, &input).diags, [], "{input}");
        }
    }
}
