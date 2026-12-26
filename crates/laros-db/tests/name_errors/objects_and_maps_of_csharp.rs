//! `new Page<int> { Value = 1 }` and `new Dictionary<string, int> { ["a"] = 1 }` in a whole program. C#'s
//! types behind the `new` are part of the one mistake there: the advice has none of them, "since a record is
//! built by its name alone", and a map is written out (Language specification → Lexical structure →
//! Operators and punctuation). What the braces hold is looked up as anywhere.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S149, S173},
};

use crate::{Expected, assert_errors, assert_no_errors, error, unknown, unknown_or_text};

const LR: &str = "lib/a.lr";

/// The error at a `new` whose object is `laros` in Laros.
fn no_new(laros: &str) -> Expected {
    error(S149 {
        word: "new",
        fix: NoteId::WriteInstead.with([laros]),
    })
}

/// The error at the `=` of a field whose value is `value`.
fn no_equals(field: &str, value: &str) -> Expected {
    error(S173::Field {
        fix: NoteId::WriteAColon.with([Arg::from(field), Arg::from(value)]),
    })
    .rewritten_as(":")
}

/// Where an object stands, with the names of each place declared, and `¤` for the object's type.
const PLACES: [&str; 6] = [
    "function void go(number a, string b, User user) {\n  log.info(§, a, b, user)\n}\n",
    "function void go(number a, string b, User user) {\n  log.info([a, §], b, user)\n}\n",
    "function void go(number a, string b, User user) {\n  mut Any it = Any { }\n  it = §\n  log.info(it, a, b, user)\n}\n",
    "function Any go(number a, string b, User user) {\n  log.info(a, b, user)\n  return §\n}\n",
    "function void go(number a, string b, User user) {\n  ¤ it = §\n  log.info(it, a, b, user)\n}\n",
    "number a = 1\nstring b = \"c\"\nUser user = User { name: \"a\" }\n¤ it = §\n",
];

fn with(place: &str, object: &str) -> String {
    let holds_a_record = ["Page", "Pair"].iter().any(|name| object.contains(name));
    let of_type = if holds_a_record {
        "Any"
    } else {
        "Map<string, number>"
    };
    format!(
        "record User {{ string name }}\nrecord Page<T> {{ T value }}\nrecord Pair<A, B> {{ A first; B second }}\nrecord Any {{ }}\n{}",
        place.replace('¤', of_type).replace('§', object)
    )
}

/// Asserts that each of `objects`, with its errors, has these alone in each place.
#[track_caller]
fn assert_in_every_place(objects: &[(&str, Vec<Expected>)]) {
    for place in PLACES {
        for (object, expected) in objects {
            println!("{object} in {place}");
            assert_errors(&[(LR, &with(place, object))], expected);
        }
    }
}

#[test]
fn the_types_of_another_language_behind_a_new_are_no_error_of_their_own() {
    let page = || no_new("Page { value: a }");
    let map = || no_new("{ \"a\": 1 }");
    assert_in_every_place(&[
        ("«new» Page<number> { value: a }", vec![page()]),
        ("«new» Page<int> { value: a }", vec![page()]),
        ("«new» Page<int>() { value: a }", vec![page()]),
        ("«new» Page<List<int>> { value: a }", vec![page()]),
        ("«new» Page<int[]> { value: a }", vec![page()]),
        (
            "«new» Page<Dictionary<string, bool>> { value: a }",
            vec![page()],
        ),
        (
            "«new» Pair<int, User> { first: a, second: user }",
            vec![no_new("Pair { first: a, second: user }")],
        ),
        (
            "«new» Page<int> {\n    value «=» a\n  }",
            vec![no_new("Page { … }"), no_equals("value", "a")],
        ),
        (
            "«new» Pair<int, bool>() {\n    first «=» 1,\n    second «=» true\n  }",
            vec![
                no_new("Pair { … }"),
                no_equals("first", "1"),
                no_equals("second", "true"),
            ],
        ),
        ("«new» Dictionary<string, int> { [\"a\"] = 1 }", vec![map()]),
        (
            "«new» Dictionary<string, int>() { [\"a\"] = 1 }",
            vec![map()],
        ),
        (
            "«new» Dictionary<string, int> { { \"a\", 1 } }",
            vec![map()],
        ),
        ("«new»() { [\"a\"] = 1 }", vec![map()]),
        ("«new»() { { \"a\", 1 } }", vec![map()]),
    ]);
}

#[test]
fn the_keys_and_the_values_behind_a_new_are_looked_up() {
    let key = || unknown("wrong1", None);
    let value = || unknown_or_text("wrong1");
    assert_in_every_place(&[
        (
            "«new» Page<int> { value: «wrong1» }",
            vec![no_new("Page { value: wrong1 }"), value()],
        ),
        (
            "«new» Dictionary<string, int> { [b] = a, [user.name] = 2 }",
            vec![no_new("{ b: a, user.name: 2 }")],
        ),
        (
            "«new» Dictionary<string, int> { [«wrong1»] = a }",
            vec![no_new("{ wrong1: a }"), key()],
        ),
        (
            "«new» Dictionary<string, int> { [\"a\"] = «wrong1» }",
            vec![no_new("{ \"a\": wrong1 }"), value()],
        ),
        (
            "«new» Dictionary<string, int> { { «wrong1», a } }",
            vec![no_new("{ wrong1: a }"), key()],
        ),
        (
            "«new»() { { b, «wrong1» } }",
            vec![no_new("{ b: wrong1 }"), value()],
        ),
    ]);
}

/// "In a map `a` is the variable's value", and in a record it's the field `a`.
#[test]
fn a_new_with_fields_is_a_map_or_a_record_by_the_type_that_is_declared_there() {
    let place = "function void go(string b) {\n  §\n  log.info(it, b)\n}\n";
    for (declaration, expected) in [
        (
            "Map<string, number> it = «new»() { b: 1 }",
            vec![no_new("{ b: 1 }")],
        ),
        (
            "User it = «new»() { name: b }",
            vec![no_new("User { name: b }")],
        ),
    ] {
        println!("{declaration}");
        assert_errors(&[(LR, &with(place, declaration))], &expected);
    }
}

/// What the advice writes, and a function called `new` with a comparison or a map beside it.
#[test]
fn records_and_maps_as_laros_writes_them_have_no_error() {
    for place in PLACES {
        for object in [
            "Page { value: a }",
            "Pair { first: a, second: user }",
            "{ \"a\": 1 }",
            "{ b: a, user.name: 2 }",
            "{ \"a\": { b: 1 } }",
        ] {
            println!("{object} in {place}");
            assert_no_errors(&[(LR, &with(place, object))]);
        }
    }
    let own = concat!(
        "function number new(number n = 1) { return n }\n",
        "function void go(number a, Map<string, number> m) {\n",
        "  Page<number> page = Page { value: new() }\n",
        "  Map<string, number> sizes = { \"a\": new(), \"b\": new(a) }\n",
        "  if (new() < a) { log.info(page, sizes) }\n",
        "  if (a < new(2)) { log.info(m[\"a\"]) }\n",
        "}\n",
    );
    assert_no_errors(&[(LR, &with(own, ""))]);
}
