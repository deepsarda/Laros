//! Arms are items on lines: a line break or a `;` stands between two, and one `;` may follow the
//! last (Language specification → How to read this specification → Grammar notation: "Two commas
//! or two `;` in a row are a syntax error"; "A comma between two match arms is a syntax error").

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error over `extra`, a run of `;` that starts at `start`.
fn extra(start: usize, extra: &str) -> Diag {
    diag(
        Code::S020,
        start..start + extra.len(),
        extra,
        &format!("expected a `match` arm, found `{extra}`"),
        &format!("Remove `{extra}`, or write a `match` arm in its place."),
    )
}

#[test]
fn one_semicolon_between_two_arms_and_after_the_last_is_allowed() {
    let checked = assert_parse(
        "one_semicolon_after_an_arm",
        Entry::Body,
        concat!(
            "number a = match (s) { 1 => 2; 2 => 3; }\n",
            "number a = match (s) {\n",
            "  1 => 2;\n",
            "  2 => 3\n",
            "  ;\n",
            "}\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 4);
}

#[test]
fn a_run_of_extra_semicolons_is_one_error_and_every_arm_stays() {
    let input = concat!(
        "number a = match (s) { 1 => 2;; 2 => 3 }\n",
        "number a = match (s) { 1 => 2;;; 2 => 3;; }\n",
        "number a = match (s) { ; 1 => 2 }\n",
        "number a = match (s) {\n",
        "  1 => 2;\n",
        "  ; 2 => 3\n",
        "}\n",
    );
    let checked = assert_parse(
        "extra_semicolons_between_arms",
        Entry::Body,
        input,
        &[
            extra(at(input, ";;", 0).start + 1, ";"),
            extra(at(input, ";;;", 0).start + 1, ";;"),
            extra(at(input, "3;;", 0).start + 2, ";"),
            extra(at(input, "{ ;", 0).start + 2, ";"),
            extra(at(input, "\n  ;", 0).start + 3, ";"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 7);
}

/// An arm's own error says nothing about the `;` after it.
#[test]
fn an_extra_semicolon_after_a_broken_arm_is_still_an_error() {
    let input = "number a = match (s) { + => 2;; 2 => 3 }\n";
    assert_parse(
        "extra_semicolon_after_a_broken_arm",
        Entry::Body,
        input,
        &[
            diag(
                Code::S020,
                at(input, "+", 0),
                "+",
                "expected a pattern, found `+`",
                "Remove `+`, or write a pattern in its place.",
            ),
            extra(at(input, ";;", 0).start + 1, ";"),
        ],
    );
}

/// The `;` is there already, and a second one would be an error of its own, so the comma is what
/// goes.
#[test]
fn a_comma_before_a_semicolon_between_arms_is_one_error_fixed_by_dropping_it() {
    let input = "number a = match (s) { 1 => 2,; 2 => 3 }\n";
    assert_parse(
        "comma_and_semicolon_between_arms",
        Entry::Body,
        input,
        &[diag(
            Code::S071,
            at(input, ",", 0),
            ",",
            "a comma can't stand between `match` arms: arms are items on lines",
            "Remove the `,`.",
        )
        .safe("")],
    );
}
