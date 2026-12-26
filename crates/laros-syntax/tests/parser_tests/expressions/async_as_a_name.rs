//! JavaScript's `async` is no keyword of Laros, so a value may have the name (Language specification →
//! Lexical structure → Operators and punctuation).

use laros_diagnostics::{messages::S145, words::Place};

use super::operators_of_other_languages_in_every_place::row;
use crate::{Entry, assert_errors, assert_parse, at, diag};

#[test]
fn async_with_no_lambda_after_it_on_its_line_is_a_name() {
    assert_parse(
        "async_as_a_value",
        Entry::Body,
        "x = async (a)\nx = async(a, b)\nx = async\n(number a) => a\nasync\nasync = async + 1\n",
        &[],
    );
}

/// `||` is an operator of Laros, and Rust's `move` and the bars of its functions are no words of it.
#[test]
fn a_value_before_two_bars_is_the_left_side_of_an_or() {
    assert_parse(
        "values_before_two_bars",
        Entry::Body,
        "x = async || ready\nx = move || ready\nx = a\n  || b\nmove = move + 1\nmove(a)\n",
        &[],
    );
}

/// Above a line with a function, `async` is the name of a value.
#[test]
fn async_at_the_end_of_a_line_above_a_function_is_a_name() {
    assert_parse(
        "async_above_a_function",
        Entry::File,
        concat!(
            "number async = 1\n",
            "number z = async\n",
            "function number f() { return 1 }\n",
            "List<number> l = [\n  async\n]\n",
            "function number g() {\n",
            "  number y = async\n",
            "  function number h() { return y }\n",
            "  return async\n",
            "}\n",
        ),
        &[],
    );
}

/// Only an arrow or a `{` behind its parentheses, on their line, makes `async()` another language's function.
/// Whatever else goes on after it, it's a call.
#[test]
fn a_call_of_async_with_nothing_in_its_parentheses_stays_a_call() {
    assert_parse(
        "calls_of_async_with_no_arguments",
        Entry::Body,
        concat!(
            "mount Chart c = async() cleanup { b() }\n",
            "boolean d = async() <b\n",
            "if (async() <b) { a() }\n",
            "async()\n",
            "{ \"a\": 1 }\n",
        ),
        &[],
    );
}

#[test]
fn async_before_a_function_with_no_parameters_has_the_error_of_the_word() {
    let input = "run(async () => { a() })\n";
    let word = row(Place::Before, "async", 4, "async");
    assert_errors(Entry::Body, input, &[word]);

    let input = "run(async () { a() })\n";
    let word = row(Place::Before, "async", 4, "async");
    let brace = at(input, "{", 0);
    let no_arrow = diag(S145 {}, brace.clone(), "{").safe_over(brace.start..brace.start, "=> ");
    // A line shows its first error only.
    let checked = assert_errors(Entry::Body, input, std::slice::from_ref(&word));
    assert_eq!(checked.found, [word, no_arrow]);
}
