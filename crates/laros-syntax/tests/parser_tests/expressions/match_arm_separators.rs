//! Arms are items on lines: a line break or a `;` stands between two, and one `;` may follow the
//! last (Language specification → How to read this specification → Grammar notation: "Two commas
//! or two `;` in a row are a syntax error"; "A comma between two match arms is a syntax error").

use laros_diagnostics::{
    Message, NoteId,
    messages::{S020, S067, S071},
};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_errors, assert_parse, at, diag};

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
        "number a = match (s) { 1 => 2;;; 2 => 3;\n  ; }\n",
        "number a = match (s) { ; 1 => 2 }\n",
        "number a = match (s) {\n",
        "  1 => 2;\n",
        "  ; 2 => 3\n",
        "}\n",
    );
    let checked = assert_errors(
        Entry::Body,
        input,
        &[
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([";"]),
                },
                at(input, ";", 1),
                ";",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([";;"]),
                },
                71..73,
                ";;",
            )
            .not_safe(""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([";"]),
                },
                at(input, ";", 6),
                ";",
            )
            .not_safe_over(at(input, "  ;", 0), ""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([";"]),
                },
                at(input, ";", 7),
                ";",
            )
            .not_safe_over(at(input, " ;", 1), ""),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([";"]),
                },
                at(input, ";", 9),
                ";",
            )
            .not_safe_over(at(input, "  ;", 1), ""),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 7);
}

/// An arm's own error says nothing about the `;` after it.
#[test]
fn an_extra_semicolon_after_a_broken_arm_is_still_an_error() {
    let input = "number a = match (s) { + => 2;\n  ; 2 => 3 }\n";
    assert_errors(
        Entry::Body,
        input,
        &[
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with(["+"]),
                },
                at(input, "+", 0),
                "+",
            ),
            diag(
                S020::Leftover {
                    found: NoteId::Quoted.with([";"]),
                },
                at(input, ";", 1),
                ";",
            )
            .not_safe_over(at(input, "  ;", 0), ""),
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
        &[diag(S071::BetweenCases {}, at(input, ",", 0), ",").safe("")],
    );
}

/// In a component an arm may be text by mistake, and one name before a `,` or before another arm
/// isn't: it's that arm's value, so what's wrong is what stands between the arms.
#[test]
fn a_name_for_an_arms_value_in_a_component_is_no_text_before_the_next_arm() {
    for (arms, message, wrong, safe) in [
        (
            "\n    A => loading,\n    B => <p>b</p>\n  ",
            Message::from(S071::BetweenCases {}),
            ",",
            Some(""),
        ),
        (
            " A => loading, B => <p>b</p> ",
            Message::from(S071::BetweenCases {}),
            ",",
            Some(";"),
        ),
        (
            " A => loading B => <p>b</p> ",
            Message::from(S067::TwoCases {}),
            "B => <p>b</p>",
            None,
        ),
    ] {
        let input = format!("component C(Status s) {{\n  match (s) {{{arms}}}\n}}\n");
        let place = at(&input, wrong, 0);
        let error = diag(message, place.clone(), wrong);
        let expected = [match safe {
            Some(edit) => error.safe(edit),
            None => error.not_safe_over(place.start - 1..place.start, "\n  "),
        }];
        let checked = assert_errors(Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2, "{input}");
    }
}

/// Braces don't end a line either. Both ways that the help names are right: a `;`, and a line for each.
#[test]
fn two_cases_on_one_line_are_one_error_that_starts_a_new_line_at_the_second() {
    for (marked, right) in [
        (
            "Light => \"a\"  «Dark => \"b\"»",
            "Light => \"a\"; Dark => \"b\"",
        ),
        (
            "Light => \"a\" «Dark => \"b\"» Auto => \"c\"",
            "Light => \"a\"; Dark => \"b\"; Auto => \"c\"",
        ),
        (
            "Light => { f() } «Dark => { g() }»",
            "Light => { f() }; Dark => { g() }",
        ),
    ] {
        let (first, rest) = marked.split_once('«').expect("a mark");
        let (second, others) = rest.split_once('»').expect("its end");
        let input = format!("match (theme) {{ {first}{second}{others} }}\n");
        let place = at(&input, second, 0);
        let gap = place.start - (first.len() - first.trim_end().len())..place.start;
        let error = diag(S067::TwoCases {}, place, second).not_safe_over(gap, "\n");
        assert_errors(Entry::Body, &input, &[error]);
        for right in [right.to_owned(), right.replace("; ", "\n")] {
            let input = format!("match (theme) {{ {right} }}\n");
            assert_errors(Entry::Body, &input, &[]);
        }
    }
}
