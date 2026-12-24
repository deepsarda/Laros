//! "`throw e`: `return Err(e)`" (Language specification → Statements → Statements of other languages),
//! with the value as Laros writes it. A value with a mistake of its own is a `…` and "keeps its own
//! error". What another language makes to throw it, like `new Error("a")`, is a part of the one mistake,
//! since Laros throws nothing, and is a `…` too.
//!
//! The last test is the other way round: `return Err(…)`, and a function or a field of your own that's
//! called `throw`, have no error.

use laros_diagnostics::Code;

use crate::around::{around, assert_none, differs};
use crate::{Diag, Entry, check, diag};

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

/// The error at the `throw` that starts at `start`, where `value` stands in the advice.
fn no_throw(start: usize, value: &str) -> Diag {
    diag(
        Code::S159,
        start..start + "throw".len(),
        "throw",
        "Laros has no `throw`",
        &format!("Write `return Err({value})` instead."),
    )
}

/// The value as it's written, and as Laros has it.
#[test]
fn a_thrown_value_stands_in_the_advice_as_laros_writes_it() {
    let values = [
        ("e", "e"),
        ("e.message", "e.message"),
        ("f(1, b)", "f(1, b)"),
        ("f({ \"a\": 1 })", "f({ \"a\": 1 })"),
        ("Failure(\"a\")", "Failure(\"a\")"),
        ("\"no ${n}\"", "\"no ${n}\""),
        ("'no'", "\"no\""),
        ("a ?? b", "a ?? b"),
        ("a and b", "a && b"),
        ("a === b", "a == b"),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for (value, laros) in values {
            for end in ["", ";"] {
                wrong.extend(differs(
                    place,
                    &format!("throw {value}{end}"),
                    &format!("return Err({laros}){end}"),
                    |start| no_throw(start, laros),
                ));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * values.len() * 2);
}

#[test]
fn an_object_made_to_be_thrown_is_dots_in_the_advice_and_no_second_error() {
    let objects = [
        "new Error(\"a\")",
        "new Error(\"a: ${b}\", { cause: e })",
        "new HttpError(404)",
        "new a.B(1)",
        "Error(\"a\")",
        "new Error(\n    \"a\",\n  )",
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for object in objects {
            let written = format!("throw {object}");
            wrong.extend(differs(place, &written, "return Err(e)", |start| {
                no_throw(start, "…")
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * objects.len());
}

#[test]
fn a_mistake_in_a_thrown_value_is_dots_in_the_advice_and_keeps_its_own_error() {
    let mistakes = [
        (
            "a ? b : c",
            Code::S059,
            "?",
            "`c ? a : b` is JavaScript's, and Laros has no ? : operator",
            "Write if (c) a else b.",
        ),
        (
            "a & 1",
            Code::S058,
            "&",
            "`&` is JavaScript's bitwise AND operator, which Laros doesn't have",
            "Use functions in `math` for bitwise operations, or `&&` for boolean AND.",
        ),
        (
            "a = b",
            Code::S173,
            "=",
            "an assignment has no value of its own, so nothing can use it here",
            "Write a = b on a line of its own, and use `a` here.",
        ),
    ];
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for (value, code, sign, message, fix) in mistakes {
            let written = format!("throw {value}");
            let input = text.replace('§', &written);
            let start = text.find('§').expect("a place for the statement");
            let own = start + written.find(sign).expect("the mistake");
            let expected = [
                no_throw(start, "…"),
                diag(code, own..own + sign.len(), sign, message, fix),
            ];
            let checked = check(entry, &input);
            let right = "return Err(e)";
            let meant = check(entry, &text.replace('§', right));
            let same = around(&checked.root(), &(start..start + written.len()))
                == around(&meant.root(), &(start..start + right.len()));
            if checked.diags != expected || !same {
                wrong.push(format!("{input:?}, tree {same}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * mistakes.len());
}

/// "These words aren't keywords, so a function of yours may have one as its name."
#[test]
fn returned_errors_and_your_own_throw_have_no_error() {
    let statements = [
        "return Err(e)",
        "return Err(\"no ${n}\")",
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
