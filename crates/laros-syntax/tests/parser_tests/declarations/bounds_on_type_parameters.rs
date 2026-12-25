//! A bound on a type parameter, `<T extends Comparable>` as in TypeScript and Java, or `<T:
//! Comparable>` as in Rust, Swift and Kotlin. In Laros a function has it after its parameters,
//! `where T is Comparable`, and "a record, a union and a component can't" have one (Language
//! specification → Types → Generics, rule 2). So the one error of a function's bound writes its whole
//! header, and any other's leaves the bound out.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S156},
};
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error over `bound`, the first one of a declaration that starts at `start`.
fn no_bound(start: usize, written: &str, bound: &str, fix: &str) -> Diag {
    let before = written.find(bound).expect("the bound");
    let start = start + before;
    diag(
        S020 {
            expected: NoteId::Quoted.with([">"]),
            found: NoteId::Quoted.with([bound]),
            fix,
        },
        start..start + bound.len(),
        bound,
    )
}

/// A function's header, its first bound, and the header in Laros.
type Header = (&'static str, &'static str, &'static str);

const IN_LAROSS_ORDER: [Header; 10] = [
    (
        "function T first<T extends Comparable>(List<T> l)",
        "extends Comparable",
        "function T first<T>(List<T> l) where T is Comparable",
    ),
    (
        "function T first<T: Comparable>(List<T> l)",
        ": Comparable",
        "function T first<T>(List<T> l) where T is Comparable",
    ),
    (
        "function T first<T extends Comparable>(List<T> l, number n = 1)",
        "extends Comparable",
        "function T first<T>(List<T> l, number n = 1) where T is Comparable",
    ),
    (
        "function List<T> first<T extends Comparable>(\n  List<T> l,\n)",
        "extends Comparable",
        "function List<T> first<T>(List<T> l) where T is Comparable",
    ),
    // Two for one type parameter, and one for each of two.
    (
        "function T first<T extends Comparable & Named>(List<T> l)",
        "extends Comparable & Named",
        "function T first<T>(List<T> l) where T is Comparable, T is Named",
    ),
    (
        "function T first<T: Comparable + Named>(List<T> l)",
        ": Comparable + Named",
        "function T first<T>(List<T> l) where T is Comparable, T is Named",
    ),
    (
        "function T first<T extends Comparable, U extends Named>(List<T> l, U u)",
        "extends Comparable",
        "function T first<T, U>(List<T> l, U u) where T is Comparable, U is Named",
    ),
    (
        "function T first<T: Comparable, U: Named>(List<T> l, U u)",
        ": Comparable",
        "function T first<T, U>(List<T> l, U u) where T is Comparable, U is Named",
    ),
    // One of the two has none.
    (
        "function T first<T, U extends Named>(List<T> l, U u)",
        "extends Named",
        "function T first<T, U>(List<T> l, U u) where U is Named",
    ),
    (
        "function T first<T extends Comparable, U>(List<T> l, U u)",
        "extends Comparable",
        "function T first<T, U>(List<T> l, U u) where T is Comparable",
    ),
];

/// "What the advice already writes is no error of its own" (Declarations → The order of parts): not
/// a type after its name, and not one after the parameters.
const IN_TYPESCRIPTS_ORDER: [Header; 7] = [
    (
        "function first<T extends Comparable>(l: T[]): T",
        "extends Comparable",
        "function T first<T>(List<T> l) where T is Comparable",
    ),
    (
        "function first<T extends Comparable>(l: Array<T>): T | null",
        "extends Comparable",
        "function T? first<T>(List<T> l) where T is Comparable",
    ),
    (
        "function first<T extends Comparable>(List<T> l): T",
        "extends Comparable",
        "function T first<T>(List<T> l) where T is Comparable",
    ),
    (
        "function T first<T extends Comparable>(l: T[])",
        "extends Comparable",
        "function T first<T>(List<T> l) where T is Comparable",
    ),
    (
        "function first<T: Comparable>(l: T[]): T",
        ": Comparable",
        "function T first<T>(List<T> l) where T is Comparable",
    ),
    (
        "function first<T extends Comparable & Named>(l: T[]): T",
        "extends Comparable & Named",
        "function T first<T>(List<T> l) where T is Comparable, T is Named",
    ),
    (
        "function first<T extends Comparable, U extends Named>(l: T[], u: U): T",
        "extends Comparable",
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

/// The advice stands in place of the header, with no error and with the same tree around it.
#[track_caller]
fn assert_the_header_has_a_where(headers: &[Header]) {
    let mut wrong = Vec::new();
    for file in FUNCTIONS {
        for (written, bound, right) in headers {
            wrong.extend(differs((Entry::File, file), written, right, |start| {
                no_bound(start, written, bound, &format!("Write `{right}`."))
            }));
        }
    }
    assert_none(&wrong, FUNCTIONS.len() * headers.len());
}

#[test]
fn a_functions_bound_is_one_error_that_writes_its_header_with_a_where() {
    assert_the_header_has_a_where(&IN_LAROSS_ORDER);
}

#[test]
fn a_bound_in_a_header_in_typescripts_order_is_one_error_that_writes_it_in_laross() {
    assert_the_header_has_a_where(&IN_TYPESCRIPTS_ORDER);
}

/// The result type is what the function's `return` shows, and `…` where that isn't clear.
#[test]
fn a_function_with_a_bound_and_no_result_type_has_what_its_return_shows() {
    let mut wrong = Vec::new();
    let bodies = [
        ("return l[0]", "…", "T"),
        ("return 1", "number", "number"),
        ("g(l)", "void", "void"),
    ];
    let written = "function first<T extends Comparable>(l: T[])";
    let of = |ty: &str| format!("function {ty} first<T>(List<T> l) where T is Comparable");
    for (body, shown, filled) in bodies {
        let file = format!("§ {{ {body} }}\nrecord R {{ string s }}\n");
        wrong.extend(differs(
            (Entry::File, &file),
            written,
            &of(filled),
            |start| {
                let fix = format!("Write `{}`.", of(shown));
                no_bound(start, written, "extends Comparable", &fix)
            },
        ));
    }
    assert_none(&wrong, bodies.len());
}

/// An arrow function and one of Rust's or Swift's have their error at the word that Laros has none
/// of, and its advice has the bound too.
#[test]
fn the_advice_for_another_languages_function_has_its_bound_in_a_where() {
    let mut wrong = Vec::new();
    let right = "T first<T>(List<T> l) where T is Comparable";
    let several = "T first<T, U>(List<T> l, U u) where T is Comparable, U is Named";
    let arrow = "const first = <T extends Comparable>(l: T[]): T =>";
    let two = "const first = <T extends Comparable, U extends Named>(l: T[], u: U): T =>";
    for (header, word, like) in [
        (arrow, "const", right),
        (two, "const", several),
        ("fn first<T: Comparable>(l: Vec<T>) -> T", "fn", right),
        (
            "func first<T: Comparable, U: Named>(l: Array<T>, u: U) -> T",
            "func",
            several,
        ),
    ] {
        wrong.extend(differs(
            (Entry::File, "§\nrecord R { string s }\n"),
            &format!("{header} {{ return l[0] }}"),
            &format!("function {like} {{ return l[0] }}"),
            |start| {
                diag(
                    S156 {
                        word,
                        fix: NoteId::WriteOneLike.with([
                            Arg::from(NoteId::AFunction),
                            Arg::from(format!("function {like} {{ … }}")),
                        ]),
                    },
                    start..start + word.len(),
                    word,
                )
            },
        ));
    }
    assert_none(&wrong, 4);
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
fn the_trees_of_declarations_with_a_bound() {
    let input = concat!(
        "function T first<T extends Comparable>(List<T> l) { return l[0] }\n",
        "function last<T extends Comparable & Named>(l: T[]): T { return l[0] }\n",
        "record Pair<A: Comparable, B> { A a; B b }\n",
        "union Maybe<T extends Named> = Some(T value) | None\n",
        "component Row<A extends Comparable, B extends Named>(A a, B b) { <p>a</p> }\n",
        "function void ok<T>(T a) where T is Named { g(a) }\n",
    );
    let error = |bound: &str, nth: usize, fix: &str| {
        let start = at(input, bound, nth).start;
        no_bound(start, bound, bound, fix)
    };
    let checked = assert_parse(
        "declarations_with_a_bound",
        Entry::File,
        input,
        &[
            error(
                "extends Comparable",
                0,
                "Write `function T first<T>(List<T> l) where T is Comparable`.",
            ),
            error(
                "extends Comparable & Named",
                0,
                "Write `function T last<T>(List<T> l) where T is Comparable, T is Named`.",
            ),
            error(": Comparable", 0, "Remove `: Comparable`."),
            error("extends Named", 0, "Remove `extends Named`."),
            error("extends Comparable", 2, "Write `Row<A, B>`."),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 3);
}
