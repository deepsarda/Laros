//! "`throw e`: `return Err(e)`" (Language specification → Statements → Statements of other languages), with
//! the one error at the word whatever is thrown.
//!
//! The last test is the other way round: `return Err(…)`, and a function or a field of your own that's
//! called `throw`, have no error.

use laros_diagnostics::words::Place::{self, Between};

use crate::around::{around, assert_none, differs};
use crate::{Diag, Entry, check, of_word};

/// Texts with `§` for the statement.
const PLACES: [(Entry, &str); 5] = [
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "if (a) { § } else { g() }\ny = 2\n"),
    (Entry::Body, "f((number n) => {\n  g(n)\n  §\n})\ny = 2\n"),
    (Entry::Body, "match (n) { 1 => { § }; _ => g() }\ny = 2\n"),
    (
        Entry::File,
        "function void f() {\n  g(1)\n  §\n}\nrecord R { string s }\n",
    ),
];

/// The error at the `throw` that starts at `start`.
fn no_throw(start: usize) -> Diag {
    of_word("throw", Place::Statement, start..start + "throw".len())
}

/// A value that Laros could return as it is, with what Laros writes for it, and with a mistake of its own:
/// the `throw` comes first on the line, so its error is the one that's shown.
#[test]
fn a_throw_with_any_value_is_one_error_at_its_word() {
    let values = [
        "e",
        "e.message",
        "f(1, b)",
        "f({ \"a\": 1 })",
        "Failure(\"a\")",
        "\"no @{n}\"",
        "'no'",
        "a ?? b",
        "a and b",
        "a === b",
        "a ? b : c",
        "a & 1",
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for value in values {
            for end in ["", ";"] {
                let written = format!("throw {value}{end}");
                let right = format!("return Err(e){end}");
                wrong.extend(differs(place, &written, &right, no_throw));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * values.len() * 2);
}

/// What another language makes to throw it may be a mistake of its own, like `new`. Laros throws nothing
/// anyway, so the word before it is the one that's shown.
#[test]
fn an_object_made_to_be_thrown_is_no_second_error() {
    let objects = [
        "new Error(\"a\")",
        "new Error(\"a: @{b}\", { cause: e })",
        "new HttpError(404)",
        "new a.B(1)",
        "Error(\"a\")",
        "new Error(\n    \"a\",\n  )",
    ];
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for object in objects {
            let written = format!("throw {object}");
            wrong.extend(differs((entry, text), &written, "return Err(e)", no_throw));
        }
    }
    assert_none(&wrong, PLACES.len() * objects.len());
}

/// The `throw` comes first on the line, so its error is the one that's shown.
#[test]
fn a_mistake_in_a_thrown_value_is_found_beside_it() {
    let written = "throw a & 1";
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        let input = text.replace('§', written);
        let start = text.find('§').expect("a place for the statement");
        let sign = start + "throw a ".len();
        let found = [no_throw(start), of_word("&", Between, sign..sign + 1)];
        let checked = check(entry, &input);
        let right = "return Err(e)";
        let meant = check(entry, &text.replace('§', right));
        let same = around(&checked.root(), &(start..start + written.len()))
            == around(&meant.root(), &(start..start + right.len()));
        if checked.found != found || checked.diags != found[..1] || !same {
            wrong.push(format!("{input:?}, tree {same}\n  {:?}", checked.found));
        }
    }
    assert_none(&wrong, PLACES.len());
}

/// "These words aren't keywords, so a function of yours may have one as its name."
#[test]
fn returned_errors_and_your_own_throw_have_no_error() {
    let statements = [
        "return Err(e)",
        "return Err(\"no @{n}\")",
        "return Err(Failure(\"a\"))",
        "return Err(if (a) b else c)",
        "throw()",
        "throw(e)",
        "throw(e, () => { g() })",
        "throw.a = 1",
        "x = throw",
        "x = throw(e) ?? b",
        "g(throw)",
        "g({ throw: 1 })",
        "ball.throw(1)",
        "number throw = 1",
        "g(throw: e)",
    ];
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for statement in statements {
            let input = text.replace('§', statement);
            let diags = check(entry, &input).diags;
            if !diags.is_empty() {
                wrong.push(format!("{input:?}\n  {diags:?}"));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * statements.len());
}
