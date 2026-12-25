//! A run of tokens no production can take is one error and one error node, never one per token
//! (Compiler → 10. The front end → The parser → Recovery, rule 1), and the line after it parses
//! as if the run weren't there.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::behind_the_token_before;
use crate::{Diag, Entry, assert_parse, at, diag};

fn cant_start_a_statement(input: &str, run: &str) -> Diag {
    diag(
        Code::S077,
        at(input, run, 0),
        run,
        &format!("`{run}` can't start a statement"),
        "Remove it, or complete the statement it belongs to.",
    )
}

fn value_missing_after(input: &str, found: &str, nth: usize, operator: &str) -> Diag {
    diag(
        Code::S065,
        behind_the_token_before(input, found, nth),
        "",
        &format!("a value is missing after `{operator}`"),
        &format!("Write the value, or remove the `{operator}`."),
    )
}

#[test]
fn a_run_of_stars_in_a_body_is_one_error_over_the_run() {
    let input = "* * *\ng()\n";
    let checked = assert_parse(
        "junk_stars_in_a_body",
        Entry::Body,
        input,
        &[cant_start_a_statement(input, "* * *")],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1);
}

#[test]
fn a_run_of_commas_in_a_body_is_one_error_over_the_run() {
    let input = ", , ,\ng()\n";
    let checked = assert_parse(
        "junk_commas_in_a_body",
        Entry::Body,
        input,
        &[cant_start_a_statement(input, ", , ,")],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1);
}

#[test]
fn a_run_of_stars_in_a_function_stops_at_the_line_end() {
    let input = "function void f() {\n  * * *\n  g()\n}\n";
    let checked = assert_parse(
        "junk_stars_in_a_function",
        Entry::File,
        input,
        &[cant_start_a_statement(input, "* * *")],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1);
}

#[test]
fn two_commas_with_no_argument_are_one_error() {
    let input = "f(,,)\n";
    let checked = assert_parse(
        "junk_commas_in_a_call",
        Entry::Body,
        input,
        &[diag(
            Code::S020,
            at(input, ",,", 0),
            ",,",
            "expected an argument, found `,,`",
            "Remove `,,`, or write an argument in its place.",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::ARG_LIST), 1);
}

#[test]
fn a_run_of_operators_after_an_operator_is_one_missing_value() {
    let input = "x = a * * * b\ny = 2\n";
    let checked = assert_parse(
        "junk_stars_after_an_operator",
        Entry::Body,
        input,
        &[value_missing_after(input, "*", 1, "*")],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
}

/// Rule 1's third case as the spec prints it: `VALUE_DECL total  BIN_EXPR (price, +, ERROR
/// "* 2")`, then `VALUE_DECL label`, as rule 3 resumes at the next line. A file's top-level
/// value is a `VALUE_DECL` as a body's is (`FileItem = Declaration | …`, `DeclarationBody =
/// ValueDecl | …`).
#[test]
fn the_specs_operator_run_case_is_one_error_and_the_next_line_parses() {
    let input = "number total = price +* 2\nstring label = \"ok\"\n";
    let checked = assert_parse(
        "junk_spec_price_plus_star",
        Entry::File,
        input,
        &[value_missing_after(input, "*", 0, "+")],
    );
    assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::BIN_EXPR), 1);
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
}

/// JavaScript's `function() {}` used as a value is one error at `function`, naming the lambda
/// Laros writes instead, and one error node over the function's whole text, its balanced braces
/// included.
fn javascript_function(input: &str, nth: usize) -> Diag {
    diag(
        Code::S096,
        at(input, "function", nth),
        "function",
        "a `function` expression is JavaScript's. In Laros, a function used as a value is a lambda",
        "Write a lambda, like () => { … }, with a type before each parameter.",
    )
}

#[test]
fn a_javascript_function_expression_in_a_body_is_one_error_naming_the_lambda() {
    let input = "x = function() {}\ny = 2\n";
    let checked = assert_parse(
        "junk_function_expression_in_a_body",
        Entry::Body,
        input,
        &[javascript_function(input, 0)],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
}

/// However much of it is there, and with its `(` lost, it's one error, and ends where it stands.
#[test]
fn a_javascript_function_expression_still_being_typed_is_one_error() {
    let input = concat!(
        "x = f(function(a) { return a }, 1)\n",
        "x = f(function { a() })\n",
        "x = f(function)\n",
        "x = function) { a() }\n",
        "x =\n  function() { a() }\n",
        "x = function\n",
        "y = 2\n",
    );
    let expected: Vec<Diag> = (0..6).map(|nth| javascript_function(input, nth)).collect();
    let checked = assert_parse(
        "junk_function_expressions_still_being_typed",
        Entry::Body,
        input,
        &expected,
    );
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 7);
}

#[test]
fn a_javascript_function_expression_leaves_its_functions_brace_alone() {
    let input = "function void g() {\n  x = function() {}\n  y = 2\n}\n";
    let checked = assert_parse(
        "junk_function_expression_in_a_function",
        Entry::File,
        input,
        &[javascript_function(input, 1)],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
}
