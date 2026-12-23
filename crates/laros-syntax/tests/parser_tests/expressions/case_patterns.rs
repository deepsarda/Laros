//! The patterns that name a union's case or hold a string (Language specification → Patterns →
//! Grammar: "`CasePattern = [ TypeName "." ] type_identifier [ "(" List(Pattern) ")" ]`").

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `name`, written `like` this where the union declares it.
fn not_a_case(input: &str, name: &str, nth: usize, like: &str) -> Diag {
    diag(
        Code::S142,
        at(input, name, nth),
        name,
        &format!("`{name}` isn't a case: a case's name starts with an uppercase letter"),
        &format!("Write it as its union declares it, like `{like}`."),
    )
}

/// A bare lowercase name binds the value, so only one with a union before it, or with fields
/// after it, is meant as a case.
#[test]
fn a_cases_name_in_lowercase_is_one_error_at_the_name() {
    let input = concat!(
        "number n = match (s) {\n",
        "  Shape.circle(r) => r\n",
        "  Shape.dot => 1\n",
        "  square(r) => 2\n",
        "  a.Shape.rect => 3\n",
        "  Shape._line => 4\n",
        "  Circle(inner(x)) => 5\n",
        "  other => 6\n",
        "}\n",
    );
    assert_parse(
        "cases_in_lowercase",
        Entry::Body,
        input,
        &[
            not_a_case(input, "circle", 0, "Circle"),
            not_a_case(input, "dot", 0, "Dot"),
            not_a_case(input, "square", 0, "Square"),
            not_a_case(input, "rect", 0, "Rect"),
            not_a_case(input, "_line", 0, "Line"),
            not_a_case(input, "inner", 0, "Inner"),
        ],
    );
}

#[test]
fn a_cases_name_in_uppercase_and_a_binding_are_patterns() {
    assert_parse(
        "case_patterns",
        Entry::Body,
        concat!(
            "number n = match (s) {\n",
            "  Circle(r) => r\n",
            "  Shape.Dot => 1\n",
            "  a.Shape.Rect(w, _) | a.Shape.Square(w) => 2\n",
            "  Failed(App(NotFound)) => 3\n",
            "  Shape s => 4\n",
            "  other => 5\n",
            "}\n",
        ),
        &[],
    );
}

#[test]
fn a_union_with_a_keyword_or_nothing_after_its_dot_is_one_error_and_the_arm_stays() {
    let input = concat!(
        "number n = match (s) {\n",
        "  Shape.if => 1\n",
        "  Shape. => 2\n",
        "  Shape.(r) => r\n",
        "  _ => 3\n",
        "}\n",
    );
    let no_name = |found: &str, start: usize| {
        diag(
            Code::S020,
            start..start + found.len(),
            found,
            &format!("expected a name, found `{found}`"),
            "Add a name here.",
        )
    };
    assert_parse(
        "cases_without_a_name",
        Entry::Body,
        input,
        &[
            diag(
                Code::S095,
                at(input, "if", 0),
                "if",
                "`if` is a keyword of the language, so it can't be a name",
                "Choose another name.",
            ),
            no_name("=>", at(input, "=>", 1).start),
            no_name("(", at(input, "(r)", 0).start),
        ],
    );
}

/// The error at the first `${` hole of a pattern's string.
fn works_out(input: &str, hole: &str, nth: usize) -> Diag {
    diag(
        Code::S143,
        at(input, hole, nth),
        hole,
        "a pattern's string holds no `${…}`: it's a value to compare with, not one to work out",
        "Match on a name, and compare it with the string in an `if`.",
    )
}

/// "A string here holds no `${}`: it's a value to compare with, not one to work out" (Pattern
/// forms), wherever in the pattern it stands.
#[test]
fn a_hole_in_a_patterns_string_is_one_error_at_the_first() {
    let input = concat!(
        "number n = match (s) {\n",
        "  \"a${b}c${d}\" => 1\n",
        "  \"\"\"\n",
        "  a ${e}\n",
        "  \"\"\" => 2\n",
        "  \"x\" | \"a${f}\" => 3\n",
        "  Circle(\"a${g}\") => 4\n",
        "  \"x\" => 5\n",
        "  \"\"\"\n",
        "  a\n",
        "  \"\"\" => 6\n",
        "  \"\\${b}\" => 7\n",
        "}\n",
    );
    assert_parse(
        "holes_in_patterns",
        Entry::Body,
        input,
        &[
            works_out(input, "${b}", 0),
            works_out(input, "${e}", 0),
            works_out(input, "${f}", 0),
            works_out(input, "${g}", 0),
        ],
    );
}

/// The string never closed is the one mistake. In single quotes `${` is text, and the string
/// that `laros fix` writes says so.
#[test]
fn a_broken_string_in_a_pattern_has_its_own_error_and_none_for_its_hole() {
    let input = concat!(
        "number n = match (s) {\n",
        "  \"a${b\" => 1\n",
        "  'a${b}' => 2\n",
        "  _ => 3\n",
        "}\n",
    );
    assert_parse(
        "broken_strings_in_patterns",
        Entry::Body,
        input,
        &[
            diag(
                Code::S007,
                at(input, "\"", 1),
                "\"",
                "this string isn't closed before the end of its line",
                "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
            ),
            diag(
                Code::S006,
                at(input, "'a${b}'", 0),
                "'a${b}'",
                "strings use double quotes, and 'a${b}' uses single ones",
                "Write \"a\\${b}\". laros fix writes it.",
            )
            .safe("\"a\\${b}\""),
        ],
    );
}
