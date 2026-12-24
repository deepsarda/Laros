//! A rate counts in a decimal number (Language specification → Lexical structure → Unit
//! literals: "`RateLit = decimal_lit "per" duration_lit`"). One written in hex, binary or octal
//! is one error, whose fix writes the same number in decimal.

use laros_diagnostics::Code;

use super::rates_in_words::no_rate;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `number`, which is `decimal` in decimal.
fn not_decimal(input: &str, number: &str, decimal: &str) -> Diag {
    diag(
        Code::S141,
        at(input, number, 0),
        number,
        &format!("`{number}` isn't a decimal number, and a rate counts in one"),
        &format!("Write the rate as `{decimal} per 1m`."),
    )
}

#[test]
fn a_rate_in_another_base_is_one_error_that_writes_it_in_decimal() {
    let input = concat!(
        "Rate r = 0xFF per 1m\n",
        "Rate r = 0b1_01 per 1m\n",
        "Rate r = 0o17 per 1m\n",
        "f(limit: 0xff_ff per 1m, 2)\n",
        "g()\n",
    );
    assert_parse(
        "rates_in_another_base",
        Entry::Body,
        input,
        &[
            not_decimal(input, "0xFF", "255"),
            not_decimal(input, "0b1_01", "5"),
            not_decimal(input, "0o17", "15"),
            not_decimal(input, "0xff_ff", "65535"),
        ],
    );
}

/// The fix writes no number it can't write exactly.
#[test]
fn a_rate_too_large_to_write_out_has_a_fix_that_leaves_the_number_out() {
    let input = "Rate r = 0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF per 1m\n";
    assert_parse(
        "rate_too_large_to_write_out",
        Entry::Body,
        input,
        &[not_decimal(
            input,
            "0xFFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF_FFFF",
            "…",
        )],
    );
}

/// A number that isn't one has its own error, and no second one for its base.
#[test]
fn a_rate_whose_number_is_broken_has_the_numbers_error_alone() {
    let input = "Rate r = 0x per 1m\nRate r = 0b12 per 1m\n";
    assert_parse(
        "rates_whose_number_is_broken",
        Entry::Body,
        input,
        &[
            diag(
                Code::S052,
                at(input, "0x", 0),
                "0x",
                "`0x` isn't a number: no digit follows its prefix",
                "Write the digits after it, like `0xFF`.",
            ),
            diag(
                Code::S053,
                at(input, "0b12", 0),
                "0b12",
                "`0b12` isn't a number: `2` isn't a binary digit",
                "A binary number uses only 0 and 1, and takes no unit.",
            ),
        ],
    );
}

/// `RateLit` is a number with no unit, `per` and a duration (Lexical structure → Literals → Unit
/// literals). So what's missing behind a `per` is a duration, and "a value or a type that a line's end
/// lacks is missing there" (Compiler → 10. The front end → The parser → Recovery, rule 3).
#[test]
fn a_rate_that_ends_with_its_per_is_one_error_for_its_duration() {
    let no_duration = |place: std::ops::Range<usize>, found: &str| {
        diag(
            Code::S065,
            place,
            found,
            "a duration is missing after `per`",
            "Write the duration, or remove the `per`.",
        )
    };
    let input = "r = 10 per\ny = 2\n";
    let end = at(input, "per", 0).end;
    assert_parse(
        "rate_that_ends_with_its_per",
        Entry::Body,
        input,
        &[no_duration(end..end, "")],
    );
    let input = "f(10 per)\ny = 2\n";
    let expected = [no_duration(at(input, ")", 0), ")")];
    assert_parse(
        "rate_with_no_duration_in_a_call",
        Entry::Body,
        input,
        &expected,
    );
}

/// The unit alone is a duration of one, and a number alone has no unit, which could be any.
#[test]
fn a_rate_whose_duration_lacks_its_number_or_its_unit_is_one_error() {
    let input = "r = 10 per m\ny = 2\n";
    assert_parse(
        "rate_whose_duration_has_no_number",
        Entry::Body,
        input,
        &[no_rate(4, "10 per m", "10 per 1m")],
    );
    let input = "f(10 per 1)\nf(10 per m)\ny = 2\n";
    assert_parse(
        "rates_with_no_duration_in_a_call",
        Entry::Body,
        input,
        &[
            diag(
                Code::S141,
                at(input, "10 per 1", 0),
                "10 per 1",
                "`10 per 1` isn't a rate: a duration follows its `per`",
                "Write the duration with its unit, like `10 per 1m`.",
            ),
            no_rate(at(input, "10 per m", 0).start, "10 per m", "10 per 1m"),
        ],
    );
}

#[test]
fn a_decimal_rate_is_one_literal_and_per_is_a_name_elsewhere() {
    assert_parse(
        "decimal_rates",
        Entry::Body,
        concat!(
            "Rate r = 10 per 1m\n",
            "Rate r = 1_000 per 24h\n",
            "Rate r = 1.5 per 1m\n",
            "number per = 0xFF + per\n",
        ),
        &[],
    );
}
