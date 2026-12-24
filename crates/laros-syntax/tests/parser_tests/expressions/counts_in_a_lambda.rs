//! "**In a lambda whose body is one value, the line goes into the lambda**: for
//! `f((number n) => sizes[n++])` it's "Give the lambda a body in braces, and write n += 1 on a line of its
//! own in it." For `() => open && count++` the body is `{ if (open) { count += 1 } }`" (Language
//! specification → Lexical structure → Operators and punctuation). A line outside of it would count once,
//! or have no such variable.

use super::counts_whose_value_is_used::{assignment, count_error, own_line};
use crate::around::{assert_none, differs};
use crate::{Entry, check};

/// Texts with `§` where a lambda's body stands.
const LAMBDAS: [(Entry, &str); 7] = [
    (Entry::Body, "g(() => §)\nclose()\n"),
    (Entry::Body, "g(open, (number n) => §)\nclose()\n"),
    (Entry::Body, "first = sizes.map((number n) => §)\nclose()\n"),
    (Entry::Body, "return sizes.map((number n) => §)\n"),
    (Entry::Body, "g(() => h((number n) => §))\nclose()\n"),
    (Entry::Body, "g((number n) => §).close()\n"),
    (
        Entry::Content,
        "<button on:click=@{() => §}>text</button>\n<i>below</i>\n",
    ),
];

/// Asserts the one error of each count written as the `§` of `value`, a lambda's body, where the right
/// code is `right`. `told` is the advice for a sign and whether it stands before the variable.
#[track_caller]
fn assert_in_lambdas(
    values: &[&str],
    right: impl Fn(&str, &str) -> String,
    told: impl Fn(&str, &str, bool) -> String,
) {
    let mut wrong = Vec::new();
    for place in LAMBDAS {
        for value in values {
            for op in ["++", "--"] {
                for (count, is_before) in [(format!("n{op}"), false), (format!("{op}n"), true)] {
                    let written = value.replace('§', &count);
                    let sign = value.find('§').expect("a count") + usize::from(!is_before);
                    wrong.extend(differs(place, &written, &right(value, op), |start| {
                        count_error(start + sign, op, &told(value, op, is_before))
                    }));
                }
            }
        }
    }
    assert_none(&wrong, LAMBDAS.len() * values.len() * 4);
}

#[test]
fn a_used_count_in_a_lambda_with_one_value_goes_into_the_lambda() {
    assert_in_lambdas(
        &["sizes[§]", "g(§)", "§ + 1", "[§, 2]", "Todo { at: § }"],
        |value, _| value.replace('§', "n"),
        |_, op, _| {
            format!(
                "Give the lambda a body in braces, and write {} on a line of its own in it.",
                assignment(op, "n")
            )
        },
    );
}

/// The body may be the assignment itself.
#[test]
fn a_count_as_a_lambdas_body_is_told_the_assignment_alone() {
    assert_in_lambdas(
        &["§"],
        |_, op| assignment(op, "n"),
        |_, op, _| format!("Write {}.", assignment(op, "n")),
    );
}

/// An `if` with no `else` is no value, so as a lambda's body it stands in braces.
#[test]
fn a_count_behind_a_condition_as_a_lambdas_body_is_told_the_if_in_braces() {
    for (value, test) in [("open && §", "open"), ("open || §", "!open")] {
        let body = |op: &str| format!("{{ if ({test}) {{ {} }} }}", assignment(op, "n"));
        assert_in_lambdas(
            &[value],
            |_, op| body(op),
            |_, op, _| format!("Write {}.", body(op)),
        );
    }
}

/// "Where … a condition decides", or the variable stands there once more, a line in the lambda would
/// change the meaning as well.
#[test]
fn a_used_count_in_a_lambda_that_cant_be_moved_is_told_no_place() {
    assert_in_lambdas(
        &["if (open) § else 0", "open && § > 0", "g(§, n)"],
        |value, _| value.replace('§', "n"),
        |_, op, _| {
            format!(
                "Write {} as a statement of its own: an assignment has no value.",
                assignment(op, "n")
            )
        },
    );
}

/// In braces there is a line below already.
#[test]
fn a_used_count_in_a_lambdas_braces_is_told_the_line_beside_its_statement() {
    let texts = [
        "g((number n) => { h(§) })\nclose()\n",
        "g((number n) => {\n  h(§)\n  close()\n})\nclose()\n",
    ];
    let mut wrong = Vec::new();
    for text in texts {
        for op in ["++", "--"] {
            for (written, before, side) in [
                (format!("n{op}"), 1, "below"),
                (format!("{op}n"), 0, "above"),
            ] {
                wrong.extend(differs((Entry::Body, text), &written, "n", |start| {
                    count_error(start + before, op, &own_line(op, "n", side, "n"))
                }));
            }
        }
    }
    assert_none(&wrong, texts.len() * 4);
}

/// Each advice, followed.
#[test]
fn the_bodies_that_a_count_in_a_lambda_is_told_are_correct_code() {
    for input in [
        "g((number n) => { h(sizes[n]); n += 1 })\n",
        "g(() => {\n  number at = sizes[n]\n  n += 1\n  return at\n})\n",
        "g(() => { if (open) { count += 1 } })\n",
        "g(() => count += 1)\n",
    ] {
        assert_eq!(check(Entry::Body, input).diags, [], "{input:?}");
    }
}
