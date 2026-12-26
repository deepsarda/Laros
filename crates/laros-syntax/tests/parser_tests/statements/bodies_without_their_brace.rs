//! The body of an `if`, a `for` or a `while` is a block in braces (Language specification →
//! Statements → Grammar, `Block`), which C and JavaScript let a single statement stand in for. A
//! missing `{` is one error behind the header, where it goes, and the statement there is still the body,
//! so the lines below it stay. "The quick fix writes them where the block is the rest of the line"
//! (Statements of other languages).

use laros_diagnostics::messages::S022;

use super::{no_braces, no_braces_around};
use crate::{Entry, assert_errors, assert_parse, assert_tree, at, diag};

#[test]
fn a_statement_in_the_blocks_place_is_the_body_and_the_next_line_is_not() {
    for (input, word) in [
        ("if (a)\n  b()\nc()\n", "if"),
        ("while (a)\n  b()\nc()\n", "while"),
    ] {
        let expected = [no_braces(input, "(a)", word)];
        assert_errors(Entry::Body, input, &expected);
    }
    let input = "if (a) b()\nc()\n";
    assert_errors(
        Entry::Body,
        input,
        &[no_braces_around(input, "(a)", "if", "b()")],
    );
    let input = "component C(boolean x) {\n  if (x) <b>1</b>\n  <p>a</p>\n}\n";
    assert_errors(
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
    assert_errors(Entry::Body, input, &[no_braces(input, "if (a)", "if")]);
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
    assert_errors(
        Entry::Body,
        input,
        &[no_braces_around(input, "after(5s)", "after", "a()")],
    );
}

/// The `}` closes the block whose `{` is missing (Compiler → 10. The front end → The parser → Recovery,
/// item 4), so it isn't one too many, and the lines below it stay in the function.
#[test]
fn a_block_that_lost_only_its_opening_brace_is_one_error() {
    for (entry, input, header, word) in [
        (Entry::Body, "if (a)\n  g()\n}\nb()\n", "if (a)", "if"),
        (
            Entry::Body,
            "if (a) { g() } else\n  h()\n}\nb()\n",
            "else",
            "else",
        ),
        (
            Entry::File,
            "function void f(boolean a) {\n  if (a) { g() } else h() }\n  b()\n}\n",
            "else",
            "else",
        ),
        (
            Entry::Body,
            "if (a) { g() } else h() }\nb()\n",
            "else",
            "else",
        ),
    ] {
        let expected = [no_braces(input, header, word)];
        let checked = assert_errors(entry, input, &expected);
        assert_eq!(checked.found, expected, "{input:?}");
    }
}

/// The `;` ends the block, as in C, so the `}` behind the next statement is left over. On one line, the `{`
/// that's missing is the error that's shown, and the `}` is found too.
#[test]
fn a_semicolon_ends_a_block_without_braces_so_a_brace_behind_the_next_statement_closes_nothing() {
    let input = "if (a) g(); h() }\nb()\n";
    let found = [
        no_braces(input, "if (a)", "if"),
        diag(
            S022 {
                close: "}",
                open: "{",
            },
            at(input, "}", 0),
            "}",
        )
        .with_its_edit(Entry::Body, input),
    ];
    let checked = assert_errors(Entry::Body, input, &found[..1]);
    assert_eq!(checked.found, found);
}

/// An `else` ends a `return` that gives nothing, as a line's end does.
#[test]
fn a_return_before_an_else_with_no_braces_is_one_error_and_the_branches_stay() {
    for input in [
        "if (a) return else b()\nc()\n",
        "if (a) return 1 else return 2\nc()\n",
    ] {
        let expected = [no_braces(input, "if (a)", "if")];
        let checked = assert_errors(Entry::Body, input, &expected);
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_bodies_without_their_brace() {
    assert_tree(
        "block_without_its_opening_brace",
        Entry::Body,
        "if (a)\n  g()\n}\nb()\n",
    );
}
