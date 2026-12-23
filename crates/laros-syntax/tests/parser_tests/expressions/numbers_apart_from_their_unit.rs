//! "The unit follows the number with no space: `30s`, not `30 s`" (Language specification →
//! Lexical structure → Literals). Inside brackets nothing else can be meant by the two words, so
//! they're one error whose fix joins them. On a statement's own line the unit's letters are a name,
//! and a second statement there has an error of its own.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What `apart`, a number and its unit in `input`, is reported as.
fn apart_from_its_unit(input: &str, apart: &str) -> Diag {
    let joined: String = apart.split_whitespace().collect();
    // A message quotes a run of blanks as one space.
    let quoted = apart.split_whitespace().collect::<Vec<_>>().join(" ");
    diag(
        Code::S171,
        at(input, apart, 0),
        apart,
        &format!("a unit touches its number, and `{quoted}` has a blank between them"),
        &format!("Write `{joined}`."),
    )
    .safe(&joined)
}

#[test]
fn a_blank_before_a_unit_in_brackets_is_one_error_whose_fix_joins_them() {
    for (line, apart) in [
        ("after(5 s) { b() }", "5 s"),
        ("every(10 m) { b() }", "10 m"),
        ("f(300 ms)", "300 ms"),
        ("f(300  ms)", "300  ms"),
        ("f(1.5\th)", "1.5\th"),
        ("f(1, 2 kB, 3)", "2 kB"),
        ("f(timeout: 5 s)", "5 s"),
        ("f(5 s + 1m)", "5 s"),
        ("x = (5 s)", "5 s"),
        ("x = [1s, 50 pct]", "50 pct"),
        ("x = { \"a\": 5 s }", "5 s"),
        ("x = Retry { delay: 5 s, times: 3 }", "5 s"),
    ] {
        let input = format!("a()\n{line}\nz()\n");
        assert_eq!(
            check(Entry::Body, &input).diags,
            [apart_from_its_unit(&input, apart)],
            "{input:?}"
        );
    }
}

#[test]
fn a_number_and_the_unit_after_a_blank_are_one_error_node() {
    let input = "after(5 s) { b() }\nx = [50 pct, 2]\n";
    assert_parse(
        "numbers_apart_from_their_unit",
        Entry::Body,
        input,
        &[
            apart_from_its_unit(input, "5 s"),
            apart_from_its_unit(input, "50 pct"),
        ],
    );
}

/// `s` alone could be a statement, and nothing ends the one before it.
#[test]
fn a_blank_before_a_unit_on_a_statements_line_is_a_second_statement() {
    for (line, number) in [
        ("number x = 30 s", "30"),
        ("x = 30 s", "30"),
        ("x = 0x5 s", "0x5"),
        ("f(() => { x = 30 s })", "30"),
    ] {
        let input = format!("a()\n{line}\nz()\n");
        let unit = at(&input, number, 0).end + 1;
        assert_eq!(
            check(Entry::Body, &input).diags,
            [diag(
                Code::S067,
                unit..unit + 1,
                "s",
                "`s` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does",
                "Put `s` on a line of its own, or write `;` before it.",
            )],
            "{input:?}"
        );
    }
}

/// An arm holds one thing, so there the letters are left over.
#[test]
fn a_blank_before_a_unit_in_an_arm_leaves_the_unit_over() {
    let input = "match (a) {\n  1 => 5 s\n  _ => 2\n}\nz()\n";
    assert_parse(
        "a_number_apart_from_its_unit_in_an_arm",
        Entry::Body,
        input,
        &[diag(
            Code::S147,
            at(input, "s", 0),
            "s",
            "an arm without braces holds one thing, and `s` is left over",
            "Remove it, or put all the arm holds in braces, each statement on a line of its own.",
        )],
    );
}

/// `px` and `rem` are units in styles alone, so in code each is a second item with no comma before
/// it, and nothing joins them.
#[test]
fn a_word_that_is_no_unit_after_a_number_in_a_list_is_one_error_at_it() {
    let input = "x = [5 px, 2 rem]\nz()\n";
    let no_comma = |unit: &str| {
        diag(
            Code::S020,
            at(input, unit, 0),
            unit,
            &format!("expected `,` or `]`, found `{unit}`"),
            "Add `,` or `]` here.",
        )
    };
    assert_parse(
        "units_of_styles_after_a_number",
        Entry::Body,
        input,
        &[no_comma("px"), no_comma("rem")],
    );
}

/// "`%` is the modulo operator, and only that" (rule 4), so it waits for a value.
#[test]
fn a_percent_sign_after_a_number_is_a_remainder_with_a_missing_value() {
    let input = "x = 50 %\nnumber y = 2\n";
    let end = at(input, "%", 0).end;
    assert_parse(
        "a_percent_sign_after_a_number",
        Entry::Body,
        input,
        &[diag(
            Code::S065,
            end..end,
            "",
            "a value is missing after `%`",
            "Write the value, or remove the `%`.",
        )],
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
