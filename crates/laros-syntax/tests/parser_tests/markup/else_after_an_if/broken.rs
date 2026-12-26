//! An `else` straight after an `@if`'s block that isn't finished is one error, right behind it, and
//! an element behind it is its block. Any other text there is content again. An `else` after a block or a header that's broken itself
//! still continues its `@if`, so the one error is the broken part's.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S066},
};
use laros_syntax::SyntaxKind;

use super::if_without_parentheses;
use crate::markup::{no_braces, no_braces_around, without_parentheses};
use crate::recovery::behind_the_token_before;
use crate::{Entry, assert_parse, at, diag};

/// The spec's own case: `@if (a) { … } else <p>No</p>`.
#[test]
fn an_element_after_an_else_with_no_braces_is_its_block() {
    let input = "<div>@if (a) { <b>1</b> } else <p>No</p></div>";
    assert_parse(
        "markup_else_then_an_element",
        Entry::Content,
        input,
        &[no_braces_around(input, "else", "else", "<p>No</p>")],
    );
}

#[test]
fn words_after_an_else_with_no_braces_are_text() {
    let input = "<p>@if (a) { <b>1</b> } else you can</p>";
    assert_parse(
        "markup_else_then_words",
        Entry::Content,
        input,
        &[no_braces(input, "else", "else")],
    );
}

#[test]
fn an_else_with_nothing_after_it_is_one_error() {
    let input = "<p>@if (a) { <b>1</b> } else</p>";
    assert_parse(
        "markup_else_then_the_end_tag",
        Entry::Content,
        input,
        &[no_braces(input, "else", "else")],
    );
}

/// The apostrophe and the quote would each be an error in code, and here they're text.
#[test]
fn words_after_an_else_that_would_be_no_code_are_no_second_error() {
    let input = "<p>@if (a) { <b>1</b> } else don't say \"no</p>";
    assert_parse(
        "markup_else_then_words_that_are_no_code",
        Entry::Content,
        input,
        &[no_braces(input, "else", "else")],
    );
}

#[test]
fn an_else_if_without_parentheses_is_one_error_and_the_chain_goes_on() {
    let input = "<div>@if (a) { <b>1</b> } else if b { <b>2</b> } else { <b>3</b> }</div>";
    let checked = assert_parse(
        "markup_else_if_without_parentheses_then_else",
        Entry::Content,
        input,
        &[if_without_parentheses(input, "b")],
    );
    assert_eq!(checked.count(SyntaxKind::MARKUP_IF), 2);
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 2);
}

/// The `else` stands at its `@if`'s own indentation, so the block above it ends there (Compiler →
/// 10. The front end → The parser → Recovery, rule 4), as it does in code.
#[test]
fn an_else_after_a_block_with_no_closing_brace_still_continues_the_if() {
    let input = concat!(
        "<div>\n",
        "  @if (a) {\n",
        "    <b>1</b>\n",
        "  else {\n",
        "    <b>2</b>\n",
        "  }\n",
        "</div>\n",
    );
    assert_parse(
        "markup_else_after_a_block_with_no_closing_brace",
        Entry::Content,
        input,
        &[diag(
            S021 {
                open: "{",
                close: NoteId::CloseBlock,
            },
            at(input, "{", 0),
            "{",
        )],
    );
}

#[test]
fn an_else_after_a_header_with_no_closing_parenthesis_continues_the_if() {
    let input = "<div>@if (a { <b>1</b> } else { <b>2</b> }</div>";
    assert_parse(
        "markup_else_after_a_header_with_no_closing_parenthesis",
        Entry::Content,
        input,
        &[diag(
            S020 {
                expected: NoteId::Quoted.with([")"]),
                found: NoteId::Quoted.with(["{"]),
                fix: NoteId::AddHere.with([NoteId::Quoted.with([")"])]),
            },
            behind_the_token_before(input, "{", 0),
            "",
        )],
    );
}

#[test]
fn an_else_after_a_header_with_no_parentheses_continues_the_if() {
    let input = "<div>@if x { <b>1</b> } else { <b>2</b> }</div>";
    assert_parse(
        "markup_else_after_a_header_with_no_parentheses",
        Entry::Content,
        input,
        &[without_parentheses(input, "@if", "x")],
    );
}

#[test]
fn an_else_after_a_header_with_no_condition_continues_the_if() {
    let input = "<div>@if () { <b>1</b> } else { <b>2</b> }</div>";
    assert_parse(
        "markup_else_after_a_header_with_no_condition",
        Entry::Content,
        input,
        &[diag(
            S066 { word: "@if" },
            behind_the_token_before(input, ")", 0),
            "",
        )],
    );
}
