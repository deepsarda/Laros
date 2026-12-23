//! A rate counts in a decimal number (Language specification → Lexical structure → Unit
//! literals: "`RateLit = decimal_lit "per" duration_lit`"). One written in hex, binary or octal
//! is one error, whose fix writes the same number in decimal.

use laros_diagnostics::Code;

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
/// literals). With no duration, `per` is a name left over: a second statement on a line of its own,
/// and in brackets a word where a comma goes.
#[test]
fn a_rate_with_no_duration_is_one_error_at_its_per() {
    for (name, input, words) in [
        ("rate_that_ends_with_its_per", "r = 10 per\ny = 2\n", "per"),
        (
            "rate_whose_duration_has_no_number",
            "r = 10 per m\ny = 2\n",
            "per m",
        ),
    ] {
        let expected = [diag(
            Code::S067,
            at(input, "per", 0),
            "per",
            &format!(
                "`{words}` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does"
            ),
            &format!("Put `{words}` on a line of its own, or write `;` before it."),
        )];
        assert_parse(name, Entry::Body, input, &expected);
    }
    let input = "f(10 per)\nf(10 per 1)\nf(10 per m)\ny = 2\n";
    let expected = [0, 1, 2].map(|nth| {
        diag(
            Code::S020,
            at(input, "per", nth),
            "per",
            "expected `,` or `)`, found `per`",
            "Add `,` or `)` here.",
        )
    });
    assert_parse(
        "rates_with_no_duration_in_a_call",
        Entry::Body,
        input,
        &expected,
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
