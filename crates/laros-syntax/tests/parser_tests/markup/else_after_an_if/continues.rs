//! An `else` or `else if` straight after the `}` of an `@if`'s block continues it, with spaces,
//! line breaks and comments between them or with nothing. The parser is still in code there, so
//! what stands between is trivia, never text.

use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse};

#[test]
fn an_else_needs_no_space_before_it() {
    assert_parse(
        "markup_else_with_no_space_before_it",
        Entry::Content,
        "<p>@if (a) {}else if (b) {}else {}</p>",
        &[],
    );
}

#[test]
fn an_else_may_stand_on_the_next_line_or_after_an_empty_one() {
    let input = concat!(
        "<div>\n",
        "  @if (a) { <b>1</b> }\n",
        "  else if (b) { <b>2</b> }\n",
        "\n",
        "  else { <b>3</b> }\n",
        "</div>\n",
    );
    let checked = assert_parse(
        "markup_else_if_chain_on_the_next_lines",
        Entry::Content,
        input,
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 2);
}

/// Nothing in a comment switches to code, so the `@else {` in the first one is comment text.
#[test]
fn an_else_may_follow_a_comment() {
    assert_parse(
        "markup_else_if_chain_after_comments",
        Entry::Content,
        concat!(
            "<div>@if (a) { <b>1</b> } <!-- @else { --> else if (b) { <b>2</b> }",
            "<!-- c -->else { <b>3</b> }</div>",
        ),
        &[],
    );
}

#[test]
fn an_else_may_follow_a_line_break_of_two_characters() {
    assert_parse(
        "markup_else_after_a_crlf",
        Entry::Content,
        "<p>@if (a) {}\r\nelse {}</p>",
        &[],
    );
}

/// Inside the block you're in code, where the `if` there has an `else` of its own.
#[test]
fn an_else_inside_the_block_is_the_inner_ifs_and_one_after_it_the_at_ifs() {
    let checked = assert_parse(
        "markup_else_inside_and_after_a_block",
        Entry::Content,
        "<div>@if (a) { if (b) { <b>1</b> } else { <b>2</b> } } else { <b>3</b> }</div>",
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::IF_STMT), 1);
    assert_eq!(checked.count(SyntaxKind::MARKUP_IF), 1);
}

#[test]
fn an_else_after_two_ifs_in_a_row_continues_the_second() {
    let checked = assert_parse(
        "markup_else_after_the_second_of_two_ifs",
        Entry::Content,
        "<div>@if (a) { <b>1</b> } @if (b) { <b>2</b> } else { <b>3</b> }</div>",
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::MARKUP_IF), 2);
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 1);
}
