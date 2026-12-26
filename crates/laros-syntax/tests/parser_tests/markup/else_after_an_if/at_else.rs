//! `@else` in markup: "after an `@if`'s `}` it has a safe fix that drops the `@` (`laros fix`), and
//! is read as `else`, so nothing after it breaks. Anywhere else there's nothing for it to
//! continue." `\@else` writes the text, and in a quoted attribute value `@else` is text already.

use laros_diagnostics::{messages::S075, words::Place};
use laros_syntax::SyntaxKind;

use super::if_without_parentheses;
use crate::markup::no_braces_around;
use crate::recovery::assert_the_first_is_shown;
use crate::{Checked, Diag, Entry, assert_parse, at, check, diag, of_word};

/// The error at the first `written` of `input`, an `@else` or `@else if` straight after an `@if`'s block.
fn at_else_after_the_block(input: &str, written: &str) -> Diag {
    of_word(written, Place::MarkupWord, at(input, written, 0))
}

/// Each node and token of a tree but its `@`s: how deep it stands, its kind and, for a token,
/// its text.
fn outline_without_ats(checked: &Checked) -> Vec<(usize, SyntaxKind, String)> {
    let mut outline = Vec::new();
    for element in checked.root().descendants_with_tokens() {
        let depth = element.parent().map_or(0, |p| p.ancestors().count());
        let text = element
            .as_token()
            .map_or_else(String::new, |token| token.text().to_owned());
        if element.kind() != SyntaxKind::AT {
            outline.push((depth, element.kind(), text));
        }
    }
    outline
}

#[test]
fn an_at_else_after_the_block_is_one_error_and_continues_the_if() {
    let input = "<div>@if (a) { <b>1</b> } @else { <b>2</b> }</div>";
    assert_parse(
        "markup_at_else_after_an_if",
        Entry::Content,
        input,
        &[at_else_after_the_block(input, "@else")],
    );
}

#[test]
fn each_at_else_of_a_chain_is_one_error_and_the_chain_is_the_one_else_gives() {
    let input = concat!(
        "<div>\n",
        "  @if (a) { <b>1</b> }\n",
        "  @else if (b) { <b>2</b> }\n",
        "  <!-- c -->\n",
        "  @else { <b>3</b> }\n",
        "</div>\n",
    );
    let checked = assert_parse(
        "markup_at_else_if_chain",
        Entry::Content,
        input,
        &[
            at_else_after_the_block(input, "@else if"),
            of_word("@else", Place::MarkupWord, at(input, "@else", 1)),
        ],
    );

    let fixed = check(Entry::Content, &input.replace("@else", "else"));
    assert_eq!(fixed.diags, []);
    assert_eq!(outline_without_ats(&checked), outline_without_ats(&fixed));
}

/// Two mistakes on one line: it shows the first.
#[test]
fn an_at_else_without_its_braces_shows_the_at_and_the_element_after_it_is_its_block() {
    let input = "<div>@if (a) { <b>1</b> } @else <p>No</p></div>";
    assert_the_first_is_shown(
        "markup_at_else_without_its_braces",
        Entry::Content,
        input,
        &[
            at_else_after_the_block(input, "@else"),
            no_braces_around(input, "@else", "else", "<p>No</p>"),
        ],
    );
}

#[test]
fn an_at_else_if_without_parentheses_shows_the_at_and_its_block_still_parses() {
    let input = "<div>@if (a) { <b>1</b> } @else if b { <b>2</b> }</div>";
    assert_the_first_is_shown(
        "markup_at_else_if_without_parentheses",
        Entry::Content,
        input,
        &[
            at_else_after_the_block(input, "@else if"),
            if_without_parentheses(input, "b"),
        ],
    );
}

/// The `nth` `@else` of `input`, with no `@if`'s block before it.
fn stray_at_else(input: &str, nth: usize) -> Diag {
    diag(S075::WithAnAtSign {}, at(input, "@else", nth), "@else")
}

/// After text it's the same error: `control_flow::an_at_else_after_text_has_no_if_to_continue`.
#[test]
fn an_at_else_with_no_if_before_it_is_one_error_with_its_block() {
    let input = "<p>@else { x }</p>";
    assert_parse(
        "markup_at_else_with_no_if_before_it",
        Entry::Content,
        input,
        &[stray_at_else(input, 0)],
    );
}

/// Without a block of its own there's nothing to read as code, so what follows is content.
#[test]
fn a_stray_at_else_with_no_block_is_one_error_and_what_follows_is_content() {
    for (name, input) in [
        ("markup_stray_at_else_if", "<p>hi @else if (b) { y }</p>"),
        (
            "markup_stray_at_else_then_an_element",
            "<p>hi @else <b>x</b></p>",
        ),
    ] {
        assert_parse(name, Entry::Content, input, &[stray_at_else(input, 0)]);
    }
}

#[test]
fn a_stray_at_else_keeps_its_block_between_text_and_inside_another() {
    let pre = "<pre>\n  a @else { <b>@{x}</b> } b\n</pre>";
    assert_parse(
        "markup_stray_at_else_in_a_pre",
        Entry::Content,
        pre,
        &[stray_at_else(pre, 0)],
    );
    let nested = "<p>@else {\n  <i>@else { x }</i>\n}</p>";
    assert_parse(
        "markup_stray_at_else_inside_another",
        Entry::Content,
        nested,
        &[stray_at_else(nested, 0), stray_at_else(nested, 1)],
    );
}

#[test]
fn an_else_behind_an_escaped_at_sign_is_text_right_after_the_block_too() {
    let checked = assert_parse(
        "markup_escaped_at_else",
        Entry::Content,
        "<p>@if (a) {} \\@else \\{ x \\} \\@else</p>",
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 0);
}

#[test]
fn an_at_else_in_a_quoted_attribute_value_is_text() {
    assert_parse(
        "at_else_in_a_quoted_attribute",
        Entry::Content,
        "<p title=\"@if (a) {} @else { @else if (b) {\">x</p>",
        &[],
    );
}
