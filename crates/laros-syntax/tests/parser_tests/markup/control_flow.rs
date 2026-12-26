//! `@if`, `@for`, `@match` and `@catch` in markup, and the headers they need. An `else` continues
//! the `@if` before it across whitespace and comments, never across text or markup (Language
//! specification → Markup → Modes → Back to code with @). Its own cases are in
//! `else_after_an_if`, and those of an `@for` with no parentheses in `headers_without_their_parentheses`.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S066, S075},
};

use super::else_after_an_if::if_without_parentheses;
use super::without_parentheses;
use crate::recovery::behind_the_token_before;
use crate::{Diag, Entry, assert_parse, at, diag};

#[test]
fn a_comment_between_if_and_else_keeps_them_one_markup_if() {
    let input = concat!(
        "component C(boolean a) {\n",
        "  <div>\n",
        "    @if (a) {\n",
        "      <p>1</p>\n",
        "    }\n",
        "    <!-- fallback -->\n",
        "    else {\n",
        "      <p>2</p>\n",
        "    }\n",
        "  </div>\n",
        "}\n",
    );
    assert_parse("markup_if_else_across_comment", Entry::File, input, &[]);
}

#[test]
fn a_lone_if_followed_by_whitespace_a_comment_and_markup_leaves_the_markup_a_sibling() {
    let input = concat!(
        "component C(boolean a) {\n",
        "  <div>\n",
        "    @if (a) { <p>1</p> }  <!-- c -->  <span>x</span>\n",
        "  </div>\n",
        "}\n",
    );
    assert_parse("markup_lone_if_then_sibling", Entry::File, input, &[]);
}

#[test]
fn an_else_if_chain_nests_a_markup_if_in_each_else_branch() {
    let input = concat!(
        "component C(boolean a, boolean b) {\n",
        "  <div>\n",
        "    @if (a) { <p>1</p> } else if (b) { <p>2</p> } else { <p>3</p> }\n",
        "  </div>\n",
        "}\n",
    );
    assert_parse("markup_else_if_chain", Entry::File, input, &[]);
}

#[test]
fn an_at_else_after_text_has_no_if_to_continue() {
    let input = concat!(
        "component C(boolean a) {\n",
        "  <div>\n",
        "    @if (a) { <p>1</p> } text @else { <p>3</p> }\n",
        "  </div>\n",
        "}\n",
    );
    assert_parse(
        "markup_else_after_text",
        Entry::File,
        input,
        &[diag(S075::WithAnAtSign {}, at(input, "@else", 0), "@else")],
    );
}

#[test]
fn an_if_with_no_condition_is_one_missing_value() {
    let input = "<div>@if () { <p>a</p> }</div>";
    assert_parse(
        "markup_if_without_condition",
        Entry::Content,
        input,
        &[diag(
            S066 { word: "@if" },
            behind_the_token_before(input, ")", 0),
            "",
        )],
    );
}

#[test]
fn an_else_if_with_no_condition_is_one_missing_value() {
    // The `if` after `else` takes no `@`, so neither does the fix.
    let input = "<div>@if (a) { <p>a</p> } else if () { <p>b</p> }</div>";
    assert_parse(
        "markup_else_if_without_condition",
        Entry::Content,
        input,
        &[diag(
            S066 { word: "if" },
            behind_the_token_before(input, ")", 1),
            "",
        )],
    );
}

#[test]
fn an_if_without_parentheses_is_one_error_that_adds_them() {
    // Compiler → 10. The front end → The parser → Where the grammar alone can't choose: `@if x {` is one
    // error, parsed as an @if missing its parentheses.
    let input = "<p>@if x { a }</p>";
    assert_parse(
        "markup_if_without_parentheses",
        Entry::Content,
        input,
        &[without_parentheses(input, "@if", "x")],
    );
}

#[test]
fn at_signs_that_start_no_construct_are_text() {
    let input = "<p>deep@example.com bob@match.com \\@if (x) \\@\\{ me\\@example.com a@@b</p>";
    assert_parse("markup_at_signs_as_text", Entry::Content, input, &[]);
}

/// Behind the `else` you're in code already, so it's the error that an `if` has there.
#[test]
fn an_else_if_without_parentheses_is_one_error_over_its_condition() {
    let input = "<div>@if (a) { <p>a</p> } else if y { <p>b</p> }</div>";
    assert_parse(
        "markup_else_if_without_parentheses",
        Entry::Content,
        input,
        &[if_without_parentheses(input, "y")],
    );
}

#[test]
fn a_match_without_parentheses_is_one_error() {
    let input = "<div>@match x { _ => <p>a</p> }</div>";
    assert_parse(
        "markup_match_without_parentheses",
        Entry::Content,
        input,
        &[without_parentheses(input, "@match", "x")],
    );
}

/// An `if` behind an `else` is code's own, so what stands in the place of its `{` is the error.
#[test]
fn an_else_if_with_no_block_before_a_javascript_comment_is_one_error_at_the_comment() {
    let input = "component C(boolean a) {\n  <p>@if (a) { x } else if (a) /* b</p>\n}\n";
    assert_parse(
        "markup_else_if_without_block_before_a_slash_star",
        Entry::File,
        input,
        &[block_missing(input, "/*")],
    );
}

/// The error at the first `found` of `input`, which stands where a block's `{` should.
fn block_missing(input: &str, found: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with(["{"]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::AddHere.with([NoteId::Quoted.with(["{"])]),
        },
        at(input, found, 0),
        found,
    )
}
