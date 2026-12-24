//! `s is Circle`: "on the right of `is` goes a type, or a union case written without its fields"
//! (Language specification → Expressions → is, rule 1). It binds tighter than `==`, `&&` and `||`
//! (Expressions → Precedence), so what stands behind the type goes on with the test, and is no name for
//! the value and no second type.

use super::{PLACES, assert_correct};
use crate::{Entry, assert_parse};

/// Tests with one type.
const TESTS: [&str; 16] = [
    "s is Circle",
    "s is ui.Circle",
    "s is string",
    "s is number",
    "s is boolean",
    "s is List<string>",
    "s is Map<string, List<number>>",
    "s is Paged<ui.Todo>",
    "a.b.c is Circle",
    "f(s) is Circle",
    "s[0] is Circle",
    "a + b is Circle",
    "await s is Circle",
    "(s) is Circle",
    "!(s is Circle)",
    "new is Circle",
];

#[test]
fn a_test_for_one_type_has_no_error_in_any_place_of_a_value() {
    assert_correct(&TESTS, &PLACES);
}

#[test]
fn a_test_for_one_type_has_no_error_as_a_condition() {
    let conditions = [
        (Entry::Body, "if (§) { g(s) }\ny = 1\n"),
        (Entry::Body, "if (§) { g(s) } else { h(s) }\ny = 1\n"),
        (Entry::Body, "if (a) { g() } else if (§) { h(s) }\ny = 1\n"),
        (Entry::Body, "while (§) { g(s) }\ny = 1\n"),
        (Entry::Body, "x = if (§) s.r else 0\ny = 1\n"),
        (Entry::Body, "x = l.filter((Shape s) => §)\ny = 1\n"),
        (
            Entry::Body,
            "x = match (§) {\n  true => 1\n  false => 2\n}\n",
        ),
        (Entry::Content, "<p>@if (§) { <b>c</b> }</p>\n<i>z</i>\n"),
        (Entry::Content, "<p>@if (§) { c } else { d }</p>\n"),
        (Entry::Content, "<p hidden=@{§}>c</p>\n"),
    ];
    assert_correct(&TESTS, &conditions);
}

/// Each type has its own `is`, and the others are values.
#[test]
fn a_test_beside_other_operators_has_no_error() {
    let beside = [
        "s is Circle || s is Square",
        "s is Circle || s is Square || s is Line",
        "(s is Circle || s is Square) && c",
        "s is Circle && c",
        "c && s is Circle",
        "s is Circle && s.r > 1",
        "s is Circle && s.r < c.r",
        "s is Circle || c",
        "s is Circle == c",
        "s is Circle != c",
        "s is Circle ?? c",
        "s is Circle\n  && c",
        "s is Circle &&\n  c",
        "s is Circle\n  || s is Square",
        "s is Circle ||\n  s is Square",
        "[s is Circle, c]",
        "f(s is Circle, c)",
        "f(s is Circle, c: d)",
        "{ \"a\": s is Circle, \"b\": c }",
    ];
    assert_correct(&beside, &PLACES);
}

/// "`match` unpacks": the name and the fields that can't follow an `is` stand in an arm's pattern.
#[test]
fn the_names_the_fields_and_the_alternatives_of_a_pattern_have_no_error_in_an_arm() {
    let input = concat!(
        "match (s) {\n",
        "  Circle c => c.r\n",
        "  ui.Square s => s.side\n",
        "}\n",
        "x = match (s) {\n",
        "  Circle(r) | Ring(r) => r\n",
        "  Shape.Line | Dot => 0\n",
        "  null => 1\n",
        "}\n",
        "x = match (s is Circle) {\n",
        "  true => s.r\n",
        "  false => 0\n",
        "}\n",
    );
    assert_parse("what_only_a_pattern_has", Entry::Body, input, &[]);
}

/// The next arm's pattern stands on a line of its own, and is no name or type of the test above it.
#[test]
fn a_test_as_an_arms_value_leaves_the_pattern_below_it_alone() {
    let input = concat!(
        "x = match (a) {\n",
        "  A => s is Circle\n",
        "  c => c\n",
        "}\n",
        "x = match (a) {\n",
        "  A => s is Circle\n",
        "  Square => 1\n",
        "  Todo t => s is ui.Circle\n",
        "  _ => 2\n",
        "}\n",
    );
    assert_parse("tests_above_a_pattern", Entry::Body, input, &[]);
}

/// In text they're words, and `|` is a sign like any other.
#[test]
fn a_test_with_a_name_or_two_types_has_no_error_in_text() {
    let input = concat!(
        "<p title=\"s is Circle | Square\">s is Circle c, s is Circle | Square</p>\n",
        "<p>@{\"s is Circle c\"} <!-- s is Circle c --></p>\n",
    );
    assert_parse("tests_for_a_type_in_text", Entry::Content, input, &[]);
}
