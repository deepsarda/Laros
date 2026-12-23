//! `??` mixed with `||` or `&&` without parentheses: one error, at the operator of the side
//! that isn't in parentheses, and the tree stays as parsed (Language specification → Expressions → Precedence, rule 5; Compiler → 10. The front end →
//! The parser → Its method).

use laros_diagnostics::Code;

use crate::{Entry, assert_parse, at, diag};

#[test]
fn nullish_then_or_is_one_error_at_the_or() {
    let input = "a = x ?? y || z\n";
    assert_parse(
        "nullish_then_or",
        Entry::Body,
        input,
        &[diag(
            Code::S018,
            at(input, "||", 0),
            "||",
            "`??` and `||` can't be mixed without parentheses: a ?? b || c could mean two things",
            "Write a ?? (b || c), or (a ?? b) || c.",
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
            Code::S086,
            at(input, "||", 0),
            "||",
            "`??` and `||` can't be mixed without parentheses: a || b ?? c could mean two things",
            "Write (a || b) ?? c, or a || (b ?? c).",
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
            Code::S018,
            at(input, "&&", 0),
            "&&",
            "`??` and `&&` can't be mixed without parentheses: a ?? b && c could mean two things",
            "Write a ?? (b && c), or (a ?? b) && c.",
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
            Code::S086,
            at(input, "&&", 0),
            "&&",
            "`??` and `&&` can't be mixed without parentheses: a && b ?? c could mean two things",
            "Write (a && b) ?? c, or a && (b ?? c).",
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
