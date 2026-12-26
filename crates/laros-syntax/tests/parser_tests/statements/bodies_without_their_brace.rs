//! The body of an `if`, a `for` or a `while` is a block in braces (Language specification →
//! Statements → Grammar, `Block`), which C and JavaScript let a single statement stand in for. A
//! missing `{` is one error behind the header, where it goes, and the statement there is still the body,
//! so the lines below it stay. "The quick fix writes them where the block is the rest of the line"
//! (Statements of other languages).

use laros_diagnostics::messages::S022;

use super::{no_braces, no_braces_around};
use crate::{Diag, Entry, assert_parse, at, diag};

#[test]
fn a_statement_in_the_blocks_place_is_the_body_and_the_next_line_is_not() {
    for (name, input, word) in [
        ("body_on_the_line_below", "if (a)\n  b()\nc()\n", "if"),
        (
            "loops_body_on_the_line_below",
            "while (a)\n  b()\nc()\n",
            "while",
        ),
    ] {
        let expected = [no_braces(input, "(a)", word)];
        assert_parse(name, Entry::Body, input, &expected);
    }
    let input = "if (a) b()\nc()\n";
    assert_parse(
        "body_on_the_headers_line",
        Entry::Body,
        input,
        &[no_braces_around(input, "(a)", "if", "b()")],
    );
    let input = "component C(boolean x) {\n  if (x) <b>1</b>\n  <p>a</p>\n}\n";
    assert_parse(
        "tag_in_a_components_ifs_place",
        Entry::File,
        input,
        &[no_braces_around(input, "if (x)", "if", "<b>1</b>")],
    );
}

/// "Indentation … shows what a person meant" (Compiler → 10. The front end → The parser →
/// Recovery, item 4): a line that stands no deeper than the header is the next statement.
#[test]
fn a_line_no_deeper_than_its_header_is_not_the_body() {
    let input = "if (a)\nb()\nc()\n";
    assert_parse(
        "header_with_no_body_above_a_call",
        Entry::Body,
        input,
        &[no_braces(input, "if (a)", "if")],
    );
}

#[test]
fn an_else_with_no_block_before_it_is_still_its_ifs() {
    let input = "if (a)\n  else { c() }\nend()\n";
    assert_parse(
        "else_with_no_block_before_it",
        Entry::Body,
        input,
        &[no_braces(input, "if (a)", "if")],
    );
}

/// A timer's body is a block too (Statements → Grammar, `TimerExpr`).
#[test]
fn a_statement_in_a_timers_blocks_place_is_its_body() {
    let input = "after(5s) a()\nc()\n";
    assert_parse(
        "timers_body_on_its_line",
        Entry::Body,
        input,
        &[no_braces_around(input, "after(5s)", "after", "a()")],
    );
}

/// The error at the `nth` `}`, which is left over.
fn closes_nothing(input: &str, nth: usize) -> Diag {
    diag(
        S022 {
            close: "}",
            open: "{",
        },
        at(input, "}", nth),
        "}",
    )
}

/// "A closing bracket that the text around it can't use is one error of its own" (Compiler → 10.
/// The front end → The parser → Recovery, item 2).
#[test]
fn a_block_that_lost_its_opening_brace_leaves_its_closing_one_over() {
    for (name, entry, input, header, word, nth) in [
        (
            "block_without_its_opening_brace",
            Entry::Body,
            "if (a)\n  g()\n}\nb()\n",
            "if (a)",
            "if",
            0,
        ),
        (
            "else_without_its_opening_brace",
            Entry::Body,
            "if (a) { g() } else\n  h()\n}\nb()\n",
            "else",
            "else",
            1,
        ),
        // The one left over closes the function, so its own `}` closes nothing.
        (
            "else_without_its_opening_brace_in_a_function",
            Entry::File,
            "function void f(boolean a) {\n  if (a) { g() } else h() }\n  b()\n}\n",
            "else",
            "else",
            2,
        ),
    ] {
        assert_parse(
            name,
            entry,
            input,
            &[no_braces(input, header, word), closes_nothing(input, nth)],
        );
    }
}

/// On one line, the `{` that's missing is the error that's shown, and the `}` left over is found too.
#[test]
fn a_block_that_lost_its_opening_brace_on_one_line_shows_the_brace_that_is_missing() {
    for (name, input, header, word, nth) in [
        (
            "block_without_its_opening_brace_on_one_line",
            "if (a) g(); h() }\nb()\n",
            "if (a)",
            "if",
            0,
        ),
        (
            "else_without_its_opening_brace_on_one_line",
            "if (a) { g() } else h() }\nb()\n",
            "else",
            "else",
            1,
        ),
    ] {
        let found = [no_braces(input, header, word), closes_nothing(input, nth)];
        let checked = assert_parse(name, Entry::Body, input, &found[..1]);
        assert_eq!(checked.found, found, "{input:?}");
    }
}

/// An `else` ends a `return` that gives nothing, as a line's end does.
#[test]
fn a_return_before_an_else_with_no_braces_is_one_error_and_the_branches_stay() {
    for (name, input) in [
        (
            "return_and_else_on_one_line",
            "if (a) return else b()\nc()\n",
        ),
        (
            "return_with_a_value_and_else_on_one_line",
            "if (a) return 1 else return 2\nc()\n",
        ),
    ] {
        let expected = [no_braces(input, "if (a)", "if")];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}
