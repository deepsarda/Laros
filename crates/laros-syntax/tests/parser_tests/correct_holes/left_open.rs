//! The same holes with only their `}` missing. In an ordinary text "the one error is at the `@{`, and what
//! follows the quote reads as usual" (Language specification → Lexical structure → Literals → Strings, rule
//! 5). With every other code in the hole, and every other text behind it, the text has at least one error,
//! and nothing of it is lost.

use laros_diagnostics::messages::S021;

use super::in_quoted_values::CONSTANTS;
use super::{VALUES, in_quoted_values, in_strings};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, check, diag};

/// The error at the `opener` that starts at `start`.
pub(crate) fn never_closed(start: usize, opener: &str) -> Diag {
    diag(S021::Value {}, start..start + opener.len(), opener).not_safe_over(start..start, "\\")
}

/// Texts with quotes around them, with `§` for a hole and what stands behind it, up to the quote or to another
/// value. Then what's written there, and what was meant.
const ORDINARY: [(Entry, &str, &str, &str); 11] = [
    (
        Entry::Body,
        "x = \"Hi §\"\ny = \"a\"\n",
        "@{name",
        "@{name}",
    ),
    (
        Entry::Body,
        "x = \"Hi §\"\ny = \"a\"\n",
        "@{name, welcome",
        "@{name}, welcome",
    ),
    (
        Entry::Body,
        "x = \"§\"\ny = \"a\"\n",
        "@{count items",
        "@{count} items",
    ),
    (
        Entry::Body,
        "f(\"Total: §\", 1)\ny = \"a\"\n",
        "@{format(total)",
        "@{format(total)}",
    ),
    (
        Entry::Body,
        "f(\"/users/§\")\ny = \"a\"\n",
        "@{user.id/edit",
        "@{user.id}/edit",
    ),
    // One more value on the line.
    (
        Entry::Body,
        "x = \"§\"\ny = \"a\"\n",
        "@{first @{last}",
        "@{first} @{last}",
    ),
    (
        Entry::Body,
        "x = \"@{first} §\"\ny = \"a\"\n",
        "@{last",
        "@{last}",
    ),
    (
        Entry::Content,
        "<p title=\"Hi §\">w</p>\n<i>below</i>\n",
        "@{name",
        "@{name}",
    ),
    (
        Entry::Content,
        "<p title=\"Hi §\" id=\"d\">w</p>\n<i>below</i>\n",
        "@{name, welcome",
        "@{name}, welcome",
    ),
    (
        Entry::Content,
        "<a href=\"/users/§\" class=\"@{kind}\">w</a>\n<i>below</i>\n",
        "@{user.id/edit",
        "@{user.id}/edit",
    ),
    // The last quote on the line ends the text around the hole.
    (
        Entry::Content,
        "<p title=\"§\">\n  w\n</p>\n<i>below</i>\n",
        "@{b ?? \"\"",
        "@{b ?? \"\"}",
    ),
];

#[test]
fn a_brace_forgotten_in_an_ordinary_text_with_quotes_is_one_error() {
    let wrong: Vec<_> = ORDINARY
        .into_iter()
        .filter_map(|(entry, text, written, meant)| {
            differs((entry, text), written, meant, |start| {
                never_closed(start, "@{")
            })
        })
        .collect();
    assert_none(&wrong, ORDINARY.len());
}

/// In a page's text there's no quote around the hole, so the closing tag ends it.
#[test]
fn a_brace_forgotten_in_an_ordinary_page_text_is_one_error() {
    let text = "<p>Hi §</p>\n<i>below</i>\n";
    let texts = [
        ("@{name", "@{name}"),
        ("@{name, welcome", "@{name}, welcome"),
        ("@{first @{last}", "@{first} @{last}"),
    ];
    let wrong: Vec<_> = texts
        .into_iter()
        .filter_map(|(written, meant)| {
            let input = text.replace('§', written);
            differs((Entry::Content, text), written, meant, |start| {
                never_closed(start, "@{").with_its_edit(Entry::Content, &input)
            })
        })
        .collect();
    assert_none(&wrong, texts.len());
}

/// Asserts that `input` has an error. [`check`] asserts that nothing of it is lost.
#[track_caller]
pub(crate) fn assert_an_error(entry: Entry, input: &str) {
    assert_ne!(check(entry, input).diags, [], "{input:?}");
}

#[test]
fn a_hole_in_a_quoted_value_with_only_its_brace_missing_has_an_error() {
    for behind in in_quoted_values::BEHIND {
        for constants in CONSTANTS {
            for value in VALUES {
                let input = format!("<p title=\"@{{{constants}{value}{behind}\n<i>below</i>\n");
                assert_an_error(Entry::Content, &input);
            }
        }
    }
}

#[test]
fn a_hole_in_a_string_with_only_its_brace_missing_has_an_error() {
    // The quotes of a `"""` string stand on another line than the hole.
    let on_one_line = in_strings::STRINGS
        .iter()
        .filter(|(open, _)| !open.contains('\n'));
    for (open, close) in on_one_line {
        for behind in in_strings::BEHIND {
            for value in VALUES {
                let input = format!("x = {open}@{{{value}{behind}{close}\ny = \"a\"\n");
                assert_an_error(Entry::Body, &input);
            }
        }
    }
}

/// The hole has its `}` here, and it's the third quote that is one too many.
#[test]
fn a_quote_too_many_in_a_closed_hole_is_an_error() {
    for (entry, input) in [
        (Entry::Body, "x = \"@{b ?? \"\"\"}\"\ny = \"a\"\n"),
        (Entry::Body, "x = \"k @{b == \"\"\"}\"\ny = \"a\"\n"),
        (
            Entry::Content,
            "<p title=\"@{b ?? \"\"\"}\">k</p>\n<i>below</i>\n",
        ),
    ] {
        assert_an_error(entry, input);
    }
}
