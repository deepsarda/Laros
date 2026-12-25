//! "The same goes for an `else` straight after the block of the chain's last `else`: it has
//! nothing to continue, and is an error too." The error is at that `else`, and a block after it
//! is still parsed as code, so nothing in it turns into text on the page and its own mistakes
//! are found.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::recovery::behind_the_token_before;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `written`, the `nth` of `input`: the `else` or `@else` that has nothing to
/// continue.
fn nothing_to_continue(input: &str, written: &str, nth: usize) -> Diag {
    diag(
        Code::S130,
        at(input, written, nth),
        written,
        "this else follows the last else of its @if, so there's nothing for it to continue",
        "Put its block before the last `else { … }`, or remove it. To show the text \"else\", write `@{\"else\"}`.",
    )
}

#[test]
fn a_second_else_is_one_error_at_it() {
    for (name, input) in [
        (
            "second_else_on_the_line",
            "<div>@if (a) { <b>1</b> } else { <b>2</b> } else { <b>3</b> }</div>\n",
        ),
        (
            "second_else_with_no_space",
            "<div>@if (a) {}else {}else {}</div>\n",
        ),
        (
            "second_else_after_a_comment_on_another_line",
            "<div>\n  @if (a) { x }\n  else { y }\n  <!-- c -->\n  else { z }\n</div>\n",
        ),
        (
            "second_else_before_an_if",
            "<div>@if (a) { x } else { y } else if (b) { z }</div>\n",
        ),
        (
            "second_else_after_an_else_if",
            "<div>@if (a) { x } else if (b) { y } else { z } else { w }</div>\n",
        ),
    ] {
        let nth = if input.contains("else if (b) { y }") {
            2
        } else {
            1
        };
        assert_parse(
            name,
            Entry::Content,
            input,
            &[nothing_to_continue(input, "else", nth)],
        );
    }
}

/// The `@` is no mistake of its own: the whole `@else` is the one that goes.
#[test]
fn an_at_else_after_the_last_else_is_one_error_over_it() {
    let input = "<div>@if (a) { x } else { y } @else { z }</div>\n";
    assert_parse(
        "at_else_after_the_last_else",
        Entry::Content,
        input,
        &[nothing_to_continue(input, "@else", 0)],
    );
}

#[test]
fn each_else_after_the_last_one_is_an_error() {
    let input = "<div>@if (a) { x } else { y } else { z }\n  else if (b) { w }</div>\n";
    assert_parse(
        "two_elses_after_the_last_one",
        Entry::Content,
        input,
        &[
            nothing_to_continue(input, "else", 1),
            nothing_to_continue(input, "else", 2),
        ],
    );
}

/// "One without its braces" is an error, "never text on the page", and here it has nothing to
/// continue either, which is the one mistake reported.
#[test]
fn an_else_with_no_braces_after_the_last_one_is_one_error() {
    for (name, input) in [
        (
            "second_else_with_nothing_after_it",
            "<div>@if (a) { x } else { y } else</div>\n",
        ),
        (
            "second_else_before_an_element",
            "<div>@if (a) { x } else { y } else <b>z</b></div>\n",
        ),
    ] {
        assert_parse(
            name,
            Entry::Content,
            input,
            &[nothing_to_continue(input, "else", 1)],
        );
    }
}

/// The block is code, checked as any other: a mistake in it is an error of its own.
#[test]
fn the_block_of_an_else_after_the_last_one_is_checked() {
    let input = "<div>@if (a) { x } else { y } else {\n  f(1 +)\n}</div>\n";
    assert_parse(
        "mistake_in_the_block_of_a_second_else",
        Entry::Content,
        input,
        &[
            nothing_to_continue(input, "else", 1),
            diag(
                Code::S065,
                behind_the_token_before(input, ")", 1),
                "",
                "a value is missing after `+`",
                "Write the value, or remove the `+`.",
            ),
        ],
    );
}

/// "Anywhere else in markup, `else` is text": after a word, an insertion or an element, and the
/// longer word. After another `@if`'s block it continues that one.
#[test]
fn an_else_with_anything_between_it_and_the_last_ones_block_is_clean() {
    for (name, input, elses) in [
        (
            "else_after_a_word_after_the_last_else",
            "<div>@if (a) { x } else { y } or else \\{ z \\}</div>\n",
            1,
        ),
        (
            "word_else_inserted_after_the_last_else",
            "<div>@if (a) { x } else { y } @{\"else\"} elsewhere</div>\n",
            1,
        ),
        (
            "longer_word_after_the_last_else",
            "<div>@if (a) { x } else { y } elsewhere</div>\n",
            1,
        ),
        (
            "else_of_another_if_after_the_last_else",
            "<div>@if (a) { x } else { y } @if (b) { z } else { w }</div>\n",
            2,
        ),
    ] {
        let checked = assert_parse(name, Entry::Content, input, &[]);
        assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), elses);
    }
}
