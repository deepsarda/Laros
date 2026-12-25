//! A closing tag with a character too many, one too few, or an element inside that nothing closes.
//! "A closing tag that is a misspelling of the innermost open element's name closes that element,
//! and so does an empty one, `</>`, with one error at the closing tag" (Language specification →
//! Markup → Tags, rule 5). "A name further out closes the ones inside it, each with an error"
//! (Compiler → 10. The front end → The parser → Recovery). What stands beside the element or
//! below it reads as usual.

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S020, S082, S083, S084, S122, S123},
};

use crate::reads_as::assert_reads_as;
use crate::recovery::assert_the_first_is_shown;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `written`, which closes the innermost element, `<name>`.
fn doesnt_match(message: impl Into<Message>, written: std::ops::Range<usize>, input: &str) -> Diag {
    let text = &input[written.clone()];
    diag(message, written, text)
}

/// The error at the first `<tag` of `input` after `before`, which the closing tag of the element
/// `<around>` closes.
fn closed_from_outside(input: &str, before: &str, tag: &str, around: &str) -> Diag {
    let start = at(input, before, 0).end;
    let text = format!("<{tag}");
    diag(
        S084 {
            name: tag,
            outer: around,
        },
        start..start + text.len(),
        &text,
    )
}

/// The `>` is missing behind `tag`, and `found` comes next.
fn no_gt(input: &str, tag: &str, found: impl Into<Arg>) -> Diag {
    let end = at(input, tag, 0).end;
    diag(
        S020 {
            expected: NoteId::Quoted.with([">"]),
            found,
            fix: NoteId::AddHere.with([NoteId::Quoted.with([">"])]),
        },
        end..end,
        "",
    )
}

#[test]
fn a_character_too_many_in_a_closing_tag_is_one_error_and_the_line_below_is_whole() {
    let meant = "<b>x</b>\ny = 2\n";
    for extra in ["\"", ")", "]"] {
        let input = format!("<b>x</b{extra}>\ny = 2\n");
        let error = diag(
            S020 {
                expected: NoteId::Quoted.with([">"]),
                found: NoteId::Quoted.with([extra]),
                fix: NoteId::RemoveOrWriteInItsPlace
                    .with([NoteId::Quoted.with([extra]), NoteId::Quoted.with([">"])]),
            },
            7..8,
            extra,
        );
        assert_reads_as(Entry::Body, &input, meant, &[extra], &[error]);
    }
}

#[test]
fn a_closing_tag_with_no_gt_is_one_error_behind_its_name() {
    let input = concat!(
        "<h1>a</h1 <p>b</p>\n",
        "<p>c <b>d</b</p>\n",
        "<p>e</p\n",
        "<i>f</i>\n",
    );
    assert_parse(
        "closing_tags_with_no_gt",
        Entry::Content,
        input,
        &[
            no_gt(input, "</h1", NoteId::Quoted.with(["<"])),
            no_gt(input, "</b", NoteId::Quoted.with(["</"])),
            no_gt(input, "<p>e</p", NoteId::ALineBreak),
        ],
    );
}

#[test]
fn a_closing_tag_with_no_gt_in_a_component_is_one_error_and_the_line_below_is_whole() {
    let input = "component A() {\n  <h1>a</h1\n  <p>b</p>\n}\nrecord R { string s }\n";
    assert_parse(
        "a_closing_tag_with_no_gt_in_a_component",
        Entry::File,
        input,
        &[no_gt(input, "</h1", NoteId::ALineBreak)],
    );
}

#[test]
fn a_closing_tag_with_no_gt_at_the_files_end_is_one_error_there() {
    let input = "<p>a</p";
    assert_parse(
        "a_closing_tag_with_no_gt_at_the_files_end",
        Entry::Content,
        input,
        &[diag(
            S020 {
                expected: NoteId::Quoted.with([">"]),
                found: NoteId::EndOfFile,
                fix: NoteId::AddHere.with([NoteId::Quoted.with([">"])]),
            },
            input.len()..input.len(),
            "",
        )],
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
    assert_parse(
        "closing_tags_over_two_lines_or_with_no_name",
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

/// HTML closes an `<li>` where the next one starts. Laros doesn't, so each is a mistake,
/// and their line shows the first.
#[test]
fn list_items_with_no_closing_tags_are_a_mistake_each_and_the_list_closes() {
    let input = "<ul><li>a<li>b</ul>\n<i>c</i>\n";
    assert_the_first_is_shown(
        "list_items_with_no_closing_tags",
        Entry::Content,
        input,
        &[
            closed_from_outside(input, "<ul>", "li", "ul"),
            closed_from_outside(input, "<li>a", "li", "ul"),
        ],
    );
}

/// `<BR>` is a component, which needs its closing tag. The fix shows the line as it should be
/// where the tags around it stand on one line, and only names the tag where one doesn't.
#[test]
fn a_br_in_capitals_that_nothing_closes_is_one_error_and_the_paragraph_closes() {
    let closing_over_lines = "<p>a<BR>b</\np>\n<i>c</i>\n";
    assert_parse(
        "a_br_in_capitals_and_a_closing_tag_over_two_lines",
        Entry::Content,
        closing_over_lines,
        &[diag(
            S083 {
                name: "BR",
                outer: "p",
                before: "<p>a<BR>b",
            },
            at(closing_over_lines, "<BR", 0),
            "<BR",
        )],
    );
    let opening_over_lines = "<p\n>a<BR>b</p>\n<i>c</i>\n";
    assert_parse(
        "a_br_in_capitals_and_a_start_tag_over_two_lines",
        Entry::Content,
        opening_over_lines,
        &[closed_from_outside(opening_over_lines, ">a", "BR", "p")],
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
            diag(S082 { name: "b" }, at(input, "<b", 0), "<b"),
            diag(S123 { name: "br" }, at(input, "</br>", 0), "</br>"),
        ],
    );
}
