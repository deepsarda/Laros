//! What counts as white space in a page's text: "spaces, tabs and line breaks" (Language
//! specification → Markup → Whitespace in text). A line break is "a line feed, or a carriage
//! return and a line feed" (Lexical structure), so a file's text is the same with either line
//! ending, and a carriage return with no line feed after it is a character like any other.
//!
//! [`assert_texts`] reads each source here with both line endings.

use crate::same_lines::assert_same_lines;
use crate::text_in_pre_and_textarea::{
    KEEPING, assert_texts, assert_texts_inside, dump, with_crlf,
};

/// Asserts the texts of `inside`, in an element, in a component, and in the braces of an `@if`.
#[track_caller]
fn assert_usual_texts(inside: &str) {
    assert_texts(&format!("<p>{inside}</p>"));
    assert_texts(&format!("<Card>{inside}</Card>"));
    assert_texts(&format!("<div>@if (x) {{ <b>{inside}</b> }}</div>"));
}

#[test]
fn a_run_of_spaces_tabs_and_line_breaks_is_one_space() {
    for inside in [
        "«a  b→a b»",
        "«a\tb→a b»",
        "«a\nb→a b»",
        "«a\n\nb→a b»",
        "«a \t \n\t b  c→a b c»",
        // Between two children too, where a line break is a space.
        "<b>«a»</b>« \t→ »<i>«b»</i>",
        "<b>«a»</b>«\n→ »<i>«b»</i>",
        "«a\n→a »<b>«b»</b>«\n\t c→ c»",
        "@{x}«\n→ »@{x}",
    ] {
        assert_usual_texts(inside);
    }
}

#[test]
fn a_run_at_an_elements_start_or_end_is_nothing_with_a_line_break_in_it_and_a_space_without() {
    for inside in [
        "«\n  a\n→a»",
        "«\n\ta\n\t→a»",
        "«\t\na \t\n \t→a»",
        "«\n\n\na→a»",
        "«\ta\t→ a »",
        "«  a→ a»",
        "«a  →a »",
        "«\n a →a »",
        "« a\n→ a»",
        // All of it is one run, at the start and at the end.
        "«\n→»",
        "« \t\n\t →»",
        "«\t→ »",
        // Only the first run is at the start, and only the last one at the end.
        "«\n→»<b>«a»</b>«\n→ »<i>«b»</i>«\n→»",
        "«\n→»@{x}«\t→ »",
    ] {
        assert_usual_texts(inside);
    }
}

/// "A carriage return not followed by a line feed" is an error in code, and markup text "may hold
/// any Unicode character" (Lexical structure → Source text). It's no line break, so it's no white
/// space: it's shown, and the white space on each side of it is a run of its own.
#[test]
fn a_carriage_return_with_no_line_feed_is_a_character_of_the_text() {
    for inside in [
        "«a\rb»",
        "«\ra\r»",
        "«a\r\rb»",
        "« \r »",
        "«a \r\t b→a \r b»",
        "«a\r\r\nb→a\r b»",
        "«\n\ra→\ra»",
        "«a\r \n→a\r»",
    ] {
        assert_usual_texts(inside);
    }
    // None right after the tag is the line break that doesn't count there.
    for inside in ["«a\rb»", "«\ra»", "«\n\ra→\ra»", "«a\r»", "« \r »"] {
        assert_texts_inside(inside);
    }
}

/// Other languages count these as white space: a no-break space, a form feed, a vertical tab, a
/// next line and a line separator.
#[test]
fn no_other_character_is_white_space() {
    for blank in ['\u{a0}', '\u{c}', '\u{b}', '\u{85}', '\u{2028}'] {
        assert_usual_texts(&format!("«{blank}a{blank}{blank}b{blank}»"));
        assert_usual_texts(&format!("«\n{blank} \t a\n→{blank} a»"));
        assert_texts_inside(&format!("«\n{blank}\n→{blank}\n»"));
    }
}

/// "The text inside `<pre>` and `<textarea>`" is "kept exactly as written", but for "one line break
/// straight after" the tag.
#[test]
fn a_tab_or_a_line_break_in_kept_text_stays() {
    for inside in [
        "«\ta\t\tb \t»",
        "«a\nb\n\n  c\n»",
        "«\n\ta\n\tb→\ta\n\tb»",
        "«\n\n\na→\n\na»",
        // The one that doesn't count stands straight after the tag.
        "«\t\na»",
        "« \n»",
        "<b>«\n\ta\n»</b>«\n»",
        // Each line break is `\n`, in a file with both line endings too. A `\r` before one stays.
        "«a\r\nb\nc\r\n→a\nb\nc\n»",
        "«\r\n\n\r\na→\n\na»",
        "«a\r\r\nb→a\r\nb»",
    ] {
        assert_texts_inside(inside);
    }
    // Next to text by the usual rules, on both sides.
    for tag in KEEPING {
        assert_texts(&format!(
            "<div>«\n\ta\n\tb →a b »<{tag}>«\n\tc\n\td\n→\tc\n\td\n»</{tag}>«\n\te\n→ e»</div>"
        ));
    }
}

/// "A quoted attribute value" is the second of the "three things … kept exactly as written", and
/// "its line breaks are part of it, each as `\n`" (Markup → Attributes).
#[test]
fn a_quoted_attribute_value_keeps_its_white_space() {
    for element in [
        "<p title=\"«  a\t b »\">«c»</p>",
        "<p title=\"«\n  a\n\tb\n»\">«c»</p>",
        "<p title=\"«\n»@{x}« \n\t»@{x}«\t»\">«c»</p>",
        "<p title=\"«a\rb»\">«c»</p>",
        "<p title=\"«a\r\nb\nc→a\nb\nc»\">«c»</p>",
        "<p title=\"«a\r\r\nb→a\r\nb»\">«c»</p>",
    ] {
        assert_texts(element);
    }
}

/// A body with code, strings, comments, page text and kept text.
#[test]
fn a_component_is_the_same_body_with_either_line_ending() {
    let src = concat!(
        "component C(List<string> lines, boolean x) {\n",
        "  <!-- One\n       and two. -->\n",
        "  string whole = \"\"\"\n",
        "    a\n",
        "\n",
        "      b @{x}\n",
        "    \"\"\"\n",
        "  function string first(\n",
        "    number n,\n",
        "  ) {\n",
        "    return lines[n]\n",
        "  }\n",
        "\n",
        "  <p\n",
        "    title=\"a\n  b\"\n",
        "    on:click=@{() => {\n",
        "      log.info(first(1))\n",
        "    }}\n",
        "  >\n",
        "    a <!-- c -->\n",
        "    b\n",
        "  </p>\n",
        "  <pre>\n",
        "    @{whole}\n",
        "    @if (x) {\n",
        "      <b>\n",
        "        c\n",
        "      </b>\n",
        "    }\n",
        "  </pre>\n",
        "}\n",
    );
    assert_same_lines!(dump(&with_crlf(src)), dump(src));
}
