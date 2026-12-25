//! What a page shows for `\@`, `\{` and `\}`: "a `\` in front of an `@`, a `{` or a `}` writes the sign itself,
//! in text and in a quoted attribute value. Any other `\` is text" (Language specification → Markup →
//! Modes → Back to code with @, rule 8).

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
fn an_escape_shows_without_its_backslash_in_one_text_with_the_words_beside_it() {
    for inside in [
        "«\\{→{»",
        "«\\}→}»",
        "«\\{name\\}→{name}»",
        "«a \\{ b \\} c→a { b } c»",
        "«\\{\\{ name \\}\\}→{{ name }}»",
        "«@\\{name\\}→@{name}»",
        "«@@\\{name\\}→@@{name}»",
        "«\\@{name}→@{name}»",
        "«\\@\\{name\\}→@{name}»",
        "«a \\@{ b, c } d→a @{ b, c } d»",
        "«\\@if (a) \\{ b \\}→@if (a) { b }»",
        "«me\\@b.com→me@b.com»",
        "«a@@b»",
        "«C:\\{user\\}→C:{user}»",
        // Two `\` in front of a sign write one.
        "«\\\\\\{→\\{»",
        "«\\\\\\@{name}→\\@{name}»",
        "«C:\\\\→C:\\»@{x}«\\dir»",
        "«\\\\→\\»@{x}«@→@»@{x}",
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
    for inside in [
        "«\\»",
        "«a \\ b»",
        "«\\n»",
        "«C:\\dir\\file»",
        "«\\\\»",
        "«\\\\server\\a»",
        "«a\\»<b>«c»</b>",
        "«\\\\»<b>«c»</b>",
    ] {
        assert_shows(inside);
    }
}

#[test]
fn a_quoted_value_shows_its_escapes_as_the_page_does_and_any_other_brace_as_written() {
    for value in [
        "{ a: 1 }",
        "{0} {}",
        "C:\\dir",
        "\\\\server",
        "\\d{3}",
        "a@@b",
        "\\{a\\}→{a}",
        "\\{a}→{a}",
        "\\{→{",
        "\\p\\{L\\}+→\\p{L}+",
        "\\\\\\{→\\{",
        "$\\{a\\}→${a}",
        "\\@{a}→@{a}",
        "\\@{→@{",
        "a\\@b.com→a@b.com",
        "a\n  \\{ b\\}→a\n  { b}",
    ] {
        assert_texts(&format!("<p title=\"«{value}»\">«a»</p>"));
    }
}
