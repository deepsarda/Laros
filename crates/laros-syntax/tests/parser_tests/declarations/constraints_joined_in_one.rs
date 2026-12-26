//! `where T is Comparable & Named`, as TypeScript and Java join two bounds, and `where T is Comparable,
//! Named`, as C# lists them. Laros writes a constraint for each: `Constraint = "where" identifier "is"
//! TypeName { "," identifier "is" TypeName }` (Language specification → Types → Generics). So it's one
//! error, whose advice is the whole clause. Each name is an interface, so there's no record to declare.

use laros_diagnostics::{NoteId, messages::S020};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, diag};

/// The one error at the first `&` of `joined`, which starts at `start`: a comma goes there. `right` is
/// the whole clause in Laros.
fn joined_in_one(start: usize, joined: &str, right: &str) -> Diag {
    let start = start + joined.find('&').expect("a sign");
    diag(
        S020::WithAdvice {
            expected: NoteId::Quoted.with([","]),
            found: NoteId::Quoted.with(["&"]),
            fix: NoteId::WriteType.with([format!("where {right}")]),
        },
        start..start + 1,
        "&",
    )
}

/// What stands after a `where`: what's before the joined names, the names, what's after them, and
/// the constraints in Laros.
const CLAUSES: [(&str, &str, &str, &str); 5] = [
    (
        "T is ",
        "Comparable & Named",
        "",
        "T is Comparable, T is Named",
    ),
    (
        "T is ",
        "Comparable & Named & Sized",
        "",
        "T is Comparable, T is Named, T is Sized",
    ),
    (
        "T is ",
        "Comparable & Named",
        ", U is Sized",
        "T is Comparable, T is Named, U is Sized",
    ),
    (
        "T is Sized, U is ",
        "Comparable & Named",
        "",
        "T is Sized, U is Comparable, U is Named",
    ),
    (
        "T is ",
        "Comparable\n    & Named",
        "",
        "T is Comparable, T is Named",
    ),
];

/// Functions with `§` for what stands after their `where`.
const FUNCTIONS: [&str; 5] = [
    "function T a<T, U>(T l, U u) where § { return l }\nrecord R { string s }\n",
    "number n = 1\nfunction T a<T, U>(T l, U u)\n  where § {\n  return l\n}\n\nrecord R { string s }\n",
    "record R { string s }\nimpl R {\n  function T a<T, U>(T l, U u) where § { return l }\n  function number one() { return 1 }\n}\n",
    "component A() {\n  function T a<T, U>(T l, U u) where § { return l }\n  <p>a</p>\n}\nrecord R { string s }\n",
    "record R { string s }\nfunction T a<T, U>(T l, U u) where § { return l }",
];

#[test]
fn two_interfaces_joined_after_is_are_one_error_that_writes_a_constraint_for_each() {
    let mut wrong = Vec::new();
    for file in FUNCTIONS {
        for (before, joined, after, right) in CLAUSES {
            let written = format!("{before}{joined}{after}");
            wrong.extend(differs((Entry::File, file), &written, right, |start| {
                joined_in_one(start + before.len(), joined, right)
            }));
        }
    }
    assert_none(&wrong, FUNCTIONS.len() * CLAUSES.len());
}

/// What stands after a `where` with a second interface after a comma, `Named`, and the constraints in
/// Laros.
const LISTED: [(&str, &str); 5] = [
    ("T is Comparable, Named", "T is Comparable, T is Named"),
    (
        "T is Comparable, Named, Sized",
        "T is Comparable, T is Named, T is Sized",
    ),
    (
        "T is Comparable, Named, U is Sized",
        "T is Comparable, T is Named, U is Sized",
    ),
    (
        "U is Sized, T is Comparable, Named",
        "U is Sized, T is Comparable, T is Named",
    ),
    ("T is Comparable,\n    Named", "T is Comparable, T is Named"),
];

/// The error is at that name, where another `T is` goes.
#[test]
fn a_second_interface_after_a_comma_is_one_error_that_writes_a_constraint_for_each() {
    let mut wrong = Vec::new();
    for file in FUNCTIONS {
        for (written, right) in LISTED {
            wrong.extend(differs((Entry::File, file), written, right, |start| {
                let start = start + written.find("Named").expect("the second interface");
                diag(
                    S020::WithAdvice {
                        expected: NoteId::Quoted.with(["T is"]),
                        found: NoteId::Quoted.with(["Named"]),
                        fix: NoteId::WriteType.with([format!("where {right}")]),
                    },
                    start..start + "Named".len(),
                    "Named",
                )
            }));
        }
    }
    assert_none(&wrong, FUNCTIONS.len() * LISTED.len());
}
