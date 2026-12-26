//! A closing tag with no `>`, or with another sign in its place, one with a wrong name, or an element inside
//! that nothing closes.
//! "A closing tag that is a misspelling of the innermost open element's name closes that element,
//! and so does an empty one, `</>`, with one error at the closing tag" (Language specification →
//! Markup → Tags, rule 5). "A name further out closes the ones inside it, each with an error"
//! (Compiler → 10. The front end → The parser → Recovery). What stands beside the element or
//! below it reads as usual.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S082, S122},
};

use super::closed_line_break;
use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, diag};

/// The error at `written`, which closes the innermost element, `<name>`.
fn doesnt_match(closing: S122<&str, &str>, written: std::ops::Range<usize>, input: &str) -> Diag {
    let name = closing.open;
    let text = &input[written.clone()];
    diag(closing, written, text).safe(&format!("</{name}>"))
}

#[test]
fn a_closing_tag_with_no_gt_is_one_error_behind_its_name() {
    let input = concat!(
        "<h1>a</h1 <p>b</p>\n",
        "<p>c <b>d</b</p>\n",
        "<p>e</p\n",
        "<i>f</i>\n",
    );
    assert_errors(
        Entry::Content,
        input,
        &[
            diag(
                S020::Bracket {
                    missing: ">",
                    place: NoteId::AfterWord.with(["h1"]),
                },
                behind(input, "h1", 1),
                "",
            )
            .safe(">"),
            diag(
                S020::Bracket {
                    missing: ">",
                    place: NoteId::AfterWord.with(["b"]),
                },
                behind(input, "b", 2),
                "",
            )
            .safe(">"),
            diag(
                S020::Bracket {
                    missing: ">",
                    place: NoteId::AfterWord.with(["p"]),
                },
                behind(input, "p", 5),
                "",
            )
            .safe(">"),
        ],
    );
}

/// What stands in the place of the `>` is no part of the tag. The value ends with its line.
#[test]
fn a_closing_tag_with_a_sign_in_the_place_of_its_gt_is_one_error_behind_its_name() {
    for input in [
        "x = <p></p.\ny = 2\n",
        "x = <p></p + 1\ny = 2\n",
        "x = [<p></p. 2, 3]\ny = 2\n",
        "<p></p)>\ny = 2\n",
        "<p></p]>\ny = 2\n",
    ] {
        let missing = S020::Bracket {
            missing: ">",
            place: NoteId::AfterWord.with(["p"]),
        };
        let expected = diag(missing, behind(input, "p", 1), "").safe(">");
        assert_errors(Entry::Body, input, &[expected]);
    }
}

#[test]
fn a_closing_tag_with_no_gt_in_a_component_is_one_error_and_the_line_below_is_whole() {
    let input = "component A() {\n  <h1>a</h1\n  <p>b</p>\n}\nrecord R { string s }\n";
    assert_parse(
        "a_closing_tag_with_no_gt_in_a_component",
        Entry::File,
        input,
        &[diag(
            S020::Bracket {
                missing: ">",
                place: NoteId::AfterWord.with(["h1"]),
            },
            behind(input, "h1", 1),
            "",
        )
        .safe(">")],
    );
}

#[test]
fn a_closing_tag_with_no_gt_at_the_files_end_is_one_error_there() {
    let input = "<p>a</p";
    assert_errors(
        Entry::Content,
        input,
        &[diag(
            S020::Bracket {
                missing: ">",
                place: NoteId::AfterWord.with(["p"]),
            },
            input.len()..input.len(),
            "",
        )
        .safe(">")],
    );
}

/// The name on the next line belongs to the tag, an empty one inside an element of the same name
/// closes the inner of the two, and a name in the wrong case is the one error of a tag that has no
/// `>` either.
#[test]
fn a_closing_tag_over_two_lines_or_with_no_name_closes_the_innermost() {
    let input = concat!(
        "<div>a</\n",
        "Div>\n",
        "<div><div>b</></div>\n",
        "<div>d</Div\n",
        "<i>c</i>\n",
    );
    assert_errors(
        Entry::Content,
        input,
        &[
            doesnt_match(
                S122 {
                    name: "Div",
                    open: "div",
                },
                at(input, "</\nDiv>", 0),
                input,
            ),
            doesnt_match(
                S122 {
                    name: "",
                    open: "div",
                },
                at(input, "</>", 0),
                input,
            ),
            doesnt_match(
                S122 {
                    name: "Div",
                    open: "div",
                },
                at(input, "</Div", 0),
                input,
            ),
        ],
    );
}

/// Only a `</` on the line of a value: the element ends with its line, and the statement below is
/// one of its own.
#[test]
fn a_closing_tag_being_typed_in_a_value_is_one_error_and_the_line_below_is_whole() {
    let input = "x = <p></\ny = 2\n";
    assert_parse(
        "a_closing_tag_being_typed_in_a_value",
        Entry::Body,
        input,
        &[doesnt_match(
            S122 {
                name: "",
                open: "p",
            },
            at(input, "</", 0),
            input,
        )],
    );
}

/// `</br>` is one letter from `<b>`, and never a misspelling of it: HTML never closes a `<br>`. So
/// nothing closes the `<b>`, and the `</br>` closes nothing.
#[test]
fn a_closing_tag_for_br_leaves_the_bold_element_open() {
    let input = "<b>a\n</br>\n<i>c</i>\n";
    assert_parse(
        "a_closing_tag_for_br_in_an_open_bold_element",
        Entry::Content,
        input,
        &[
            diag(S082 { name: "b" }, at(input, "<b", 0), "<b").not_safe_over(4..4, "</b>"),
            closed_line_break(input),
        ],
    );
}
