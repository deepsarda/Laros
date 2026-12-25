//! `??` mixed with `||` or `&&` without parentheses: one error, at the operator of the side
//! that isn't in parentheses, and the tree stays as parsed (Language specification → Expressions → Precedence, rule 5; Compiler → 10. The front end →
//! The parser → Its method).

use laros_diagnostics::messages::{S018, S086};

use crate::{Entry, assert_parse, at, diag};

#[test]
fn nullish_then_or_is_one_error_at_the_or() {
    let input = "a = x ?? y || z\n";
    assert_parse(
        "nullish_then_or",
        Entry::Body,
        input,
        &[diag(
            S018 {
                sign: "||",
                code: "x ?? y || z",
                left: "x ?? (y || z)",
                right: "(x ?? y) || z",
            },
            at(input, "||", 0),
            "||",
        )],
    );
}

#[test]
fn or_then_nullish_is_one_error_at_the_or() {
    let input = "b = x || y ?? z\n";
    assert_parse(
        "or_then_nullish",
        Entry::Body,
        input,
        &[diag(
            S086 {
                sign: "||",
                code: "x || y ?? z",
                left: "(x || y) ?? z",
                right: "x || (y ?? z)",
            },
            at(input, "||", 0),
            "||",
        )],
    );
}

#[test]
fn nullish_then_and_is_one_error_at_the_and() {
    let input = "c = x ?? y && z\n";
    assert_parse(
        "nullish_then_and",
        Entry::Body,
        input,
        &[diag(
            S018 {
                sign: "&&",
                code: "x ?? y && z",
                left: "x ?? (y && z)",
                right: "(x ?? y) && z",
            },
            at(input, "&&", 0),
            "&&",
        )],
    );
}

#[test]
fn and_then_nullish_is_one_error_at_the_and() {
    let input = "d = x && y ?? z\n";
    assert_parse(
        "and_then_nullish",
        Entry::Body,
        input,
        &[diag(
            S086 {
                sign: "&&",
                code: "x && y ?? z",
                left: "(x && y) ?? z",
                right: "x && (y ?? z)",
            },
            at(input, "&&", 0),
            "&&",
        )],
    );
}

#[test]
fn a_parenthesised_side_settles_the_mix() {
    let input = concat!(
        "e = (x ?? y) || z\n",
        "f = x ?? (y || z)\n",
        "g = (x && y) ?? z\n",
        "h = x ?? (y && z)\n",
    );
    assert_parse("parenthesised_nullish_mixes", Entry::Body, input, &[]);
}
