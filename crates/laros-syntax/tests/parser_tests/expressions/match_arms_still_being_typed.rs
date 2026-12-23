//! A `match`'s arm that isn't whole yet, or that has a bracket, a quote or an arrow too many or too
//! few. Its error is its own, and the arms around it stay: the parser stops at the `}` and at the
//! `=>` that ends the next arm's pattern (Compiler → 10. The front end → The parser → Recovery,
//! rule 1).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error right after the first `=>` of `input`, with no value on its line.
fn no_value_after_the_arrow(input: &str) -> Diag {
    let end = at(input, "=>", 0).end;
    diag(
        Code::S065,
        end..end,
        "",
        "a value is missing after `=>`",
        "Write the value, or remove the `=>`.",
    )
}

fn never_closed(input: &str, opener: &str, nth: usize, fix: &str) -> Diag {
    diag(
        Code::S021,
        at(input, opener, nth),
        opener,
        &format!("this `{opener}` is never closed"),
        fix,
    )
}

/// Asserts that `input` has the errors `expected`, and `arms` arms in one `match`.
fn assert_arms(name: &str, entry: Entry, input: &str, arms: usize, expected: &[Diag]) {
    let checked = assert_parse(name, entry, input, expected);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), arms, "{input:?}");
}

/// "A value missing at a line's end is one error there" (Recovery, rule 3), and the pattern of the
/// next arm is no value of this one.
#[test]
fn an_arm_with_no_value_above_another_arm_is_one_error_at_its_arrow() {
    let input = "x = match (s) {\n  1 =>\n  _ => 2\n}\ny = 2\n";
    let expected = [no_value_after_the_arrow(input)];
    assert_arms("arm_with_no_value", Entry::Body, input, 2, &expected);
    let input = "<p>@match (s) {\n  1 =>\n  _ => \"b\"\n}</p>\n";
    let expected = [no_value_after_the_arrow(input)];
    let name = "arm_with_no_value_in_markup";
    assert_arms(name, Entry::Content, input, 2, &expected);
}

#[test]
fn an_arms_if_with_no_value_above_another_arm_is_one_error_and_the_next_arm_stays() {
    let input = "x = match (s) {\n  1 => if (a)\n  _ => 2\n}\ny = 2\n";
    let expected = [diag(
        Code::S088,
        at(input, "_", 0),
        "_",
        "a value is missing: an `if` gives a value, and there's none after its condition",
        "Write the value, like `if (ok) 1 else 0`.",
    )];
    assert_arms("arms_if_with_no_value", Entry::Body, input, 2, &expected);
}

#[test]
fn a_map_still_open_in_an_arms_if_is_an_error_at_it_and_at_the_match() {
    let input = "x = match (s) {\n  1 => if (b) { \"a\": 1\n";
    let expected = [
        never_closed(input, "{", 0, "Close it with `}`."),
        never_closed(input, "{", 1, "Close it with `}`."),
    ];
    assert_arms("arms_if_with_an_open_map", Entry::Body, input, 1, &expected);
}

/// The comma isn't an error of its own: with no `=>` after it, what follows is no arm.
#[test]
fn a_comma_and_an_arm_with_no_arrow_are_one_error_over_what_is_left() {
    let input = "x = match (s) {\n  1 => \"a\", 2 \"b\"\n}\ny = 2\n";
    let expected = [diag(
        Code::S147,
        at(input, ", 2 \"b\"", 0),
        ", 2 \"b\"",
        "an arm without braces holds one thing, and `, 2 \"b\"` is left over",
        "Remove it, or put all the arm holds in braces, each statement on a line of its own.",
    )];
    let name = "comma_and_an_arm_with_no_arrow";
    assert_arms(name, Entry::Body, input, 1, &expected);
}

/// "An extra one is skipped, and the text after it is read as if it weren't there" (Recovery, rule
/// 2), so the arms below it are the `match`'s.
#[test]
fn a_brace_too_many_after_an_arm_is_one_error_and_the_next_arm_stays() {
    let input = "match (s) {\n  A => a() }\n  _ => { b() }\n}\ny = 2\n";
    let expected = [diag(
        Code::S148,
        at(input, "}", 0),
        "}",
        "this `}` is one too many",
        "Remove it.",
    )];
    assert_arms(
        "brace_too_many_after_an_arm",
        Entry::Body,
        input,
        2,
        &expected,
    );

    // The `{` it was meant to close is what's missing, after the `=>`.
    let input = "x = match (s) {\n  \"a\" =>\n    c()\n  }\n  \"d\" => 2\n}\ny = 2\n";
    let expected = [diag(
        Code::S148,
        at(input, "}", 0),
        "}",
        "this `}` is one too many",
        "Remove it.",
    )];
    assert_arms("arm_without_its_brace", Entry::Body, input, 2, &expected);
}

/// An arm holds one value, markup or a block, so a statement goes in braces.
#[test]
fn a_statement_as_an_arms_value_in_markup_is_one_error_over_it() {
    let input = concat!(
        "component C(Status s) {\n",
        "  <div>@match (s) { A => while (a) { b() }; _ => <p>a</p> }</div>\n",
        "}\n",
    );
    let expected = [diag(
        Code::S146,
        at(input, "while (a) { b() }", 0),
        "while (a) { b() }",
        "`while (a) { b() }` is a statement, which an arm holds only in braces",
        "Put it in braces, like: => { while (a) { b() } }",
    )];
    let name = "statement_as_an_arms_value_in_markup";
    assert_arms(name, Entry::File, input, 2, &expected);
}

/// "A body has no `return`", in "a `match` arm there" too, so braces around it wouldn't help.
#[test]
fn a_return_as_an_arms_value_in_markup_is_the_error_of_one_in_a_body() {
    let input = concat!(
        "component C(Status s) {\n",
        "  <div>@match (s) { A => return 1; _ => <p>a</p> }</div>\n",
        "}\n",
    );
    let expected = [diag(
        Code::S180,
        at(input, "return", 0),
        "return",
        "a component's body has no `return`: its markup stands in it",
        "Remove `return`.",
    )];
    let name = "return_as_an_arms_value_in_markup";
    assert_arms(name, Entry::File, input, 2, &expected);
}

/// The two mistakes are each one error: `;` or a line break separates arms.
#[test]
fn a_paren_too_many_before_a_comma_between_arms_is_an_error_at_each() {
    let input = "x = match (s) { A => f(1)), _ => g() }\ny = 2\n";
    let paren = at(input, "))", 0).start + 1;
    let expected = [
        diag(
            Code::S022,
            paren..paren + 1,
            ")",
            "this `)` closes nothing: no `(` is open here",
            "Remove it, or add the `(` it was meant to close.",
        ),
        diag(
            Code::S071,
            paren + 1..paren + 2,
            ",",
            "a comma can't stand between `match` arms: arms are items on lines",
            "Remove the `,` and put the next arm on a line of its own, or write `;` in its place.",
        ),
    ];
    let name = "paren_too_many_before_a_comma_between_arms";
    assert_arms(name, Entry::Body, input, 2, &expected);
}

#[test]
fn a_tag_that_lost_its_opening_bracket_in_an_arm_is_one_error() {
    let input = "x = match (s) {\n  1 => p>a</p>\n  _ => 1\n}\ny = 2\n";
    let expected = [diag(
        Code::S061,
        at(input, "</p>", 0),
        "</p>",
        "</p> closes nothing: no <p> is open here",
        "Remove it, or add the <p> it was meant to close.",
    )];
    let name = "arms_tag_without_its_opening_bracket";
    assert_arms(name, Entry::Body, input, 2, &expected);

    // An arm's `if` with no `else` is a statement, whose block is what's missing.
    let input = "x = match (s) {\n  1 => if (b) p>a</p>\n  _ => 1\n}\ny = 2\n";
    let expected = [diag(
        Code::S020,
        at(input, "p>", 0).start..at(input, "p>", 0).start + 1,
        "p",
        "expected `{`, found `p`",
        "Add `{` here.",
    )];
    let name = "arms_ifs_tag_without_its_opening_bracket";
    assert_arms(name, Entry::Body, input, 2, &expected);
}

/// The fields end at the `=>`, or at their line where there's none.
#[test]
fn a_cases_fields_left_open_end_with_their_pattern_and_the_next_arm_stays() {
    let fix = "Close it with `)` after the case's fields.";
    for (name, input) in [
        (
            "cases_fields_open_before_the_arrow",
            "x = match (s) {\n  Circle(r => r\n  _ => 2\n}\ny = 2\n",
        ),
        (
            "case_with_no_field_open_before_the_arrow",
            "x = match (s) {\n  Circle( => 1\n  _ => 2\n}\ny = 2\n",
        ),
    ] {
        let expected = [diag(
            Code::S081,
            at(input, "(", 1),
            "(",
            "this `(` is never closed, so the case's fields end at the `=>`",
            fix,
        )];
        assert_arms(name, Entry::Body, input, 2, &expected);
    }
    for (name, input) in [
        (
            "case_that_ends_with_its_opening_paren",
            "x = match (s) {\n  Circle(\n  _ => 2\n}\ny = 2\n",
        ),
        (
            "case_that_ends_after_its_first_field",
            "x = match (s) {\n  Circle(r\n  _ => 2\n}\ny = 2\n",
        ),
    ] {
        let expected = [never_closed(input, "(", 1, fix)];
        assert_arms(name, Entry::Body, input, 2, &expected);
    }
}

/// The quote that's left opens a string to the end of the line, all part of the one mistake.
#[test]
fn a_string_pattern_that_lost_its_opening_quote_is_one_error_and_the_next_arm_stays() {
    let input = "x = match (s) {\n  a\" => 1\n  _ => 2\n}\ny = 2\n";
    let expected = [diag(
        Code::S020,
        at(input, "a\"", 0).start..at(input, "a\"", 0).start + 1,
        "a",
        "expected a pattern, found `a`",
        "Add a pattern here.",
    )];
    let name = "string_pattern_without_its_opening_quote";
    assert_arms(name, Entry::Body, input, 1, &expected);
}

/// A word that starts a statement and nothing else is the arm's on the line below its `=>` too.
#[test]
fn a_statement_on_the_line_below_an_arms_arrow_is_one_error_over_it() {
    for (name, statement) in [
        ("return_below_an_arms_arrow", "return 1"),
        ("while_below_an_arms_arrow", "while (a) { b() }"),
        ("mut_below_an_arms_arrow", "mut number x = 1"),
    ] {
        let input = format!("match (s) {{\n  A =>\n    {statement}\n  _ => c()\n}}\ny = 2\n");
        let expected = [diag(
            Code::S146,
            at(&input, statement, 0),
            statement,
            &format!("`{statement}` is a statement, which an arm holds only in braces"),
            &format!("Put it in braces, like: => {{ {statement} }}"),
        )];
        assert_arms(name, Entry::Body, &input, 2, &expected);
    }
}
