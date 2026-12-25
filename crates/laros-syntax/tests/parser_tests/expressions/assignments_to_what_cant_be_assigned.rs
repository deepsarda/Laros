//! Only a variable is given a value, or a field or an item of one: `Target = identifier { "."
//! identifier | "[" Expression "]" }`, and "a target can't step through a nullable, so it has no
//! `?.`" (Language specification → Statements → Assignment). After anything else, an assignment on
//! a line of its own is an error too. So in a value's place "what's written there in Laros"
//! (Expressions, rule 2) is the other thing that a `=` is written for: a comparison.

use laros_diagnostics::{NoteId, messages::S173};

use super::equals_signs_after_a_value::Meant::{Argument, Comparison, Value};
use super::equals_signs_after_a_value::{PLACES, no_assignment};
use crate::around::{assert_none, differs};
use crate::{Entry, assert_parse, at, diag};

/// Values that no assignment changes.
const NO_TARGETS: [&str; 18] = [
    "f()",
    "f(1)",
    "f().b",
    "f()[0]",
    "a.b(1)[2]",
    "a?.b",
    "a?.b.c",
    "a.b?.c",
    "a?",
    "(a)",
    "(f())",
    "self",
    "self.b",
    "1",
    "\"a\"",
    "null",
    "a is Todo",
    "Todo { c: 1 }",
];

#[test]
fn a_value_that_cant_be_assigned_is_compared_whatever_place_the_equals_sign_is_in() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (meant, entry, text) in PLACES {
        if !matches!(meant, Comparison | Argument | Value) {
            continue;
        }
        // What a `:=` gives goes on past a `&&`, and so does what it's given to.
        let is_an_operand = ["&& §", "§ &&", "|| §"]
            .iter()
            .any(|part| text.contains(part));
        for left in NO_TARGETS {
            for op in ["=", ":="] {
                if op == ":=" && meant == Comparison && is_an_operand {
                    continue;
                }
                all += 1;
                wrong.extend(differs(
                    (entry, text),
                    &format!("{left} {op} 2"),
                    &format!("{left} == 2"),
                    |start| no_assignment(Comparison, start, left, op, "2"),
                ));
            }
        }
    }
    assert_none(&wrong, all);
}

/// "`+=` and its kin" get "the value they would have worked out, `f() + 2`". `x op= v` is `x op v`
/// of all of `v`, so a sum is in parentheses after a `*`.
#[test]
fn a_value_that_cant_be_assigned_with_an_operator_is_told_the_value_to_write() {
    let (mut wrong, mut all) = (Vec::new(), 0);
    let changes = [
        ("+=", "2", "+ 2"),
        ("-=", "2", "- 2"),
        ("*=", "2", "* 2"),
        ("/=", "2", "/ 2"),
        ("%=", "2", "% 2"),
        ("+=", "g(1)", "+ g(1)"),
        ("*=", "b + 1", "* (b + 1)"),
        ("-=", "b - 1", "- (b - 1)"),
    ];
    for (meant, entry, text) in PLACES {
        let is_an_operand = ["&& §", "§ &&", "|| §"]
            .iter()
            .any(|part| text.contains(part));
        if !matches!(meant, Comparison | Argument | Value) || is_an_operand {
            continue;
        }
        // An `is` groups after the operator, so it has no value to work out.
        for left in NO_TARGETS.into_iter().filter(|left| !left.contains(" is ")) {
            for (op, right, worked_out) in changes {
                all += 1;
                let value = format!("{left} {worked_out}");
                wrong.extend(differs(
                    (entry, text),
                    &format!("{left} {op} {right}"),
                    &value,
                    |start| {
                        let at = start + left.len() + 1;
                        let fix = NoteId::WriteTheCode.with([&value]);
                        diag(S173::InsideAValue { fix }, at..at + op.len(), op)
                    },
                ));
            }
        }
    }
    assert_none(&wrong, all);
}

#[test]
fn the_trees_of_values_that_cant_be_assigned() {
    let input = concat!(
        "x = f() = 2\n",
        "x = \"a\" := 2\n",
        "return (a?.b = 2)\n",
        "g(a.b(1)[2] := 2)\n",
        "if (c && self.b := 2) { g() }\n",
        "z = 1\n",
    );
    let error = |left: &str, op: &str| {
        let start = at(input, &format!("{left} {op} 2"), 0).start;
        no_assignment(Comparison, start, left, op, "2")
    };
    assert_parse(
        "values_that_cant_be_assigned",
        Entry::Body,
        input,
        &[
            error("f()", "="),
            error("\"a\"", ":="),
            error("a?.b", "="),
            error("a.b(1)[2]", ":="),
            error("self.b", ":="),
        ],
    );
}
