//! An `else` in markup that doesn't stand straight after an `@if`'s block is text, braces and
//! all, and so is every other word after the block. That text is read by markup's rules from the
//! `}` on, never by code's, so a quote or a `//` in it is no error.

use laros_syntax::SyntaxKind;

use super::unmark;
use crate::markup::bare;
use crate::{Checked, Entry, assert_parse, check};

/// Asserts that `input` is content with no error and no `else` branch, and its whole tree.
fn assert_no_else_branch(name: &str, input: &str) -> Checked {
    let checked = assert_parse(name, Entry::Content, input, &[]);
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 0);
    checked
}

#[test]
fn an_else_after_a_word_is_text() {
    assert_no_else_branch(
        "markup_or_else_after_an_if",
        "<p>@if (a) { <b>1</b> } or else</p>",
    );
}

/// The braces after such an `else` are the page's own, which it shows where they're written `\{` and
/// `\}` (Markup → Text, rule 1).
#[test]
fn an_else_with_braces_after_a_word_is_text() {
    assert_no_else_branch(
        "markup_else_with_braces_after_text",
        "<p>@if (a) {} or else \\{ x \\} else if (b) \\{ y \\}</p>",
    );
}

#[test]
fn an_else_after_an_element_is_text() {
    assert_no_else_branch(
        "markup_else_after_an_element",
        "<p>@if (a) {}<i>x</i> else \\{ y \\}</p>",
    );
}

#[test]
fn an_else_after_an_inserted_value_is_text() {
    assert_no_else_branch(
        "markup_else_after_an_insertion",
        "<p>@if (a) {} @{b} else \\{ y \\}</p>",
    );
}

/// The way the spec gives to show the word right after a block.
#[test]
fn an_inserted_else_right_after_the_block_shows_the_word() {
    assert_no_else_branch(
        "markup_else_shown_by_an_insertion",
        "<p>@if (a) {} @{\"else\"} \\{ x \\}</p>",
    );
}

#[test]
fn a_longer_word_that_starts_with_else_is_text() {
    assert_no_else_branch(
        "markup_longer_words_after_an_if",
        "<p>@if (a) {} elsewhere @if (a) {} else2 @if (a) {} else_x @if (a) {} Else</p>",
    );
}

#[test]
fn an_else_with_no_if_before_it_is_text() {
    assert_no_else_branch(
        "markup_else_with_no_if_before_it",
        "<p>else \\{ x \\} else if (b) \\{ y \\}</p>",
    );
}

#[test]
fn an_else_after_a_fors_block_is_text() {
    assert_no_else_branch(
        "markup_else_after_a_for",
        "<ul>@for (T x of xs; key x.id) {} else \\{ y \\}</ul>",
    );
}

/// Each text here would be an error, or run on past its place, if code's rules read it: a quote
/// that never closes, the comments of other languages, characters no code token starts with, and
/// a number that runs into a name.
#[test]
fn text_after_the_block_that_would_be_no_code_is_text() {
    let checked = assert_no_else_branch(
        "markup_text_after_an_if_that_is_no_code",
        concat!(
            "<p>@if (a) {} don't @if (a) {} \" @if (a) {} // @if (a) {} /* ",
            "@if (a) {} ` @if (a) {} \\ @if (a) {} # @if (a) {} 1x</p>",
        ),
    );
    assert_eq!(checked.count(SyntaxKind::MARKUP_IF), 8);
}

#[test]
fn text_with_no_space_after_the_blocks_brace_is_text_from_the_brace_on() {
    assert_no_else_branch(
        "markup_text_right_after_an_ifs_brace",
        "<p>@if (a) {}don't say \"no\n// or 0x or this: `</p>",
    );
}

/// Without their `\` they're a mistake, one for the whole chain: with an `@if` in its place, each `else`
/// in it would go on.
#[test]
fn bare_braces_after_such_an_else_are_one_error() {
    for (marked, writes) in [
        (
            "<p>@if (a) {} or else «{ x }» else if (b) { y }</p>",
            "@{x}",
        ),
        ("<p>@if (a) {}<i>x</i> else «{ y }»</p>", "@{y}"),
        ("<p>@if (a) {} @{b} else «{ y }»</p>", "@{y}"),
        ("<p>@if (a) {} @{\"else\"} «{ x }»</p>", "@{x}"),
        ("<p>@if (a) {} esle «{ x }»</p>", "@{x}"),
        ("<p>else «{ x }» else if (b) { y }</p>", "@{x}"),
        (
            "<ul>@for (T x of xs; key x.id) {} else «{ y }»</ul>",
            "@{y}",
        ),
    ] {
        let (input, marks) = unmark(marked);
        let expected = bare(&input, marks[0].clone()).not_safe(writes);
        let checked = check(Entry::Content, &input);
        assert_eq!(checked.diags, [expected], "{input}");
        assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 0, "{input}");
    }
}
