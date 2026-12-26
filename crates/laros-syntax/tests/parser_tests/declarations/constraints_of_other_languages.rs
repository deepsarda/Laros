//! A constraint as Rust, Swift, C# and Java write it. In Laros it's `where T is Comparable`:
//! `Constraint = "where" identifier "is" TypeName { "," identifier "is" TypeName }` (Language
//! specification → Types → Generics). So `where T: Comparable` is one error at the first `:`, whose
//! advice writes the whole clause: "what the advice already writes is no error of its own"
//! (Declarations → The order of parts). A bound with braces, `<T extends { id: string }>`, names no
//! interface, and "a constraint limits a type parameter to types that implement an interface" (Types →
//! Generics, rule 2), so there the advice has no `where`.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S156},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, diag};

/// Functions with `§` for what stands after their `where`.
const FUNCTIONS: [&str; 5] = [
    "function T a<T, U>(T l, U u) where § { return l }\nrecord R { string s }\n",
    "number n = 1\nfunction T a<T, U>(T l, U u)\n  where § {\n  return l\n}\n\nrecord R { string s }\n",
    "record R { string s }\nimpl R {\n  function T a<T, U>(T l, U u) where § { return l }\n  function number one() { return 1 }\n}\n",
    "component A() {\n  function T a<T, U>(T l, U u) where § { return l }\n  <p>a</p>\n}\nrecord R { string s }\n",
    "record R { string s }\nfunction T a<T, U>(T l, U u) where § { return l }",
];

/// What stands after a `where`, what's found first in place of an `is`, after which text, and the
/// constraints in Laros.
const CLAUSES: [(&str, &str, &str, &str); 15] = [
    ("T: Comparable", "T", ":", "T is Comparable"),
    ("T : Comparable", "T ", ":", "T is Comparable"),
    ("T:is Comparable", "T", ":", "T is Comparable"),
    ("T extends Comparable", "T ", "extends", "T is Comparable"),
    (
        "T implements Comparable",
        "T ",
        "implements",
        "T is Comparable",
    ),
    // Several, each written that way or only one of them.
    (
        "T: Comparable, U: Named",
        "T",
        ":",
        "T is Comparable, U is Named",
    ),
    (
        "T: is Comparable, T: Named",
        "T",
        ":",
        "T is Comparable, T is Named",
    ),
    (
        "T is Comparable, U: Named",
        "T is Comparable, U",
        ":",
        "T is Comparable, U is Named",
    ),
    // Two for one type parameter, as Rust and Java join them.
    (
        "T: Comparable + Named",
        "T",
        ":",
        "T is Comparable, T is Named",
    ),
    (
        "T extends Comparable & Named",
        "T ",
        "extends",
        "T is Comparable, T is Named",
    ),
    // C# lists them, with words that name no interface among them, and has a `where` for each.
    (
        "T : Named, Comparable",
        "T ",
        ":",
        "T is Named, T is Comparable",
    ),
    ("T : class, Named, new()", "T ", ":", "T is Named"),
    ("T : struct, Named", "T ", ":", "T is Named"),
    (
        "T : notnull, Named, Comparable where U : Sized",
        "T ",
        ":",
        "T is Named, T is Comparable, U is Sized",
    ),
    (
        "T : Comparable where U : Named",
        "T ",
        ":",
        "T is Comparable, U is Named",
    ),
];

#[test]
fn a_constraint_with_another_sign_or_word_is_one_error_that_writes_the_whole_clause() {
    let mut wrong = Vec::new();
    for file in FUNCTIONS {
        for (written, before, found, right) in CLAUSES {
            wrong.extend(differs((Entry::File, file), written, right, |start| {
                let start = start + before.len();
                diag(
                    S020::WithAdvice {
                        expected: NoteId::Quoted.with(["is"]),
                        found: NoteId::Quoted.with([found]),
                        fix: NoteId::WriteType.with([format!("where {right}")]),
                    },
                    start..start + found.len(),
                    found,
                )
            }));
        }
    }
    assert_none(&wrong, FUNCTIONS.len() * CLAUSES.len());
}

/// Methods of C#: the words the error is at, the rest of the header, and the header in Laros.
/// `class`, `struct` and `new()` are no interfaces.
const METHODS: [(&str, &str, &str); 10] = [
    (
        "public",
        " T First<T>(List<T> l) where T : Named",
        "T first<T>(List<T> l) where T is Named",
    ),
    (
        "T First",
        "<T, U>(List<T> l, U u) where T : Named where U : Comparable",
        "T first<T, U>(List<T> l, U u) where T is Named, U is Comparable",
    ),
    (
        "T First",
        "<T>(List<T> l)\n    where T : Named",
        "T first<T>(List<T> l) where T is Named",
    ),
    (
        "public static",
        " T First<T>(List<T> l) where T : class, new()",
        "T first<T>(List<T> l)",
    ),
    (
        "static",
        " T First<T>(List<T> l) where T : struct",
        "T first<T>(List<T> l)",
    ),
    (
        "public",
        " T First<T>(List<T> l) where T : Named, new()",
        "T first<T>(List<T> l) where T is Named",
    ),
    (
        "public",
        " T First<T>(List<T> l) where T : class, Named, new()",
        "T first<T>(List<T> l) where T is Named",
    ),
    (
        "public",
        " T First<T>(List<T> l) where T : notnull, Named",
        "T first<T>(List<T> l) where T is Named",
    ),
    (
        "public",
        " T First<T>(List<T> l) where T : Named, Comparable",
        "T first<T>(List<T> l) where T is Named, T is Comparable",
    ),
    (
        "public",
        " T First<T, U>(List<T> l, U u) where T : class, Named where U : Comparable",
        "T first<T, U>(List<T> l, U u) where T is Named, U is Comparable",
    ),
];

#[test]
fn a_method_of_csharp_with_constraints_is_one_error_that_writes_its_header_with_them() {
    let files = [
        "§\nrecord R { string s }\n",
        "number n = 1\n§\n\nfunction void f() { g() }\n",
        "component A() {\n  §\n  <p>a</p>\n}\nrecord R { string s }\n",
        "function void f() {\n  §\n  g()\n}\nrecord R { string s }\n",
    ];
    let mut wrong = Vec::new();
    for file in files {
        for (words, rest, right) in METHODS {
            for block in [" { return l[0]; }", "\n{\n  return l[0];\n}"] {
                let written = format!("{words}{rest}{block}");
                let valid = format!("function {right} {{ return l[0] }}");
                wrong.extend(differs((Entry::File, file), &written, &valid, |start| {
                    let told = if words == "T First" {
                        "T First(…)"
                    } else {
                        words
                    };
                    diag(
                        S156 {
                            word: told,
                            fix: NoteId::WriteOneLike.with([
                                Arg::from(NoteId::AFunction),
                                Arg::from(format!("function {right} {{ … }}")),
                            ]),
                        },
                        start..start + words.len(),
                        words,
                    )
                }));
            }
        }
    }
    assert_none(&wrong, files.len() * METHODS.len() * 2);
}

/// Bounds of a type parameter with braces of their own.
const BOUNDS: [&str; 3] = [
    "extends { id: string }",
    "extends {\n    id: string\n    tags: string[]\n  }",
    "extends { id: { a: string } }",
];

/// The error over `bound`, which starts at `start`. What was found is quoted up to the end of its
/// line, and what to remove as one line.
fn no_bound(start: usize, bound: &str, fix: impl Fn(&str) -> String) -> Diag {
    let found = bound.lines().next().expect("a bound");
    let quoted = bound.split_whitespace().collect::<Vec<_>>().join(" ");
    diag(
        S020::WithAdvice {
            expected: NoteId::Quoted.with([">"]),
            found: NoteId::Quoted.with([found]),
            fix: fix(&quoted),
        },
        start..start + bound.len(),
        bound,
    )
}

#[test]
fn a_bound_with_braces_is_one_error_that_leaves_it_out() {
    let mut wrong = Vec::new();
    let declared = [
        "record A<T §> { T a }",
        "union A<T §> = Some(T a) | None",
        "component A<T §>(T a) { <p>b</p> }",
    ];
    for declaration in declared {
        let place = format!("number n = 1\n{declaration}\nrecord R {{ string s }}\n");
        for bound in BOUNDS {
            wrong.extend(differs((Entry::File, &place), bound, "", |start| {
                no_bound(start, bound, |quoted| format!("Remove `{quoted}`."))
            }));
        }
    }
    assert_none(&wrong, declared.len() * BOUNDS.len());
}

/// A function's advice is its whole header, in Laros's order.
#[test]
fn a_functions_bound_with_braces_is_one_error_that_writes_its_header_without_it() {
    let mut wrong = Vec::new();
    let place = "number n = 1\n§ { return l }\nrecord R { string s }\n";
    let headers = [
        ("function T a<T ", ">(T l)"),
        ("function a<T ", ">(l: T): T"),
    ];
    for (before, after) in headers {
        for bound in BOUNDS {
            let written = format!("{before}{bound}{after}");
            let right = "function T a<T>(T l)";
            wrong.extend(differs((Entry::File, place), &written, right, |start| {
                no_bound(start + before.len(), bound, |_| format!("Write `{right}`."))
            }));
        }
    }
    assert_none(&wrong, headers.len() * BOUNDS.len());
}
