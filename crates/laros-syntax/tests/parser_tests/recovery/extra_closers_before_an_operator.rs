//! A closing bracket too many inside a value: `x = a) && b`. "An extra one is skipped, and the text
//! after it is read as if it weren't there" (Compiler → 10. The front end → The parser → Recovery,
//! rule 2), so whatever goes on with a value goes on with it after the bracket too, and the bracket
//! is the one error.

use laros_diagnostics::Code;

use crate::reads_as::assert_reads_as;
use crate::{Entry, assert_parse, at, diag};

/// Every way a value goes on: each binary operator (Language specification → Expressions →
/// Precedence, levels 3 to 9), then a member, an index and a call (level 1).
const GOES_ON: [&str; 21] = [
    "* b", "/ b", "% b", "+ b", "- b", "< b", "<= b", "> b", ">= b", "is B", "== b", "!= b",
    "&& b", "|| b", "?? b", ".b", "?.b", ".b()", "[b]", "(b)", "()",
];

/// Every assignment (Language specification → Statements → Grammar, `Assignment`).
const ASSIGNS: [&str; 6] = ["= b", "+= b", "-= b", "*= b", "/= b", "%= b"];

fn closes_nothing(input: &str, closer: &str, opener: &str) -> crate::Diag {
    diag(
        Code::S022,
        at(input, closer, 0),
        closer,
        &format!("this `{closer}` closes nothing: no `{opener}` is open here"),
        &format!("Remove it, or add the `{opener}` it was meant to close."),
    )
}

/// Asserts that `value` goes on with `rest` after an extra closer of either kind, as without it.
fn assert_goes_on_after_a_closer(value: &str, rest: &str) {
    for (closer, opener) in [(")", "("), ("]", "[")] {
        let input = format!("{value}{closer} {rest}\nc()\n");
        assert_reads_as(
            Entry::Body,
            &input,
            &format!("{value} {rest}\nc()\n"),
            &[closer],
            &[closes_nothing(&input, closer, opener)],
        );
    }
}

#[test]
fn a_value_goes_on_with_every_operator_and_the_bracket_is_the_one_error() {
    for rest in GOES_ON {
        assert_goes_on_after_a_closer("x = a", rest);
    }
}

#[test]
fn an_assignment_goes_on_with_every_equals_sign_and_the_bracket_is_the_one_error() {
    for rest in ASSIGNS {
        assert_goes_on_after_a_closer("a", rest);
    }
}

#[test]
fn the_tree_of_a_parenthesis_too_many_before_and_and_or() {
    let input = "x = a) && b\ny = a) || b\nc()\n";
    let expected = [0, 1].map(|nth| crate::Diag {
        at: at(input, ")", nth),
        ..closes_nothing(input, ")", "(")
    });
    assert_parse(
        "parentheses_too_many_before_and_and_or",
        Entry::Body,
        input,
        &expected,
    );
}
