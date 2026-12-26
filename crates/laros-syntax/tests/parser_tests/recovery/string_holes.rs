//! A string's `@{` hole ends at its own `}` (Compiler → 10. The front end → The
//! parser → Recovery, rule 2): what
//! breaks inside it is one error there, and the string around it still closes.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S022, S065},
};

use super::behind_the_token_before;
use crate::{Entry, assert_errors, assert_parse, at, behind, diag};

#[test]
fn a_stray_paren_in_a_hole_closes_nothing() {
    let input = "x = \"@{)}\"\n";
    assert_parse(
        "hole_with_stray_paren",
        Entry::Body,
        input,
        &[diag(
            S022 {
                close: ")",
                open: "(",
            },
            at(input, ")", 0),
            ")",
        )
        .not_safe("")],
    );
}

#[test]
fn a_stray_paren_after_a_holes_value_closes_nothing() {
    let input = "x = \"@{a )}\"\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S022 {
                close: ")",
                open: "(",
            },
            at(input, ")", 0),
            ")",
        )
        .not_safe_over(at(input, " )", 0), "")],
    );
}

#[test]
fn a_second_value_in_a_hole_is_one_error_before_it() {
    let input = "x = \"@{a b}\"\n";
    assert_parse(
        "hole_two_values",
        Entry::Body,
        input,
        &[diag(
            S020::Leftover {
                found: NoteId::Quoted.with(["b"]),
            },
            at(input, "b", 0),
            "b",
        )],
    );
}

#[test]
fn a_brace_after_a_holes_value_is_one_error_and_the_hole_ends_at_its_own_brace() {
    let input = "x = \"@{a {b} c}\"\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S020::Leftover {
                found: NoteId::Quoted.with(["{"]),
            },
            at(input, "{", 1),
            "{",
        )],
    );
}

#[test]
fn a_string_after_a_holes_value_is_one_error() {
    let input = "x = \"@{a \"q\" }\"\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S020::Leftover {
                found: NoteId::ThisText,
            },
            at(input, "\"q\"", 0),
            "\"q\"",
        )],
    );
}

#[test]
fn a_second_value_in_a_multi_line_strings_hole_is_one_error() {
    let input = "x = \"\"\"\n  a @{b c}\n  \"\"\"\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S020::Leftover {
                found: NoteId::Quoted.with(["c"]),
            },
            at(input, "c", 0),
            "c",
        )],
    );
}

/// "A hole left open ends before the quote of the text around it" (Language specification → Lexical
/// structure → Literals → Strings, rule 5), so the string closes.
#[test]
fn a_hole_left_open_before_its_strings_quote_is_one_error() {
    let input = "x = \"@{a\"\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(S021::Value {}, at(input, "@{", 0), "@{")
            .not_safe_over(behind(input, "\"", 0), "\\")],
    );
}

#[test]
fn an_empty_hole_inside_a_call_is_a_missing_value() {
    let input = "f(\"@{)}\")\n";
    assert_parse(
        "empty_hole_in_a_call",
        Entry::Body,
        input,
        &[diag(
            S065::Value {
                sign: "@{",
                what: NoteId::MissingValue,
            },
            behind_the_token_before(input, ")", 0),
            "",
        )],
    );
}

#[test]
fn a_hole_between_text_is_clean() {
    assert_parse("hole_between_text", Entry::Body, "x = \"a@{b}c\"\n", &[]);
}
