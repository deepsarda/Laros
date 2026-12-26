//! A bound on a type parameter, `<T extends Comparable>` as in TypeScript and Java, or `<T:
//! Comparable>` as in Rust, Swift and Kotlin. In Laros a function has it after its parameters,
//! `where T is Comparable`, and "a record, a union and a component can't" have one (Language
//! specification → Types → Generics, rule 2). So the quick fix of a
//! function's moves it there, and any other's takes it out.

use laros_diagnostics::messages::S198;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, diag};

/// A function's header, the type parameter that has the first bound, that bound, and the header in Laros.
type Header = (&'static str, &'static str, &'static str, &'static str);

const HEADERS: [Header; 6] = [
    (
        "function T first<T extends Comparable>(List<T> l)",
        "T",
        "extends Comparable",
        "function T first<T>(List<T> l) where T is Comparable",
    ),
    (
        "function T first<T: Comparable>(List<T> l, number n = 1)",
        "T",
        ": Comparable",
        "function T first<T>(List<T> l, number n = 1) where T is Comparable",
    ),
    (
        "function List<T> first<T extends Comparable>(\n  List<T> l,\n)",
        "T",
        "extends Comparable",
        "function List<T> first<T>(\n  List<T> l,\n) where T is Comparable",
    ),
    (
        "function T first<T extends Comparable, U extends Named>(List<T> l, U u)",
        "T",
        "extends Comparable",
        "function T first<T, U>(List<T> l, U u) where T is Comparable, U is Named",
    ),
    // One of the two has none.
    (
        "function T first<T, U: Named>(List<T> l, U u)",
        "U",
        ": Named",
        "function T first<T, U>(List<T> l, U u) where U is Named",
    ),
    (
        "function T first<T extends Comparable, U>(List<T> l, U u)",
        "T",
        "extends Comparable",
        "function T first<T, U>(List<T> l, U u) where T is Comparable",
    ),
];

/// Bounds that aren't the name of one interface, and a header that has a `where` already.
const WITHOUT_A_QUICK_FIX: [Header; 4] = [
    (
        "function T first<T extends Comparable & Named>(List<T> l)",
        "T",
        "extends Comparable & Named",
        "function T first<T>(List<T> l) where T is Comparable, T is Named",
    ),
    (
        "function T first<T: Comparable + Named>(List<T> l)",
        "T",
        ": Comparable + Named",
        "function T first<T>(List<T> l) where T is Comparable, T is Named",
    ),
    (
        "function T first<T extends { id: string }>(List<T> l)",
        "T",
        "extends { id: string }",
        "function T first<T>(List<T> l)",
    ),
    (
        "function T first<T, U extends Named>(List<T> l, U u) where T is Comparable",
        "U",
        "extends Named",
        "function T first<T, U>(List<T> l, U u) where T is Comparable, U is Named",
    ),
];

/// Where a function that's declared can have a `where`, with `§` for its header: "that includes a
/// method in an `impl`".
const FUNCTIONS: [&str; 5] = [
    "§ { return l[0] }\nrecord R { string s }\n",
    "number n = 1\n§ {\n  return l[0]\n}\n\nrecord R { string s }\n",
    "record R { string s }\nimpl R {\n  § { return l[0] }\n  function number one() { return 1 }\n}\n",
    "component A() {\n  § { return l[0] }\n  <p>a</p>\n}\nrecord R { string s }\n",
    "record R { string s }\n§ { return l[0] }",
];

/// The error over the `bound` of the type parameter `name` in `written`, a function's header that starts at
/// `start`.
fn limit(start: usize, written: &str, name: &str, bound: &str) -> Diag {
    let start = start + written.find(bound).expect("the bound");
    diag(S198::Limit { name }, start..start + bound.len(), bound)
}

/// The quick fix takes each bound out and writes it behind the parameters.
#[test]
fn a_functions_bound_is_one_error_that_moves_it_behind_a_where() {
    let mut wrong = Vec::new();
    for file in FUNCTIONS {
        for (written, name, bound, right) in HEADERS {
            wrong.extend(differs((Entry::File, file), written, right, |start| {
                let before = written.find(bound).expect("the bound");
                let same = written[..before].trim_end().len();
                assert_eq!(written[..same], right[..same]);
                limit(start, written, name, bound)
                    .safe_over(start + same..start + written.len(), &right[same..])
            }));
        }
    }
    assert_none(&wrong, FUNCTIONS.len() * HEADERS.len());
}

#[test]
fn a_bound_that_isnt_one_interface_or_stands_beside_a_where_has_no_quick_fix() {
    let mut wrong = Vec::new();
    for file in FUNCTIONS {
        for (written, name, bound, right) in WITHOUT_A_QUICK_FIX {
            wrong.extend(differs((Entry::File, file), written, right, |start| {
                limit(start, written, name, bound)
            }));
        }
    }
    assert_none(&wrong, FUNCTIONS.len() * WITHOUT_A_QUICK_FIX.len());
}

/// The type parameters that `Box` has, the one with the first bound, that bound, and what the quick fix replaces
/// with what.
const OF_OTHERS: [(&str, &str, &str, [&str; 2]); 5] = [
    (
        "Box<T extends Comparable>",
        "T",
        "extends Comparable",
        [" extends Comparable", ""],
    ),
    (
        "Box<T: Comparable>",
        "T",
        ": Comparable",
        [": Comparable", ""],
    ),
    (
        "Box<T, U extends Named>",
        "U",
        "extends Named",
        [" extends Named", ""],
    ),
    (
        "Box<T extends Comparable, U>",
        "T",
        "extends Comparable",
        [" extends Comparable", ""],
    ),
    // One error, whose quick fix takes out both.
    (
        "Box<T extends Comparable, U: Named>",
        "T",
        "extends Comparable",
        [" extends Comparable, U: Named", ", U"],
    ),
];

/// Declarations that take type parameters and no `where`, with `§` for their name and those.
const OTHERS: [&str; 6] = [
    "record § { T item }\nnumber n = 1\n",
    "export record § {\n  T item\n  number n\n}\nnumber n = 1\n",
    "union § = Some(T value) | None\nnumber n = 1\n",
    "component §(T item) { <p>a</p> }\nnumber n = 1\n",
    "export component §(T item, number n = 1) {\n  <p>@{n}</p>\n}\nnumber m = 1\n",
    "number n = 1\ncomponent §(T item) uses Cart { <p>a</p> }",
];

#[test]
fn the_bound_of_a_record_a_union_or_a_component_is_one_error_that_takes_it_out() {
    let mut wrong = Vec::new();
    for file in OTHERS {
        for (written, name, bound, [over, left]) in OF_OTHERS {
            let right = written.replace(over, left);
            wrong.extend(differs((Entry::File, file), written, &right, |start| {
                let range = |text: &str| {
                    let start = start + written.find(text).expect("a part of it");
                    start..start + text.len()
                };
                let error = diag(S198::LimitElsewhere { name }, range(bound), bound);
                if over == bound {
                    error.safe(left)
                } else {
                    error.safe_over(range(over), left)
                }
            }));
        }
    }
    assert_none(&wrong, OTHERS.len() * OF_OTHERS.len());
}
