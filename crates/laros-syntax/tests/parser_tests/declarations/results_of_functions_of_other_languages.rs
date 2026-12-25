//! `fn`, `func` and `def`, as Rust, Go and Python start a function, are one error whose advice is the
//! function in Laros, with a result type before its name (Language specification → Declarations →
//! The order of parts). One that isn't written comes from the body: what its `return` shows, `…`
//! where that isn't clear, and `void` where no `return` has a value.

use laros_diagnostics::{Arg, NoteId, messages::S156};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

const WORDS: [&str; 3] = ["fn", "func", "def"];

/// A body, and the result type that it shows.
const BODIES: [(&str, &str); 23] = [
    ("return 1", "number"),
    ("return 2 * 3", "number"),
    ("return \"c\"", "string"),
    ("return true", "boolean"),
    ("return x > 1", "boolean"),
    ("return [1, 2]", "List<number>"),
    ("g(x)\n  return 1", "number"),
    ("if (x) { return 1 }\n  return 2", "number"),
    ("if (x) { return 1 }\n  return null", "number?"),
    ("if (x) { return null }\n  return \"c\"", "string?"),
    // Nothing shows it, or only that it's a list.
    ("return []", "…"),
    ("return x", "…"),
    ("return g(x)", "…"),
    ("return x + 1", "…"),
    ("return x && y", "…"),
    ("if (x) { return 1 }\n  return x", "…"),
    // It gives nothing.
    ("", "void"),
    ("g(x)", "void"),
    ("x.y = 1", "void"),
    ("return", "void"),
    ("if (x) { return }\n  g(x)", "void"),
    // What a lambda in it gives is that one's own.
    ("g(() => { return 1 })", "void"),
    ("g(() => { return 1 })\n  return \"c\"", "string"),
];

/// Texts with `§` for a function.
const PLACES: [(Entry, &str); 4] = [
    (Entry::File, "§\nrecord R { string s }\n"),
    (Entry::File, "number n = 1\n§\n\nfunction void h() { }"),
    (Entry::File, "store S {\n  §\n  mut number n = 1\n}\n"),
    (Entry::Body, "§\ny = 2\n"),
];

/// The error at `word`, whose function in Laros has the result type `ty`, and the name and the
/// parameters `rest`.
fn no_such(start: usize, word: &str, ty: &str, rest: &str) -> Diag {
    diag(
        S156 {
            word,
            fix: NoteId::WriteOneLike.with([
                Arg::from(NoteId::AFunction),
                Arg::from(format!("function {ty} {rest} {{ … }}")),
            ]),
        },
        start..start + word.len(),
        word,
    )
}

#[test]
fn a_function_of_another_language_is_told_the_type_of_what_it_returns() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for word in WORDS {
            for (body, ty) in BODIES {
                let written = format!("{word} f(x) {{\n  {body}\n}}");
                let right = "function void f(string x) { g(x) }";
                wrong.extend(differs(place, &written, right, |start| {
                    no_such(start, word, ty, "f(… x)")
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * WORDS.len() * BODIES.len());
}

/// It's no guess, whatever the body gives.
#[test]
fn a_result_type_that_is_written_stands_in_the_advice() {
    let mut wrong = Vec::new();
    let headers = [
        ("fn", "fn f(x: number) -> number", "number"),
        ("fn", "fn f(x: number) -> string", "string"),
        ("def", "def f(x: number) -> string", "string"),
        ("func", "func f(x int) int", "number"),
        ("func", "func f(x int) string", "string"),
    ];
    for place in PLACES {
        for (word, header, ty) in headers {
            for body in ["return x", "return g(x)", "g(x)"] {
                let written = format!("{header} {{\n  {body}\n}}");
                let right = "function void f(string x) { g(x) }";
                wrong.extend(differs(place, &written, right, |start| {
                    no_such(start, word, ty, "f(number x)")
                }));
            }
        }
    }
    assert_none(&wrong, 3 * PLACES.len() * headers.len());
}

#[test]
fn the_trees_of_functions_of_other_languages_with_no_result_type() {
    let input = concat!(
        "fn save(x) { g(x) }\n",
        "func total(x) { return 1 }\n",
        "def first(x) { return x }\n",
        "function void ok() { }\n",
    );
    let error = |word: &str, ty: &str, name: &str| {
        let start = at(input, &format!("{word} {name}"), 0).start;
        no_such(start, word, ty, &format!("{name}(… x)"))
    };
    assert_parse(
        "functions_of_other_languages_with_no_result_type",
        Entry::File,
        input,
        &[
            error("fn", "void", "save"),
            error("func", "number", "total"),
            error("def", "…", "first"),
        ],
    );
}
