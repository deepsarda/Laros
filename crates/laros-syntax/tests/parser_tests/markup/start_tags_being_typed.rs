//! "A start tag still being typed ends where its line does when the next line starts with a `<`,
//! a `</` or an `@` keyword: the tag is the one error, and the lines below it read as usual"
//! (Language specification → Markup → Attributes). It's what an editor holds at almost every
//! keystroke, so the lines below must keep their own trees. The error is at the tag's `<`, and
//! says how a start tag closes.

use laros_diagnostics::Code;

use super::quoted_value_left_open;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the `<` of the `nth` `tag` of `input`, whose `>` isn't written yet.
fn still_open(input: &str, tag: &str, nth: usize) -> Diag {
    let lt = at(input, tag, nth).start;
    diag(
        Code::S021,
        lt..lt + 1,
        "<",
        &format!("this `{tag}` is never closed"),
        "Close it with `>` or `/>`.",
    )
}

macro_rules! typed_above {
    ($($(#[$note:meta])* $name:ident: $entry:ident, $input:expr, $tag:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input: &str = $input;
            assert_parse(stringify!($name), Entry::$entry, input, &[still_open(input, $tag, 0)]);
        }
    )*};
}

// By what the next line starts with.
typed_above! {
    a_tag_typed_above_a_closing_tag: Content, "<div>\n  <sp\n</div>\n", "<sp";
    a_tag_typed_above_an_element: Content, "<div>\n  <sp\n  <p>x</p>\n</div>\n", "<sp";
    a_tag_typed_above_an_if: Content, "<div>\n  <sp\n  @if (a) { x }\n</div>\n", "<sp";
    a_tag_typed_above_a_for:
        Content, "<div>\n  <sp\n  @for (Row r of rows; key r.id) { x }\n</div>\n", "<sp";
    a_tag_typed_above_a_match: Content, "<div>\n  <sp\n  @match (a) { _ => x }\n</div>\n", "<sp";
    a_tag_typed_above_a_catch:
        Content, "<Boundary>\n  <sp\n  @catch (e, c) { x }\n</Boundary>\n", "<sp";
    a_tag_typed_above_an_empty_line_and_an_element:
        Content, "<div>\n  <sp\n\n  <p>x</p>\n</div>\n", "<sp";
    a_tag_typed_above_a_comment_and_an_element:
        Content, "<div>\n  <sp\n  <!-- c -->\n  <p>x</p>\n</div>\n", "<sp";
}

// By what the tag holds already.
typed_above! {
    a_tag_with_an_attribute_typed_above_an_element:
        Content, "<div>\n  <p class=\"a\"\n  <b>x</b>\n</div>\n", "<p";
    a_tag_with_an_attributes_name_typed_above_an_element:
        Content, "<div>\n  <p class\n  <b>x</b>\n</div>\n", "<p";
    a_tag_with_a_handler_typed_above_an_element:
        Content, "<div>\n  <p on:click=@{f}\n  <b>x</b>\n</div>\n", "<p";
    a_tag_with_attributes_on_two_lines_typed_above_an_element:
        Content, "<div>\n  <p class=\"a\"\n    id=\"b\"\n  <b>x</b>\n</div>\n", "<p";
    a_component_typed_above_an_element:
        Content, "<div>\n  <Card title=\"a\"\n  <b>x</b>\n</div>\n", "<Card";
    /// A void element has no content to end either.
    a_void_element_typed_above_an_element: Content, "<div>\n  <br\n  <b>x</b>\n</div>\n", "<br";
    /// Its closing tag is written, on a later line, and still closes it.
    a_tag_typed_above_its_own_content_and_closing_tag:
        Content, "<div>\n  <p\n    <b>x</b>\n  </p>\n</div>\n", "<p";
}

// In code: a body, a block and a function hold the lines below it as before.
typed_above! {
    a_tag_typed_alone_in_a_component: File, "component C() {\n  <sp\n}\n", "<sp";
    a_tag_typed_above_an_element_of_a_component:
        File, "component C() {\n  <sp\n  <p>x</p>\n}\n", "<sp";
    a_tag_typed_above_a_style_block:
        File, "component C() {\n  <p>x</p>\n  <sp\n  style { p { margin: 0 } }\n}\n", "<sp";
    /// Only a `<`, a `</` or an `@` keyword ends the tag, so this line reads as more attributes. A
    /// value of theirs that's written wrong is part of the tag's own mistake.
    a_tag_typed_above_a_declaration:
        File, "component C() {\n  <sp\n  number a = 1\n}\n", "<sp";
    a_tag_typed_at_the_end_of_an_ifs_block:
        File, "component C(boolean a) {\n  if (a) {\n    <sp\n  }\n  <p>x</p>\n}\n", "<sp";
}

// Lines that end in two characters.
typed_above! {
    a_tag_typed_above_a_closing_tag_after_crlf:
        Content, "<div>\r\n  <sp\r\n</div>\r\n", "<sp";
    a_tag_with_an_attribute_typed_above_an_element_after_crlf:
        Content, "<div>\r\n  <p class=\"a\"\r\n  <b>x</b>\r\n</div>\r\n", "<p";
    a_tag_typed_above_an_if_after_crlf:
        Content, "<div>\r\n  <sp\r\n  @if (a) { x }\r\n</div>\r\n", "<sp";
    a_tag_typed_above_an_element_of_a_component_after_crlf:
        File, "component C() {\r\n  <sp\r\n  <p>x</p>\r\n}\r\n", "<sp";
}

// At the end of the file.
typed_above! {
    a_tag_typed_at_the_end_of_the_file: Content, "<sp", "<sp";
    a_tag_typed_on_the_last_line: Content, "<sp\n", "<sp";
    a_tag_typed_on_the_last_line_after_crlf: Content, "<sp\r\n", "<sp";
    a_tag_with_an_attribute_typed_at_the_end_of_the_file: Content, "<p class=\"a\"", "<p";
    a_tag_with_a_space_typed_at_the_end_of_the_file: Content, "a <p ", "<p";
}

/// What's open around the tag at the end of the file is really never closed: one error each.
#[test]
fn a_tag_typed_at_the_end_of_the_file_inside_an_element_leaves_both_open() {
    let input = "component C() {\n  <div>\n    <sp";
    assert_parse(
        "tag_typed_at_the_end_of_the_file_in_an_element",
        Entry::File,
        input,
        &[
            super::left_open(input, "{", 0, "`}` where its block ends"),
            diag(
                Code::S082,
                at(input, "<div", 0),
                "<div",
                "<div> is never closed",
                "Close it with `</div>`.",
            ),
            still_open(input, "<sp", 0),
        ],
    );
}

/// Each tag is a mistake of its own.
#[test]
fn two_tags_typed_on_lines_of_their_own_are_one_error_each() {
    let input = "<div>\n  <sp\n  <em\n</div>\n";
    assert_parse(
        "two_tags_being_typed",
        Entry::Content,
        input,
        &[still_open(input, "<sp", 0), still_open(input, "<em", 0)],
    );
}

/// The missing value is the one mistake: "a value missing at a line's end is one error there". The
/// tag that isn't closed after it is the same slip.
#[test]
fn a_tag_typed_up_to_an_equals_sign_is_only_the_missing_value() {
    for (name, input) in [
        (
            "attributes_equals_sign_typed_above_an_element",
            "<div>\n  <p class=\n  <b>x</b>\n</div>\n",
        ),
        (
            "attributes_equals_sign_typed_above_an_element_after_crlf",
            "<div>\r\n  <p class=\r\n  <b>x</b>\r\n</div>\r\n",
        ),
        (
            "attributes_equals_sign_typed_at_the_end_of_the_file",
            "<p class=",
        ),
    ] {
        let end = at(input, "=", 0).end;
        assert_parse(
            name,
            Entry::Content,
            input,
            &[diag(
                Code::S065,
                end..end,
                "",
                "a value is missing after `=`",
                "Write the value, or remove the `=`.",
            )],
        );
    }
}

/// So is the quote's: "what a broken string swallowed ends at that line too".
#[test]
fn a_tag_typed_up_to_a_quote_is_only_the_open_string() {
    let input = "<div>\n  <p class=\"\n  <b>x</b>\n</div>\n";
    assert_parse(
        "attributes_quote_typed_above_an_element",
        Entry::Content,
        input,
        &[quoted_value_left_open(input, 0)],
    );
}

/// A tag whose attributes, or whose `>`, stand on the next lines isn't still being typed.
#[test]
fn a_tag_that_goes_on_on_the_next_line_is_clean() {
    assert_parse(
        "tags_over_lines",
        Entry::Content,
        concat!(
            "<p\n  class=\"a\"\n\n  id=\"b\"\n>x</p>\n",
            "<br\n/>\n",
            "<p <!-- c -->\n  hidden>y</p>\r\n",
            "<p\r\n  hidden\r\n>z</p>\n",
        ),
        &[],
    );
}
