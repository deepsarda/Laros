//! `@if`, `@for`, `@match` and `@catch` in markup, and the headers they need. An `else` continues
//! the `@if` before it across whitespace and comments, never across text or markup (Language
//! specification → Markup → Modes → Back to code with @). Its own cases are in
//! `else_after_an_if`, and those of an `@for` with no parentheses in `headers_without_their_parentheses`.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S066, S075},
};

use super::else_after_an_if::if_without_parentheses;
use super::{no_braces, no_braces_around, without_parentheses};
use crate::recovery::behind_the_token_before;
use crate::{Diag, Entry, assert_parse, at, check, diag};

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

/// "A block always has its braces, even around a single line" (Language specification → Statements →
/// Statements of other languages). An element is the block, and what stands behind it is text, which would be
/// an error in code: an apostrophe, a quote, a `/*`, a `(`.
#[test]
fn an_element_in_the_place_of_a_block_is_one_error_and_the_text_behind_it_stays_text() {
    for (header, word) in [
        ("@if (a)", "@if"),
        ("@for (T t of ts; key t.id)", "@for"),
        ("@if (a) { x } else", "else"),
        ("@if (a) { x } else if (c)", "if"),
    ] {
        for (behind, has_fix) in [
            ("", true),
            ("\n  it's \"text", true),
            (" it's \"text", false),
            (" (you) - 1", false),
            (" <i>c</i>", false),
        ] {
            let input = format!("<p>{header} <b>x</b>{behind}</p>\n<i>z</i>\n");
            let expected = if has_fix {
                no_braces_around(&input, header, word, "<b>x</b>")
            } else {
                no_braces(&input, header, word)
            };
            let checked = check(Entry::Content, &input);
            assert_eq!(checked.diags, [expected], "{input:?}");
        }
        let input = format!("<p>{header} it's \"text /* (</p>\n<i>z</i>\n");
        let checked = check(Entry::Content, &input);
        assert_eq!(
            checked.diags,
            [no_braces(&input, header, word)],
            "{input:?}"
        );
    }
}

/// The `{` alone is forgotten: the `}` below is the block's, and so are the elements above it.
#[test]
fn a_for_that_lacks_only_its_opening_brace_is_one_error_and_keeps_its_block() {
    let input = concat!(
        "component C(List<T> ts) {\n",
        "  <dl>\n",
        "    @for (T t of ts; key t.id)\n",
        "      <dt>@{t.name}</dt>\n",
        "      <dd>@{t.text}</dd>\n",
        "    }\n",
        "    <i>z</i>\n",
        "  </dl>\n",
        "}\n",
    );
    assert_parse(
        "markup_for_that_lacks_only_its_opening_brace",
        Entry::File,
        input,
        &[no_braces(input, "@for (T t of ts; key t.id)", "@for")],
    );
}
