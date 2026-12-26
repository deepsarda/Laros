//! "The unit follows the number with no space: `30s`, not `30 s`" (Language specification →
//! Lexical structure → Literals). `units_apart_or_in_words` has the two in every place of a value.

use laros_diagnostics::messages::S065;

use super::units_apart_or_in_words::apart;
use crate::{Entry, assert_errors, assert_parse, at, diag};

#[test]
fn a_blank_before_a_unit_in_an_arm_is_one_error_whose_fix_joins_them() {
    let input = "match (a) {\n  1 => 5 s\n  _ => 2\n}\nz()\n";
    assert_parse(
        "a_number_apart_from_its_unit_in_an_arm",
        Entry::Body,
        input,
        &[apart(at(input, "5 s", 0).start, "5 s", "5s")],
    );
}

/// "`%` is the modulo operator, and only that" (rule 4), so it waits for a value.
#[test]
fn a_percent_sign_after_a_number_is_a_remainder_with_a_missing_value() {
    let input = "x = 50 %\nnumber y = 2\n";
    let end = at(input, "%", 0).end;
    assert_errors(
        Entry::Body,
        input,
        &[diag(S065::Percentage { digits: "50" }, end..end, "")
            .not_safe_over(at(input, "50 %", 0), "50pct")],
    );
}

/// A unit's letters are a name wherever a name can stand, and a rate's `per` is no unit.
#[test]
fn names_spelled_like_a_unit_and_a_rate_are_no_error() {
    assert_parse(
        "names_spelled_like_units",
        Entry::Body,
        concat!(
            "number s = 5\n",
            "s\n",
            "f(s, h)\n",
            "f(5 * s, 5s)\n",
            "x = [5, s]\n",
            "f(s: 5, h: 2)\n",
            "f(10 per 1m)\n",
        ),
        &[],
    );
}
