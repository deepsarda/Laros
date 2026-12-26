//! A bound on a type parameter, `<T extends Comparable>` as in TypeScript and Java, or `<T:
//! Comparable>` as in Rust, Swift and Kotlin. In Laros a function has it after its parameters,
//! `where T is Comparable`, and "a record, a union and a component can't" have one (Language
//! specification → Types → Generics, rule 2). So the quick fix of a
//! function's moves it there, and the error of any other's says to leave it out.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S198},
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_errors, at, diag};

/// The error over `bound`, the first one of a record, a union or a component that starts at `start`.
fn no_bound(start: usize, written: &str, bound: &str, fix: &str) -> Diag {
    let before = written.find(bound).expect("the bound");
    let start = start + before;
    diag(
        S020::WithAdvice {
            expected: NoteId::Quoted.with([">"]),
            found: NoteId::Quoted.with([bound]),
            fix,
        },
        start..start + bound.len(),
        bound,
    )
}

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

/// The type parameters that `Box` has, the first bound, the same in Laros, and the advice: one bound
/// is removed, and of several each is.
const OF_OTHERS: [(&str, &str, &str, &str); 8] = [
    (
        "Box<T extends Comparable>",
        "extends Comparable",
        "Box<T>",
        "Remove `extends Comparable`.",
    ),
    (
        "Box<T: Comparable>",
        ": Comparable",
        "Box<T>",
        "Remove `: Comparable`.",
    ),
    (
        "Box<T extends Comparable & Named>",
        "extends Comparable & Named",
        "Box<T>",
        "Remove `extends Comparable & Named`.",
    ),
    (
        "Box<T, U extends Named>",
        "extends Named",
        "Box<T, U>",
        "Remove `extends Named`.",
    ),
    (
        "Box<T extends Comparable, U>",
        "extends Comparable",
        "Box<T, U>",
        "Remove `extends Comparable`.",
    ),
    (
        "Box<T extends Comparable, U extends Named>",
        "extends Comparable",
        "Box<T, U>",
        "Write `Box<T, U>`.",
    ),
    (
        "Box<T: Comparable, U: Named>",
        ": Comparable",
        "Box<T, U>",
        "Write `Box<T, U>`.",
    ),
    (
        "Box<T extends Comparable, U: Named>",
        "extends Comparable",
        "Box<T, U>",
        "Write `Box<T, U>`.",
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

/// The advice names no `where`, which would be the next error here.
#[test]
fn the_bound_of_a_record_a_union_or_a_component_is_one_error_that_leaves_it_out() {
    let mut wrong = Vec::new();
    for file in OTHERS {
        for (written, bound, right, fix) in OF_OTHERS {
            assert!(!fix.contains("where"), "{fix}");
            wrong.extend(differs((Entry::File, file), written, right, |start| {
                no_bound(start, written, bound, fix)
            }));
        }
    }
    assert_none(&wrong, OTHERS.len() * OF_OTHERS.len());
}

#[test]
fn the_errors_of_declarations_with_a_bound() {
    let input = concat!(
        "function T first<T extends Comparable>(List<T> l) { return l[0] }\n",
        "function T last<T extends Comparable & Named>(List<T> l) { return l[0] }\n",
        "record Pair<A: Comparable, B> { A a; B b }\n",
        "union Maybe<T extends Named> = Some(T value) | None\n",
        "component Row<A extends Comparable, B extends Named>(A a, B b) { <p>a</p> }\n",
        "function void ok<T>(T a) where T is Named { g(a) }\n",
    );
    let error = |bound: &str, nth: usize, fix: &str| {
        let start = at(input, bound, nth).start;
        no_bound(start, bound, bound, fix)
    };
    let moved = |bound: &str, nth: usize| limit(at(input, bound, nth).start, bound, "T", bound);
    let from = at(input, " extends", 0).start;
    let to = at(input, " { return", 0).start;
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            moved("extends Comparable", 0)
                .safe_over(from..to, ">(List<T> l) where T is Comparable"),
            moved("extends Comparable & Named", 0),
            error(": Comparable", 0, "Remove `: Comparable`."),
            error("extends Named", 0, "Remove `extends Named`."),
            error("extends Comparable", 2, "Write `Row<A, B>`."),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 3);
}
