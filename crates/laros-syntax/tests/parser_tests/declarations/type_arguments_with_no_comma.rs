//! A `,` stands between two type arguments, as between a call's arguments: `Map<string, number>`
//! (Language specification → Types → Writing types). Without it, the error is at the second type,
//! where the `,` or the closing `>` was meant.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Entry, diag};

/// Where a type stands.
const PLACES: [(Entry, &str); 10] = [
    (Entry::File, "§ a = {}\nrecord R { string s }\n"),
    (Entry::File, "record R { § a; string s }\n"),
    (Entry::File, "function void f(§ a, number n) { g(a) }\n"),
    (
        Entry::File,
        "function § f() { return {} }\nrecord R { string s }\n",
    ),
    (Entry::File, "component A(§ a) {\n  <p>@{a.size}</p>\n}\n"),
    (
        Entry::File,
        "component A() {\n  mut § a = {}\n  <p>@{a.size}</p>\n}\n",
    ),
    (Entry::Body, "§ a = {}\ny = 2\n"),
    (Entry::Body, "g()\nmut § a = {}\ny = 2\n"),
    (Entry::Body, "f((§ a) => g(a))\ny = 2\n"),
    (Entry::Body, "f((number n, § a) => g(a))\ny = 2\n"),
];

/// What's written, the same with its `,`, and the type after the place for the `,`.
const ARGUMENTS: [(&str, &str, &str); 6] = [
    ("Map<string number>", "Map<string, number>", "number"),
    ("Map<string Todo>", "Map<string, Todo>", "Todo"),
    ("Map<string List<Todo>>", "Map<string, List<Todo>>", "List"),
    (
        "Map<List<string> number>",
        "Map<List<string>, number>",
        "number",
    ),
    (
        "List<Map<string number>>",
        "List<Map<string, number>>",
        "number",
    ),
    ("Map<string number>?", "Map<string, number>?", "number"),
];

#[test]
fn two_type_arguments_with_no_comma_between_them_are_one_error_at_the_second() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (written, right, second) in ARGUMENTS {
            let before = written.rfind(&format!(" {second}")).expect("a second type") + 1;
            wrong.extend(differs(place, written, right, |start| {
                let at = start + before;
                diag(
                    Code::S020,
                    at..at + second.len(),
                    second,
                    &format!("expected `,` or `>`, found `{second}`"),
                    "Add `,` or `>` here.",
                )
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * ARGUMENTS.len());
}
