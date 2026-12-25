//! "So a run of broken text is one error, never one per token" (Compiler → 10. The front end → The
//! parser → Recovery, rule 1): what an error node wraps was never read, so a string or a hole left
//! open inside it is no second error, and the node still ends where the text fits again.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S096},
};

use super::behind_the_token_before;
use super::open_strings_in_brackets::left_open;
use crate::{Diag, Entry, assert_parse, at, diag};

fn no_comma(input: &str, found: &str, nth: usize) -> Diag {
    diag(
        S020 {
            expected: NoteId::EitherQuoted.with([",", ")"]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::AddHere.with([NoteId::EitherQuoted.with([",", ")"])]),
        },
        behind_the_token_before(input, found, nth),
        "",
    )
}

#[test]
fn a_string_or_a_hole_left_open_in_a_skipped_argument_is_no_second_error() {
    let input = concat!(
        "f(a one(\"abc)\n",
        "f(a two \"x @{c +\n d}\")\n",
        "f(a three 'abc)\n",
        "g()\n",
    );
    assert_parse(
        "open_strings_in_a_skipped_argument",
        Entry::Body,
        input,
        &[
            no_comma(input, "one", 0),
            no_comma(input, "two", 0),
            no_comma(input, "three", 0),
        ],
    );
}

/// JavaScript's `function` expression is one error at its word. A string left open in its block is
/// another mistake, which a line of its own shows.
#[test]
fn a_string_left_open_in_a_function_expression_is_no_second_error_of_its_line() {
    let input = concat!(
        "x = function(e) { log(\"abc) }\n",
        "x = function(e) { log('abc) }\n",
        "x = function(e) {\n",
        "  if (a == \"abc) {\n",
        "    b()\n",
        "  }\n",
        "  f(\"abc, () => {\n",
        "    b()\n",
        "  })\n",
        "}\n",
        "g()\n",
    );
    let expression = |nth: usize| diag(S096 {}, at(input, "function", nth), "function");
    assert_parse(
        "open_strings_in_a_function_expression",
        Entry::Body,
        input,
        &[
            expression(0),
            expression(1),
            expression(2),
            left_open(input, 1),
            left_open(input, 2),
        ],
    );
}
