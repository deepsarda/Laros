//! `fn f(a: number, b: number) { }`, and with `func` and `def`: the advice is the function in Laros,
//! and it keeps the parameters that were written. One with its type after its name, or with a type
//! of another language, stands there as Laros has it, and one with no type has a `…` (Language
//! specification → Declarations → The order of parts). The result type is in
//! `results_of_functions_of_other_languages.rs`.

use laros_diagnostics::{Arg, NoteId, messages::S156};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

const WORDS: [&str; 3] = ["fn", "func", "def"];

/// The parameters that are written, those of the advice, and the same with each `…` filled in.
type Params = (&'static str, &'static str, &'static str);

const PARAMS: [Params; 14] = [
    ("()", "()", "()"),
    (
        "(a: number, b: number)",
        "(number a, number b)",
        "(number a, number b)",
    ),
    ("(a: string)", "(string a)", "(string a)"),
    (
        "(\n  a: number,\n  b: string,\n)",
        "(number a, string b)",
        "(number a, string b)",
    ),
    // Laros's own order.
    (
        "(number a, string b)",
        "(number a, string b)",
        "(number a, string b)",
    ),
    // No type, on both or on one.
    ("(a, b)", "(… a, … b)", "(string a, string b)"),
    ("(a)", "(… a)", "(string a)"),
    ("(a: number, b)", "(number a, … b)", "(number a, string b)"),
    ("(a, b: number)", "(… a, number b)", "(string a, number b)"),
    // A type as another language writes it.
    (
        "(a: string[], b: string | null)",
        "(List<string> a, string? b)",
        "(List<string> a, string? b)",
    ),
    (
        "(a: int, b: Array<User>)",
        "(number a, List<User> b)",
        "(number a, List<User> b)",
    ),
    (
        "(a: Map<string, HTMLElement>)",
        "(Map<string, dom.HTMLElement> a)",
        "(Map<string, dom.HTMLElement> a)",
    ),
    // A value, which tells the type where none is written.
    ("(a: number = 1)", "(number a = 1)", "(number a = 1)"),
    (
        "(a = 1, b = \"c\")",
        "(number a = 1, string b = \"c\")",
        "(number a = 1, string b = \"c\")",
    ),
];

/// Texts with `§` for a function.
const PLACES: [(Entry, &str); 4] = [
    (Entry::File, "§\nrecord R { string s }\n"),
    (Entry::File, "number n = 1\n§\n\nfunction void h() { }"),
    (Entry::File, "store S {\n  §\n  mut number n = 1\n}\n"),
    (Entry::Body, "§\ny = 2\n"),
];

/// The one error, at `word`. `like` is the header in Laros behind its `function`.
fn no_such(start: usize, word: &str, like: &str) -> Diag {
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
}

/// The advice stands in place of the function, with no error and with the same tree around it.
#[test]
fn the_advice_for_a_function_of_another_language_keeps_its_parameters() {
    let mut wrong = Vec::new();
    let bodies = [("{ }", "void"), ("{ return 1 }", "number")];
    for place in PLACES {
        for word in WORDS {
            for (written, laros, filled) in PARAMS {
                for (body, ty) in bodies {
                    wrong.extend(differs(
                        place,
                        &format!("{word} f{written} {body}"),
                        &format!("function {ty} f{filled} {body}"),
                        |start| no_such(start, word, &format!("{ty} f{laros}")),
                    ));
                }
            }
        }
    }
    let all = PLACES.len() * WORDS.len() * PARAMS.len() * bodies.len();
    assert_none(&wrong, all);
}

/// Go has the type after the name with no `:`, and Rust, Swift and Python have the result type after
/// a `->`.
#[test]
fn the_advice_keeps_the_parameters_of_a_header_with_its_result_type() {
    let mut wrong = Vec::new();
    let headers = [
        (
            "fn",
            "fn f(a: number, b: number) -> number",
            "number f(number a, number b)",
        ),
        (
            "fn",
            "fn f(a: string, b: Vec<string>) -> string",
            "string f(string a, List<string> b)",
        ),
        (
            "func",
            "func f(a: Int, b: String) -> String",
            "string f(number a, string b)",
        ),
        (
            "func",
            "func f(a int, b string) string",
            "string f(number a, string b)",
        ),
        ("func", "func f(a int)", "void f(number a)"),
        (
            "def",
            "def f(a: int, b: str) -> str",
            "string f(number a, string b)",
        ),
    ];
    for place in PLACES {
        for (word, header, like) in headers {
            wrong.extend(differs(
                place,
                &format!("{header} {{ g(a) }}"),
                &format!("function {like} {{ g(a) }}"),
                |start| no_such(start, word, like),
            ));
        }
    }
    assert_none(&wrong, PLACES.len() * headers.len());
}

#[test]
fn the_trees_of_functions_of_other_languages_with_parameters() {
    let input = concat!(
        "fn add(a: number, b: number) -> number { return a + b }\n",
        "def show(a, b) { g(a, b) }\n",
        "func size(a string) int { return 1 }\n",
        "function void ok(number a, number b) { }\n",
    );
    let error = |word: &str, like: &str| {
        let start = at(input, &format!("{word} "), 0).start;
        no_such(start, word, like)
    };
    assert_parse(
        "functions_of_other_languages_with_parameters",
        Entry::File,
        input,
        &[
            error("fn", "number add(number a, number b)"),
            error("def", "void show(… a, … b)"),
            error("func", "number size(string a)"),
        ],
    );
}
