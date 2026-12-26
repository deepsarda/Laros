//! Type arguments whose `>` is missing: "`<` is never closed" at that `<`, not a missing comma at the
//! name behind them (docs/errors.md → What a message says, rule 4). Nothing says where the `>` goes, so
//! `laros fix` writes none. The name, and all behind it, are read as they are behind a closed type.

use super::said;
use super::{Fix, assert_all_right, wrong_errors, wrong_in};
use crate::Entry;

/// A place for a type with a name behind it.
const PLACES: [(Entry, &str); 15] = [
    (
        Entry::File,
        "function § f() {\n  return a\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function void f(§ xs) {\n  g(xs)\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function void f(string a, § xs) { g(xs) }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "component C(§ xs) {\n  <p>a</p>\n}\nrecord R { string s }\n",
    ),
    (Entry::File, "record A { § xs }\nrecord R { string s }\n"),
    (
        Entry::File,
        "record A {\n  § xs\n  string b\n}\nrecord R { string s }\n",
    ),
    (Entry::File, "§ xs = a\nrecord R { string s }\n"),
    (Entry::File, "export § xs = a\nrecord R { string s }\n"),
    (
        Entry::File,
        "store S {\n  mut § xs = a\n}\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "interface I { function § f() }\nrecord R { string s }\n",
    ),
    (Entry::Body, "§ xs = a\nnumber y = 2\n"),
    (Entry::Body, "mut § xs = a\nnumber y = 2\n"),
    (
        Entry::File,
        "function void f(§ xs, number b) { g(xs) }\nrecord R { string s }\n",
    ),
    (Entry::Body, "x = (string a, § xs) => xs\nnumber y = 2\n"),
    (Entry::Body, "function § f() { return a }\nnumber y = 2\n"),
];

const TYPES: [[&str; 2]; 6] = [
    ["List«<»number", "List<number>"],
    ["List«<»number?", "List<number?>"],
    ["Map«<»string, number", "Map<string, number>"],
    ["Map«<»string, List<number>", "Map<string, List<number>>"],
    ["List«<»Shop.Item", "List<Shop.Item>"],
    ["Set«<»List<List<number>>", "Set<List<List<number>>>"],
];

#[test]
fn a_type_left_open_in_front_of_its_name_is_one_error_and_the_name_stays() {
    assert_all_right(PLACES.iter().flat_map(|&place| {
        TYPES.map(|[wrong, right]| {
            wrong_in(place, (wrong, right), &said::types_never_closed(), Fix::No)
        })
    }));
}

/// The type ends the line, or something closes around it.
#[test]
fn a_type_left_open_with_no_name_behind_it_is_one_error() {
    let cases = [
        (Entry::Body, "if (x is List«<»number) { g() }\n"),
        (Entry::Body, "x = a is List«<»number\nnumber y = 2\n"),
        (Entry::Body, "x = a is List«<»number"),
        (Entry::File, "newtype Ids(List«<»string)\n"),
        (Entry::File, "union U = A(List«<»string)\n"),
    ];
    assert_all_right(
        cases.map(|(entry, text)| wrong_errors(entry, text, &said::types_never_closed(), Fix::No)),
    );
}
