//! What a page shows for `\{` and `\}`: "for a brace that's meant to be seen, write `\{` or `\}`. Any other
//! `\` is text", and "in a quoted attribute value braces and `\` are text" (Language specification →
//! Markup → Text, rule 1).

use crate::text_in_pre_and_textarea::{assert_texts, assert_texts_inside};

/// Asserts what `inside` shows in an element, in a component, in the braces of an `@if`, and where every
/// space is kept.
#[track_caller]
fn assert_shows(inside: &str) {
    assert_texts(&format!("<p>{inside}</p>"));
    assert_texts(&format!("<Card>{inside}</Card>"));
    assert_texts(&format!("<div>@if (x) {{ <b>{inside}</b> }}</div>"));
    assert_texts_inside(inside);
}

#[test]
fn an_escaped_brace_shows_without_its_backslash_in_one_text_with_the_words_beside_it() {
    for inside in [
        "«\\{→{»",
        "«\\}→}»",
        "«\\{name\\}→{name}»",
        "«a \\{ b \\} c→a { b } c»",
        "«\\{\\{ name \\}\\}→{{ name }}»",
        "«@@\\{name\\}→@{name}»",
        "«@\\{name\\}→@{name}»",
        "«C:\\{user\\}→C:{user}»",
        "«\\\\{→\\{»",
        "«\\{→{»@{x}«\\}→}»",
        "«\\{ →{ »<b>«a»</b>« \\}→ }»",
        // A comment in the text is no part of it.
        "«\\{<!-- { -->a\\}→{a}»",
    ] {
        assert_shows(inside);
    }
}

#[test]
fn any_other_backslash_shows_as_written() {
    for inside in ["«\\»", "«a \\ b»", "«\\n»", "«C:\\dir\\file»", "«\\\\»"] {
        assert_shows(inside);
    }
}

#[test]
fn a_quoted_value_keeps_its_braces_and_backslashes() {
    for value in [
        "\\{a\\}",
        "{ a: 1 }",
        "{a} {b}",
        "\\{",
        "C:\\dir",
        "\\d{3}",
        "@@{a}→@{a}",
        "@@{→@{",
    ] {
        assert_texts(&format!("<p title=\"«{value}»\">«a»</p>"));
    }
}
