//! What stands in a start tag and is no attribute: an `@if`, a brace, a quote with no other one, and
//! code. It's one error over all of it, and the tag goes on after it. A tag with no `>` is one error
//! at its `<`, whatever else it holds: "a syntax error is reported at the first token no production
//! can take there", and "one that's never closed" at its opening (Language specification → Grammar
//! notation; Markup → Attributes).

use laros_diagnostics::Code;

use super::quoted_value_left_open;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the first `tag` of `input`, a start tag with no `>`.
fn tag_left_open(input: &str, tag: &str) -> Diag {
    let lt = at(input, tag, 0).start;
    diag(
        Code::S021,
        lt..lt + 1,
        "<",
        &format!("this `{tag}` is never closed"),
        "Close it with `>` or `/>`.",
    )
}

/// The error over the first `written` of `input`, which is no attribute.
pub(super) fn no_attribute(input: &str, written: &str) -> Diag {
    diag(
        Code::S078,
        at(input, written, 0),
        written,
        &format!("`{written}` can't stand among a tag's attributes"),
        "Remove it, or write an attribute: name=\"text\" or name=@{value}.",
    )
}

/// Asserts that `line` above an element is the one error `expected`.
#[track_caller]
fn assert_one_error_on_its_line(name: &str, line: &str, expected: impl Fn(&str) -> Diag) {
    let input = format!("{line}\n<i>below</i>\n");
    assert_parse(name, Entry::Content, &input, &[expected(&input)]);
}

/// A condition around an attribute, as other templates have it.
#[test]
fn an_if_among_the_attributes_is_one_error_with_its_else_and_the_element_stays() {
    assert_one_error_on_its_line(
        "an_if_among_the_attributes",
        "<div @if (a) { x } else { y }>c</div>",
        |input| no_attribute(input, "@if (a) { x } else { y }"),
    );
}

/// The `>` was left out before the `@if`, so the closing tag is the first thing that ends the tag.
#[test]
fn an_if_right_after_a_tags_name_is_the_one_error_of_the_tag() {
    assert_one_error_on_its_line(
        "an_if_right_after_a_tags_name",
        "<p@if (a) { x }</p>",
        |input| tag_left_open(input, "<p"),
    );
}

#[test]
fn a_brace_or_a_lt_among_the_attributes_is_one_error_and_the_element_stays() {
    assert_one_error_on_its_line("a_brace_among_the_attributes", "<p }>a</p>", |input| {
        no_attribute(input, "}")
    });
    assert_one_error_on_its_line("a_lt_among_the_attributes", "<div<>a</div>", |input| {
        let lt = at(input, "<>", 0).start;
        let error = no_attribute(input, "<");
        Diag {
            at: lt..lt + 1,
            ..error
        }
    });
}

/// The component's own brace isn't an attribute of the tag being typed before it.
#[test]
fn a_tag_being_typed_before_the_brace_of_its_component_is_one_error() {
    let input = "component C() { <p }\nrecord R { string s }\n";
    assert_parse(
        "a_tag_being_typed_before_the_brace_of_its_component",
        Entry::File,
        input,
        &[tag_left_open(input, "<p")],
    );
}

/// A comment of another language below it is a mistake of its own, and hides neither the element on
/// the next line nor the component's brace.
#[test]
fn a_javascript_comment_below_a_tag_being_typed_is_an_error_beside_the_tags() {
    let input = concat!(
        "component C() {\n",
        "  <p\n",
        "  /* note */\n",
        "  <b>x</b>\n",
        "}\n",
        "record R { string s }\n",
    );
    let comment = diag(
        Code::S003,
        at(input, "/* note */", 0),
        "/* note */",
        "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        "Put the text between <!-- and -->. `laros fix` does this.",
    )
    .safe("<!-- note -->");
    assert_parse(
        "a_javascript_comment_below_a_tag_being_typed",
        Entry::File,
        input,
        &[tag_left_open(input, "<p"), comment],
    );
}

/// Code below a tag with no `>`, up to the next line that starts with a `<`.
#[test]
fn code_below_a_tag_with_no_gt_is_part_of_the_tags_one_error() {
    let input = "<p class=\"a\"\n  if (a) { b() }\n  <i>c</i>\ny = 2\n";
    assert_parse(
        "code_below_a_tag_with_no_gt",
        Entry::Body,
        input,
        &[tag_left_open(input, "<p")],
    );
}

/// A quote typed after a tag's name takes the rest of its line, with every closing tag on it.
#[test]
fn a_quote_after_a_tags_name_is_one_error_over_the_rest_of_its_line() {
    assert_one_error_on_its_line("a_quote_after_a_tags_name", "<p>a<BR\">b</p>", |input| {
        no_attribute(input, "\">b</p>")
    });
}

#[test]
fn a_quoted_value_left_open_ends_the_elements_of_its_line_with_it() {
    assert_one_error_on_its_line(
        "a_quoted_value_left_open_in_a_paragraph",
        "<p><a id=\"x</p>",
        |input| quoted_value_left_open(input, 0),
    );
}
