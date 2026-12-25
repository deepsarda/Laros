//! Arms are items on lines: a line break or a `;` stands between two, and one `;` may follow the
//! last (Language specification → How to read this specification → Grammar notation: "Two commas
//! or two `;` in a row are a syntax error"; "A comma between two match arms is a syntax error").

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S020, S067, S071},
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error over `extra`, a run of `;` that starts at `start`.
fn extra(start: usize, extra: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::AMatchArm,
            found: NoteId::Quoted.with([extra]),
            fix: NoteId::RemoveOrWriteInItsPlace
                .with([NoteId::Quoted.with([extra]), Arg::from(NoteId::AMatchArm)]),
        },
        start..start + extra.len(),
        extra,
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
        "number a = match (s) { 1 => 2;;; 2 => 3;\n  ; }\n",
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
            extra(at(input, "\n  ; }", 0).start + 3, ";"),
            extra(at(input, "{ ;", 0).start + 2, ";"),
            extra(at(input, "\n  ; 2", 0).start + 3, ";"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 7);
}

/// An arm's own error says nothing about the `;` after it.
#[test]
fn an_extra_semicolon_after_a_broken_arm_is_still_an_error() {
    let input = "number a = match (s) { + => 2;\n  ; 2 => 3 }\n";
    assert_parse(
        "extra_semicolon_after_a_broken_arm",
        Entry::Body,
        input,
        &[
            diag(
                S020 {
                    expected: NoteId::APattern,
                    found: NoteId::Quoted.with(["+"]),
                    fix: NoteId::RemoveOrWriteInItsPlace
                        .with([NoteId::Quoted.with(["+"]), Arg::from(NoteId::APattern)]),
                },
                at(input, "+", 0),
                "+",
            ),
            extra(at(input, ";", 1).start, ";"),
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
            S071 {
                fix: NoteId::EndTheArmAtItsSemicolon,
            },
            at(input, ",", 0),
            ",",
        )
        .safe("")],
    );
}

/// In a component an arm may be text by mistake, and one name before a `,` or before another arm
/// isn't: it's that arm's value, so what's wrong is what stands between the arms.
#[test]
fn a_name_for_an_arms_value_in_a_component_is_no_text_before_the_next_arm() {
    for (name, arms, message, wrong, safe) in [
        (
            "names_arm_and_a_comma_at_its_lines_end",
            "\n    A => loading,\n    B => <p>b</p>\n  ",
            Message::from(S071 {
                fix: NoteId::EndTheArmWithoutComma,
            }),
            ",",
            Some(""),
        ),
        (
            "names_arm_and_a_comma_before_the_next_on_its_line",
            " A => loading, B => <p>b</p> ",
            Message::from(S071 {
                fix: NoteId::EndTheArmWithoutComma,
            }),
            ",",
            Some(";"),
        ),
        (
            "names_arm_and_the_next_on_its_line",
            " A => loading B => <p>b</p> ",
            Message::from(S067 {
                word: "B => <p>b</p>",
                what: NoteId::AnotherArm,
            }),
            "B => <p>b</p>",
            None,
        ),
    ] {
        let input = format!("component C(Status s) {{\n  match (s) {{{arms}}}\n}}\n");
        let error = diag(message, at(&input, wrong, 0), wrong);
        let expected = [match safe {
            Some(edit) => error.safe(edit),
            None => error,
        }];
        let checked = assert_parse(name, Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2, "{input}");
    }
}
