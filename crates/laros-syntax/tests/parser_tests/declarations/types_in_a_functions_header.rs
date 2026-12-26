//! What's wrong with the types in a function's header is one error, wherever the function stands: they stand
//! behind their names, as in TypeScript, or there are none, as in JavaScript. The quick fix swaps each type with
//! its name and changes nothing else, so there's none where one of them isn't a type in Laros.

use laros_diagnostics::messages::{S103, S104};

use crate::around::{assert_none, differs};
use crate::type_errors::no_types;
use crate::{Diag, Entry, diag};

/// Texts with `§` for the header of a function, from its return type or its name to its `)` or the type behind
/// that.
const PLACES: [(Entry, &str); 6] = [
    (
        Entry::File,
        "function § { return a }\nrecord Below { string s }\n",
    ),
    (
        Entry::File,
        "export function § {\n  return a\n}\nnumber n = 1\n",
    ),
    (
        Entry::File,
        "record R { string s }\nimpl R {\n  function § { return a }\n  function void g() { h() }\n}\n",
    ),
    (
        Entry::File,
        "store S {\n  mut number n = 1\n  function § { return a }\n  number m = 2\n}\n",
    ),
    (
        Entry::File,
        "component C() {\n  function § { return a }\n  <p>a</p>\n}\nnumber n = 1\n",
    ),
    (Entry::Body, "function § { return a }\nx = 1\n"),
];

/// Asserts that `header` is the one `error`, which starts where the header does, in each place.
#[track_caller]
fn assert_one_error(header: &str, error: impl Fn(usize) -> Diag) {
    let right = "number f(number a, string b)";
    let wrong: Vec<_> = PLACES
        .into_iter()
        .filter_map(|place| differs(place, header, right, &error))
        .collect();
    assert_none(&wrong, PLACES.len());
}

/// The error at `first`, the first type of `header` that stands behind its name, or behind the parentheses.
fn types_behind(start: usize, header: &str, first: &str) -> Diag {
    let at = start + header.find(first).expect("it's in the header");
    diag(S104::Function {}, at..at + first.len(), first)
}

#[test]
fn types_behind_their_names_are_one_error_that_swaps_them_all() {
    for (header, first, changed, right) in [
        (
            "f(a: number, b: string): number",
            "a: number",
            "f(a: number, b: string): number",
            "number f(number a, string b)",
        ),
        (
            "f(number a, string b): number",
            ": number",
            "f(number a, string b): number",
            "number f(number a, string b)",
        ),
        (
            "number f(a: number, b: string)",
            "a: number",
            "a: number, b: string",
            "number a, string b",
        ),
        (
            "number f(a number, b string)",
            "a number",
            "a number, b string",
            "number a, string b",
        ),
        // What it gives back isn't told by its types.
        (
            "f(a: number, b: string)",
            "a: number",
            "a: number, b: string",
            "number a, string b",
        ),
        (
            "f(a: number, string b)",
            "a: number",
            "a: number",
            "number a",
        ),
    ] {
        assert_one_error(header, |start| {
            let from = start + header.find(changed).expect("it's in the header");
            let error = types_behind(start, header, first);
            let changed = from..from + changed.len();
            if error.at == changed {
                error.safe(right)
            } else {
                error.safe_over(changed, right)
            }
        });
    }
}

#[test]
fn a_type_of_another_language_behind_its_name_leaves_the_header_with_no_quick_fix() {
    for header in [
        "f(a: number[], b: string): number",
        "f(a: number, b: string | null): number",
        "f(a: number, b: string): Promise<number>",
        "number f(a: number, b: string[])",
    ] {
        let end = header.find([',']).expect("two parameters");
        let first = &header[header.find('(').expect("parameters") + 1..end];
        assert_one_error(header, |start| types_behind(start, header, first));
    }
}

#[test]
fn a_header_with_no_types_is_one_error_over_all_of_it() {
    assert_one_error("f(a, b)", |start| {
        let message = S103::FunctionAndParameters { name: "f" };
        diag(message, start..start + "f(a, b)".len(), "f(a, b)")
    });
}

#[test]
fn parameters_with_no_types_in_a_function_with_one_are_one_error_from_the_first_to_the_last() {
    for (header, names, written) in [
        ("number f(a, b)", "`a` and `b`", "a, b"),
        (
            "number f(a, string b, c, d)",
            "`a`, `c` and `d`",
            "a, string b, c, d",
        ),
    ] {
        assert_one_error(header, |start| {
            let at = start + "number f(".len();
            no_types(names, "a", at..at + written.len(), written)
        });
    }
}
