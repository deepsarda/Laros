//! An `@{` left open in a quoted value "ends before the value's closing `"`, with its one error at the
//! `@{`, so the attributes after it are read" (Language specification → Markup → Attributes). So the
//! hole swallows neither the start tag nor what follows it, and an element that's never closed is an
//! error beside it.

use std::slice;

use laros_diagnostics::Code;

use super::left_open;
use crate::around::{assert_none, differs};
use crate::recovery::assert_the_first_is_shown;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at the first `@{` of `input`, which no `}` closes.
fn hole_left_open(input: &str) -> Diag {
    left_open(input, "@{", 0, "`}` where its code ends")
}

#[test]
fn the_closing_tag_on_its_line_closes_the_element() {
    let input = "<div>\n  <a href=\"/@{x\">y</a>\n  <b>z</b>\n</div>\n";
    assert_parse(
        "hole_in_a_value_before_its_closing_tag",
        Entry::Content,
        input,
        &[hole_left_open(input)],
    );
}

#[test]
fn the_closing_tag_on_a_later_line_closes_the_element() {
    let input = "<div>\n  <a href=\"/@{x\">y\n    <b>z</b>\n  </a>\n  <i>w</i>\n</div>\n";
    assert_parse(
        "hole_in_a_value_closed_on_a_later_line",
        Entry::Content,
        input,
        &[hole_left_open(input)],
    );
}

/// Two mistakes in one tag: with the hole closed, the `<a>` still has no `</a>`. Its line shows that
/// first.
#[test]
fn a_closing_tag_never_written_is_an_error_beside_the_holes() {
    for (name, input) in [
        (
            "hole_in_a_value_with_no_closing_tag",
            "<div>\n  <a href=\"/@{x\">y\n  <b>z</b>\n</div>\n",
        ),
        (
            "a_hole_left_open_before_the_values_quote",
            "<p>\n  <a href=\"/@{id\">home\n</p>\n<i>below</i>\n",
        ),
    ] {
        let never_closed = diag(
            Code::S082,
            at(input, "<a", 0),
            "<a",
            "<a> is never closed",
            "Close it with `</a>`.",
        );
        let closed = input.replace("\">", "}\">");
        assert_eq!(
            check(Entry::Content, &closed).diags,
            slice::from_ref(&never_closed)
        );
        let errors = [never_closed, hole_left_open(input)];
        assert_the_first_is_shown(name, Entry::Content, input, &errors);
    }
}

/// Code that ends with a finished value, for a hole.
const VALUES: [&str; 13] = [
    "b",
    "b.c",
    "f(b)",
    "f(\"b\")",
    "f(\"b\") + c",
    "xs[0]",
    "m[\"k\"]",
    "1",
    "true",
    "\"b\"",
    "b ?? \"c\"",
    "b == \"c\"",
    "if (b) \"c\" else \"d\"",
];

/// Elements with `§` for a quoted value that has a hole. What stands after it is read as usual: the
/// attributes, one with a hole of its own among them, the end of the tag, the text and the closing tag.
const PLACES: [(Entry, &str); 9] = [
    (Entry::Content, "<p class=§>x</p>\n<i>below</i>\n"),
    (
        Entry::Content,
        "<p class=§ id=\"c\" title=@{d} lang=\"@{e}\">x</p>\n<i>below</i>\n",
    ),
    (
        Entry::Content,
        "<p id=\"c\" class=§>it's \"x\" @{d}</p>\n<i>below</i>\n",
    ),
    (
        Entry::Content,
        "<p\n  class=§\n  id=\"c\"\n>\n  x\n</p>\n<i>below</i>\n",
    ),
    (Entry::Content, "<img src=§/>\n<i>below</i>\n"),
    (Entry::Content, "<img src=§ alt=\"a\" />\n<i>below</i>\n"),
    (
        Entry::Content,
        "<div><p class=§>x</p><b>y</b></div>\n<i>below</i>\n",
    ),
    (Entry::Body, "x = <p class=§>x</p>\ny = \"a\"\n"),
    (
        Entry::File,
        "component C(string b) {\n  if (b) {\n    <p class=§>x</p>\n  }\n}\nstring s = \"a\"\n",
    ),
];

#[test]
fn what_follows_a_value_whose_hole_is_left_open_reads_as_with_the_hole_closed() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for value in VALUES {
            for before in ["", "a ", "/", "@{a} "] {
                let left = format!("\"{before}@{{{value}\"");
                let closed = format!("\"{before}@{{{value}}}\"");
                wrong.extend(differs(place, &left, &closed, |start| {
                    let hole = start + "\"".len() + before.len();
                    Diag {
                        at: hole..hole + "@{".len(),
                        ..hole_left_open("@{")
                    }
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * VALUES.len() * 4);
}

#[test]
fn of_holes_left_open_in_two_attributes_the_first_is_shown() {
    let input = "<p class=\"a @{b\" id=\"@{c\" title=\"d\">x</p>\n<i>below</i>\n";
    assert_the_first_is_shown(
        "holes_left_open_in_two_values",
        Entry::Content,
        input,
        &[0, 1].map(|nth| left_open(input, "@{", nth, "`}` where its code ends")),
    );
}

/// "In a page's text there's no quote around the hole" (Compiler → 10. The front end → The lexers → How
/// one mode is built, "A failing case of the mode switch"), so the quote opens a string there.
#[test]
fn a_quote_behind_a_hole_left_open_in_text_opens_a_string() {
    let input = "<p>@{b\">Hi</p>\n<i>below</i>\n";
    let not_closed = diag(
        Code::S007,
        at(input, "\"", 0),
        "\"",
        "this string isn't closed before the end of its line",
        "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
    );
    assert_eq!(check(Entry::Content, input).diags, [not_closed]);
}
