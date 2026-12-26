//! A closer that closes nothing is one error at it (Language specification → How to read this
//! specification → Grammar notation; Compiler → 10. The front end → The parser → Recovery,
//! rule 2: brackets are never swallowed), and what stands around it parses as if it weren't
//! there.

use laros_diagnostics::{
    NoteId,
    messages::{S021, S022, S065, S144},
};

use super::{assert_the_first_is_shown, behind_the_token_before};
use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, behind, diag};

fn closes_nothing(entry: Entry, input: &str, nth: usize) -> Diag {
    diag(
        S022 {
            close: ")",
            open: "(",
        },
        at(input, ")", nth),
        ")",
    )
    .with_its_edit(entry, input)
}

macro_rules! stray_paren {
    ($($name:ident: $entry:ident, $input:literal, $nth:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(Entry::$entry, input, &[closes_nothing(Entry::$entry, input, $nth)]);
        }
    )*};
}

stray_paren! {
    a_stray_paren_where_a_value_goes_in_a_body: Body, "number a = ) number b = 2\n", 0;
    a_stray_paren_where_a_value_goes_in_a_file: File, "number a = ) number b = 2\n", 0;
    a_second_paren_after_a_call: Body, "f(a))\n", 1;
    a_stray_paren_on_a_files_first_line: File, ")\nnumber b = 2\n", 0;
}

/// The error at the `found` of `input` that closes an `open`, whose own closer is `close`.
fn wrong_kind(input: &str, open: &str, close: &str, found: &str, its_open: &str) -> Diag {
    diag(
        S144 {
            open,
            right: close,
            wrong: found,
            other: its_open,
        },
        at(input, found, 0),
        found,
    )
    .not_safe(close)
}

/// "One of the wrong kind closes the bracket it was typed for, when no bracket of its own kind is
/// open: `[1, 2)` is one error at the `)`, which closes the list." The next line reads on.
#[test]
fn a_closer_of_the_wrong_kind_is_one_error_and_closes_the_bracket() {
    for (input, expected) in [
        ("x = [1, 2)\ny = 3\n", ("[", "]", ")", "(")),
        ("f(1 }\ny = 3\n", ("(", ")", "}", "{")),
        ("x = { \"a\": 1 ]\ny = 3\n", ("{", "}", "]", "[")),
    ] {
        let (open, close, found, its_open) = expected;
        assert_errors(
            Entry::Body,
            input,
            &[wrong_kind(input, open, close, found, its_open)],
        );
    }
}

/// Where a bracket of its own kind is open further out, a closer is that one's, and the bracket
/// inside is the one that's never closed. One more closer behind it closes nothing.
#[test]
fn a_closer_of_a_bracket_further_out_closes_that_one() {
    let never_closed = |input: &str| {
        let message = S021::Bracket {
            open: "[",
            close: "]",
        };
        diag(message, at(input, "[", 0), "[").safe_over(behind(input, "2", 0), "]")
    };
    let input = "f([1, 2)\ny = 3\n";
    assert_errors(Entry::Body, input, &[never_closed(input)]);

    let input = "f([1, 2))\ny = 3\n";
    let one_too_many = diag(
        S022 {
            close: ")",
            open: "(",
        },
        at(input, ")", 1),
        ")",
    )
    .not_safe("");
    // A line shows its first error only.
    let checked = assert_errors(Entry::Body, input, &[never_closed(input)]);
    assert_eq!(checked.found, [never_closed(input), one_too_many]);
}

/// "An extra one is skipped, and the text after it is read as if it weren't there: `if (a)) { … }`
/// keeps its body."
#[test]
fn an_empty_condition_is_shown_before_a_stray_paren_and_the_if_keeps_its_body() {
    let input = "if ()) { }\n";
    assert_the_first_is_shown(
        "empty_condition_then_stray_paren",
        Entry::Body,
        input,
        &[
            diag(
                S065::Test {
                    word: "if",
                    example: "if (count > 1)",
                },
                behind_the_token_before(input, ")", 0),
                "",
            ),
            diag(
                S022 {
                    close: ")",
                    open: "(",
                },
                at(input, ")", 1),
                ")",
            )
            .not_safe(""),
        ],
    );
}

#[test]
fn a_default_with_no_value_before_its_lists_paren_is_a_missing_value() {
    let input = "function void f(number a = ) {}\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(
            S065::Value {
                sign: "=",
                what: NoteId::MissingValue,
            },
            behind_the_token_before(input, ")", 0),
            "",
        )],
    );
}

pub(super) fn brace_closes_nothing(entry: Entry, input: &str, nth: usize) -> Diag {
    diag(
        S022 {
            close: "}",
            open: "{",
        },
        at(input, "}", nth),
        "}",
    )
    .with_its_edit(entry, input)
}

macro_rules! stray_brace {
    ($($name:ident: $entry:ident, $input:literal, $nth:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(
                Entry::$entry,
                input,
                &[brace_closes_nothing(Entry::$entry, input, $nth)],
            );
        }
    )*};
}

stray_brace! {
    a_stray_brace_alone_at_the_top_level: File, "}\nnumber b = 2\n", 0;
    a_stray_brace_after_a_function: File, "function void f() {}\n}\nnumber b = 2\n", 1;
    // Where a value goes, the brace is the one error: nothing more for the value it stands in.
    a_stray_brace_where_a_value_goes_in_a_body: Body, "x = }\ny = 2\n", 0;
}

#[test]
fn a_brace_where_a_value_goes_closes_its_function_and_the_last_brace_is_stray() {
    // The `}` closes the function, as a block's own `}` is never swallowed, so the value is
    // missing before it; the function's real `}` then closes nothing.
    let input = "function void f() {\n  x = }\n}\n";
    assert_errors(
        Entry::File,
        input,
        &[
            diag(
                S065::Value {
                    sign: "=",
                    what: NoteId::MissingValue,
                },
                behind_the_token_before(input, "}", 0),
                "",
            ),
            diag(
                S022 {
                    close: "}",
                    open: "{",
                },
                at(input, "}", 1),
                "}",
            )
            .not_safe(""),
        ],
    );
}

#[test]
fn a_brace_in_a_call_closes_its_function_and_leaves_the_paren_open() {
    // Rule 2's own case: the `(` met by the block's `}` closes there, with an error at it.
    let input = "function void f() {\n  g(1 }\n}\n";
    assert_parse(
        "brace_in_a_call_in_a_function",
        Entry::File,
        input,
        &[
            diag(
                S021::Bracket {
                    open: "(",
                    close: ")",
                },
                at(input, "(", 1),
                "(",
            )
            .safe_over(behind(input, "1", 0), ")"),
            diag(
                S022 {
                    close: "}",
                    open: "{",
                },
                at(input, "}", 1),
                "}",
            )
            .not_safe(""),
        ],
    );
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_stray_closers() {
    assert_tree("brace_in_a_call_in_a_body", Entry::Body, "f(1 }\ny = 3\n");
}
