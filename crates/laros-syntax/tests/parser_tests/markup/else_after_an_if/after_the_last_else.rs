//! "The same goes for an `else` straight after the block of the chain's last `else`: it has
//! nothing to continue, and is an error too." The error is at that `else`, and a block after it
//! is still parsed as code, so nothing in it turns into text on the page and its own mistakes
//! are found.

use laros_diagnostics::{
    NoteId,
    messages::{S065, S075},
};
use laros_syntax::SyntaxKind;

use crate::recovery::behind_the_token_before;
use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, diag};

/// The error at `written`, the `nth` of `input`: the `else` or `@else` that has nothing to
/// continue.
fn nothing_to_continue(input: &str, written: &str, nth: usize) -> Diag {
    diag(S075::SecondInPageText {}, at(input, written, nth), written)
}

/// The same, with the quick fix that keeps the `else` and its `block` as text.
fn kept_as_text(input: &str, written: &str, nth: usize, block: &str) -> Diag {
    let start = at(input, written, nth).start;
    let end = start + input[start..].find(block).expect("the block") + block.len();
    let inside = &block[1..block.len() - 1];
    nothing_to_continue(input, written, nth)
        .not_safe_over(start..end, &format!("@{{\"else\"}} \\{{{inside}\\}}"))
}

#[test]
fn a_second_else_is_one_error_at_it() {
    for (input, nth, block) in [
        (
            "<div>@if (a) { <b>1</b> } else { <b>2</b> } else { <b>3</b> }</div>\n",
            1,
            "{ <b>3</b> }",
        ),
        ("<div>@if (a) {}else {}else {}</div>\n", 1, "{}"),
        (
            "<div>\n  @if (a) { x }\n  else { y }\n  <!-- c -->\n  else { z }\n</div>\n",
            1,
            "{ z }",
        ),
        (
            "<div>@if (a) { x } else if (b) { y } else { z } else { w }</div>\n",
            2,
            "{ w }",
        ),
    ] {
        let error = kept_as_text(input, "else", nth, block);
        assert_errors(Entry::Content, input, &[error]);
    }
}

/// An `else if` there is most likely code, so nothing is written for it.
#[test]
fn an_else_if_after_the_last_else_is_one_error_with_no_quick_fix() {
    let input = "<div>@if (a) { x } else { y } else if (b) { z }</div>\n";
    assert_errors(
        Entry::Content,
        input,
        &[nothing_to_continue(input, "else", 1)],
    );
}

/// The `@` is no mistake of its own: the whole `@else` is the one that goes.
#[test]
fn an_at_else_after_the_last_else_is_one_error_over_it() {
    let input = "<div>@if (a) { x } else { y } @else { z }</div>\n";
    assert_errors(
        Entry::Content,
        input,
        &[kept_as_text(input, "@else", 0, "{ z }")],
    );
}

/// "One without its braces" is an error, "never text on the page", and here it has nothing to
/// continue either, which is the one mistake reported.
#[test]
fn an_else_with_no_braces_after_the_last_one_is_one_error() {
    for input in [
        "<div>@if (a) { x } else { y } else</div>\n",
        "<div>@if (a) { x } else { y } else <b>z</b></div>\n",
    ] {
        assert_errors(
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
    assert_errors(
        Entry::Content,
        input,
        &[
            nothing_to_continue(input, "else", 1),
            diag(
                S065::Value {
                    sign: "+",
                    what: NoteId::MissingValue,
                },
                behind_the_token_before(input, ")", 1),
                "",
            )
            .not_safe_over(at(input, " +", 0), ""),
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

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_after_the_last_else() {
    assert_tree(
        "second_else_with_no_space",
        Entry::Content,
        "<div>@if (a) {}else {}else {}</div>\n",
    );
}
