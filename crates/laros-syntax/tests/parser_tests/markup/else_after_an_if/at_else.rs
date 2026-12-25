//! `@else` in markup: "after an `@if`'s `}` it has a safe fix that drops the `@` (`laros fix`), and
//! is read as `else`, so nothing after it breaks. Anywhere else there's nothing for it to
//! continue." `\@else` writes the text, and in a quoted attribute value `@else` is text already.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Checked, Diag, Entry, assert_parse, at, check, diag};

/// The `nth` `@else` of `input`, straight after an `@if`'s block: one error at its `@`.
fn at_else_in_code(input: &str, nth: usize) -> Diag {
    let at_else = at(input, "@else", nth);
    diag(
        Code::S034,
        at_else.start..at_else.start + 1,
        "@",
        "@ only switches to code inside markup, and here you're in code already",
        "Write `else` without the `@`.",
    )
    .safe("")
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
fn an_at_else_after_the_block_is_one_error_at_its_at_and_continues_the_if() {
    let input = "<div>@if (a) { <b>1</b> } @else { <b>2</b> }</div>";
    assert_parse(
        "markup_at_else_after_an_if",
        Entry::Content,
        input,
        &[at_else_in_code(input, 0)],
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
        &[at_else_in_code(input, 0), at_else_in_code(input, 1)],
    );

    let fixed = check(Entry::Content, &input.replace("@else", "else"));
    assert_eq!(fixed.diags, []);
    assert_eq!(outline_without_ats(&checked), outline_without_ats(&fixed));
}

#[test]
fn an_at_else_without_its_braces_is_one_error_and_the_element_after_it_stands() {
    let input = "<div>@if (a) { <b>1</b> } @else <p>No</p></div>";
    assert_parse(
        "markup_at_else_without_its_braces",
        Entry::Content,
        input,
        &[diag(
            Code::S025,
            at(input, "@else", 0),
            "@else",
            "`@else <p>` looks like an @else without its braces",
            "Write `else { … }`. To show the text \"@else\", write `\\@else`.",
        )],
    );
}

#[test]
fn an_at_else_if_without_parentheses_is_one_error_and_its_block_still_parses() {
    let input = "<div>@if (a) { <b>1</b> } @else if b { <b>2</b> }</div>";
    assert_parse(
        "markup_at_else_if_without_parentheses",
        Entry::Content,
        input,
        &[diag(
            Code::S025,
            at(input, "@else", 0),
            "@else",
            "`@else if b {` looks like an @else if without the parentheses around its condition",
            "Write `else if (b) {`. To show the text \"@else\", write `\\@else`.",
        )],
    );
}

/// The `nth` `@if` of `input`, where code is already read: one error at its `@`.
fn at_if_in_code(input: &str, nth: usize) -> Diag {
    let at_if = at(input, "@if", nth);
    diag(
        Code::S034,
        at_if.start..at_if.start + 1,
        "@",
        "@ only switches to code inside markup, and here you're in code already",
        "Write `if` without the `@`.",
    )
    .safe("")
}

/// The `if` after an `else` takes no `@` either: one error at each `@`, and the chain reads on as
/// `else if`.
#[test]
fn an_at_if_after_the_else_is_an_error_at_its_own_at_and_reads_as_else_if() {
    let both = "<p>@if (a) { x } @else\n  @if (b) { y }</p>";
    assert_parse(
        "markup_at_else_then_at_if",
        Entry::Content,
        both,
        &[at_else_in_code(both, 0), at_if_in_code(both, 1)],
    );
    let one = "<p>@if (a) { x } else @if (b) { y }</p>";
    assert_parse(
        "markup_else_then_at_if",
        Entry::Content,
        one,
        &[at_if_in_code(one, 1)],
    );
}

/// Its missing parentheses are the one error, whose fix writes no `@` either.
#[test]
fn an_at_if_after_the_else_without_parentheses_is_one_error_at_the_else() {
    let input = "<p>@if (a) { x } else @if b { y }</p>";
    assert_parse(
        "markup_else_then_at_if_without_parentheses",
        Entry::Content,
        input,
        &[diag(
            Code::S025,
            at(input, "else", 0),
            "else",
            "`else @if b {` looks like an else if without the parentheses around its condition",
            "Write `else if (b) {`. To show the text \"else\", write `@{\"else\"}`.",
        )],
    );
}

/// The `nth` `@else` of `input`, with no `@if`'s block before it.
fn stray_at_else(input: &str, nth: usize) -> Diag {
    diag(
        Code::S026,
        at(input, "@else", nth),
        "@else",
        "this @else doesn't follow an @if block, so there's nothing for it to continue",
        "Write `else` after the closing } of an @if, with no text between them. To show the text \"@else\", write `\\@else`.",
    )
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
