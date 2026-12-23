//! An attribute's string left open swallows the rest of its line. That's one mistake, so "what a
//! broken string swallowed ends at that line too, with no error of its own: a quoted attribute
//! value, a start tag, its element when no closing tag for it stands on a later line" (Compiler →
//! 10. The front end → The parser → Recovery, rule 3). The string's error is the only one whether
//! its element's closing tag was swallowed, was never written, or stands on a later line, and an
//! element around it keeps its own closing tag. The three ways to leave one open are a quoted
//! value, a hole in a quoted value, which opens a string of code (Compiler → 10. The front end →
//! The lexers → How one mode is built, the failing case), and JSX's `{` with no `}`.

use laros_diagnostics::Code;

use super::{bad_value, quoted_value_left_open};
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the quote after the hole `@{x` of `input`, which opens a string of code.
fn string_in_the_hole(input: &str) -> Diag {
    let quote = at(input, "@{x\"", 0).end - 1;
    diag(
        Code::S007,
        quote..quote + 1,
        "\"",
        "this string isn't closed before the end of its line",
        "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
    )
}

fn jsx_brace(input: &str, value: &str) -> Diag {
    bad_value(input, value, "href=@{…}")
}

// The closing tag was swallowed. Alone at the top, these are in `attributes`.

#[test]
fn a_swallowed_closing_tag_ends_only_its_own_element() {
    let quoted = "<div>\n  <a href=\"x>y</a>\n  <b>z</b>\n</div>\n";
    assert_parse(
        "quoted_value_swallows_its_closing_tag",
        Entry::Content,
        quoted,
        &[quoted_value_left_open(quoted, 0)],
    );
    let hole = "<div>\n  <a href=\"/@{x\">y</a>\n  <b>z</b>\n</div>\n";
    assert_parse(
        "hole_in_a_value_swallows_its_closing_tag",
        Entry::Content,
        hole,
        &[string_in_the_hole(hole)],
    );
    let jsx = "<div>\n  <a href={x>y</a>\n  <b>z</b>\n</div>\n";
    assert_parse(
        "jsx_brace_swallows_its_closing_tag",
        Entry::Content,
        jsx,
        &[jsx_brace(jsx, "{x>y</a>")],
    );
}

// The closing tag was never written.

#[test]
fn a_closing_tag_never_written_is_no_second_error() {
    let quoted = "<div>\n  <a href=\"x>y\n  <b>z</b>\n</div>\n";
    assert_parse(
        "quoted_value_with_no_closing_tag",
        Entry::Content,
        quoted,
        &[quoted_value_left_open(quoted, 0)],
    );
    let hole = "<div>\n  <a href=\"/@{x\">y\n  <b>z</b>\n</div>\n";
    assert_parse(
        "hole_in_a_value_with_no_closing_tag",
        Entry::Content,
        hole,
        &[string_in_the_hole(hole)],
    );
    let jsx = "<div>\n  <a href={x>y\n  <b>z</b>\n</div>\n";
    assert_parse(
        "jsx_brace_with_no_closing_tag",
        Entry::Content,
        jsx,
        &[jsx_brace(jsx, "{x>y")],
    );
}

/// With nothing around it either, and at the very end of the file.
#[test]
fn a_string_left_open_on_a_files_last_line_is_one_error() {
    for (name, input) in [
        ("quoted_value_alone_with_no_closing_tag", "<a href=\"x>y\n"),
        (
            "quoted_value_left_open_at_the_end_of_the_file",
            "<a href=\"x",
        ),
        ("quote_alone_at_the_end_of_the_file", "<a href=\""),
    ] {
        assert_parse(
            name,
            Entry::Content,
            input,
            &[quoted_value_left_open(input, 0)],
        );
    }
}

// "A `</p>` written on a later line still closes the element, since the string didn't swallow
// that one."

#[test]
fn a_closing_tag_on_a_later_line_still_closes_the_element() {
    let quoted = "<div>\n  <a href=\"x>y\n    <b>z</b>\n  </a>\n  <i>w</i>\n</div>\n";
    assert_parse(
        "quoted_value_closed_on_a_later_line",
        Entry::Content,
        quoted,
        &[quoted_value_left_open(quoted, 0)],
    );
    let hole = "<div>\n  <a href=\"/@{x\">y\n    <b>z</b>\n  </a>\n  <i>w</i>\n</div>\n";
    assert_parse(
        "hole_in_a_value_closed_on_a_later_line",
        Entry::Content,
        hole,
        &[string_in_the_hole(hole)],
    );
    let jsx = "<div>\n  <a href={x>y\n    <b>z</b>\n  </a>\n  <i>w</i>\n</div>\n";
    assert_parse(
        "jsx_brace_closed_on_a_later_line",
        Entry::Content,
        jsx,
        &[jsx_brace(jsx, "{x>y")],
    );
}

/// The later `</a>` belongs to the `<a>` that opens after the broken line, so the broken one still
/// ends at its line.
#[test]
fn a_later_elements_closing_tag_is_not_the_broken_ones() {
    let input = "<div>\n  <a href=\"x>y</a>\n  <a href=\"/z\">w</a>\n</div>\n";
    assert_parse(
        "quoted_value_before_an_element_of_its_name",
        Entry::Content,
        input,
        &[quoted_value_left_open(input, 0)],
    );
}

// Around it.

/// The elements around the broken one are both really left open: an error at each of those, and
/// none at the `<a>`.
#[test]
fn an_element_around_it_that_is_never_closed_still_is_an_error() {
    let input = "<div>\n  <a href=\"x>y</a>\n";
    assert_parse(
        "quoted_value_in_an_element_never_closed",
        Entry::Content,
        input,
        &[
            diag(
                Code::S082,
                at(input, "<div", 0),
                "<div",
                "<div> is never closed",
                "Close it with `</div>`.",
            ),
            quoted_value_left_open(input, 0),
        ],
    );
}

#[test]
fn the_code_around_it_goes_on_after_its_line() {
    let input = concat!(
        "component C(boolean a) {\n",
        "  if (a) {\n",
        "    <p class=\"b>c</p>\n",
        "  }\n",
        "  <i>d</i>\n",
        "}\n",
    );
    assert_parse(
        "quoted_value_left_open_in_an_ifs_block",
        Entry::File,
        input,
        &[quoted_value_left_open(input, 0)],
    );
}

#[test]
fn a_line_that_ends_in_two_characters_ends_the_string_too() {
    let input = "<div>\r\n  <a href=\"x>y</a>\r\n  <b>z</b>\r\n</div>\r\n";
    assert_parse(
        "quoted_value_left_open_before_crlf",
        Entry::Content,
        input,
        &[quoted_value_left_open(input, 0)],
    );
}
