//! A closer that closes nothing is one error at it (Language specification → How to read this
//! specification → Grammar notation; Compiler → 10. The front end → The parser → Recovery,
//! rule 2: brackets are never swallowed), and what stands around it parses as if it weren't
//! there.

use laros_diagnostics::Code;

use super::{assert_the_first_is_shown, behind_the_token_before};
use crate::{Diag, Entry, assert_parse, at, diag};

fn closes_nothing(input: &str, nth: usize) -> Diag {
    diag(
        Code::S022,
        at(input, ")", nth),
        ")",
        "this `)` closes nothing: no `(` is open here",
        "Remove it, or add the `(` it was meant to close.",
    )
}

macro_rules! stray_paren {
    ($($name:ident: $entry:ident, $input:literal, $nth:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(stringify!($name), Entry::$entry, input, &[closes_nothing(input, $nth)]);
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
        Code::S144,
        at(input, found, 0),
        found,
        &format!("`{open}` closes with `{close}`, and this is `{found}`"),
        &format!("Write `{close}` here, or the `{its_open}` that this `{found}` closes."),
    )
}

/// "One of the wrong kind closes the bracket it was typed for, when no bracket of its own kind is
/// open: `[1, 2)` is one error at the `)`, which closes the list." The next line reads on.
#[test]
fn a_closer_of_the_wrong_kind_is_one_error_and_closes_the_bracket() {
    for (name, input, expected) in [
        (
            "a_paren_closing_a_list",
            "x = [1, 2)\ny = 3\n",
            ("[", "]", ")", "("),
        ),
        (
            "brace_in_a_call_in_a_body",
            "f(1 }\ny = 3\n",
            ("(", ")", "}", "{"),
        ),
        (
            "a_bracket_closing_a_map",
            "x = { \"a\": 1 ]\ny = 3\n",
            ("{", "}", "]", "["),
        ),
    ] {
        let (open, close, found, its_open) = expected;
        assert_parse(
            name,
            Entry::Body,
            input,
            &[wrong_kind(input, open, close, found, its_open)],
        );
    }
}

/// Where a bracket of its own kind is open further out, a closer is that one's, and the bracket
/// inside is the one that's never closed.
#[test]
fn a_closer_of_a_bracket_further_out_closes_that_one() {
    let input = "f([1, 2)\ny = 3\n";
    assert_parse(
        "a_paren_of_a_call_after_an_open_list",
        Entry::Body,
        input,
        &[diag(
            Code::S021,
            at(input, "[", 0),
            "[",
            "this `[` is never closed",
            "Close it with `]`.",
        )],
    );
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
                Code::S066,
                behind_the_token_before(input, ")", 0),
                "",
                "a value is missing: `if` tests a condition, and there's none here",
                "Write the condition between the parentheses, like `if (done)`.",
            ),
            closes_nothing(input, 1),
        ],
    );
}

#[test]
fn a_default_with_no_value_before_its_lists_paren_is_a_missing_value() {
    let input = "function void f(number a = ) {}\n";
    assert_parse(
        "default_missing_before_paren",
        Entry::File,
        input,
        &[diag(
            Code::S065,
            behind_the_token_before(input, ")", 0),
            "",
            "a value is missing after `=`",
            "Write the value, or remove the `=`.",
        )],
    );
}

fn brace_closes_nothing(input: &str, nth: usize) -> Diag {
    diag(
        Code::S022,
        at(input, "}", nth),
        "}",
        "this `}` closes nothing: no `{` is open here",
        "Remove it, or add the `{` it was meant to close.",
    )
}

macro_rules! stray_brace {
    ($($name:ident: $entry:ident, $input:literal, $nth:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::$entry,
                input,
                &[brace_closes_nothing(input, $nth)],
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
    assert_parse(
        "brace_as_a_value_in_a_function",
        Entry::File,
        input,
        &[
            diag(
                Code::S065,
                behind_the_token_before(input, "}", 0),
                "",
                "a value is missing after `=`",
                "Write the value, or remove the `=`.",
            ),
            brace_closes_nothing(input, 1),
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
                Code::S021,
                at(input, "(", 1),
                "(",
                "this `(` is never closed",
                "Close it with `)`.",
            ),
            brace_closes_nothing(input, 1),
        ],
    );
}
