//! A lambda is its parameters in parentheses, a `=>` and a body, and "every parameter is a type
//! and a name" (Language specification → Expressions → Lambdas). With no `=>` after them, or with
//! a type missing, it's a lambda all the same: "`(number n) n * 2`, a lambda with no `=>`: one
//! error at `n`" (Compiler → 10. The front end → The parser → Where the grammar alone can't
//! choose), which says how to write the whole.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `first`, the first token of the body of the lambda with `params`; `body` is how
/// the fix writes that body.
fn no_arrow(input: &str, params: &str, first: &str, body: &str) -> Diag {
    let start = at(input, &format!("{params} {first}"), 0).start + params.len() + 1;
    diag(
        Code::S145,
        start..start + first.len(),
        first,
        &format!("a lambda's parameters are followed by `=>`, and here `{first}` follows them"),
        &format!("Write {params} => {body}."),
    )
}

fn no_type(input: &str, name: &str, nth: usize, example: &str) -> Diag {
    diag(
        Code::S103,
        at(input, name, nth),
        name,
        &format!("`{name}` has no type"),
        &format!("Write it before the name, like `{example}`."),
    )
}

#[test]
fn a_body_right_after_the_parameters_is_one_error_at_its_first_token() {
    let input = concat!(
        "f((number a) a * 2)\n",
        "f((number b, string c) \"x\", 1)\n",
        "f((number d) { g(d) })\n",
        "f((number e) {\n  g(e)\n  g(e)\n})\n",
        "f((number h) -h)\n",
        "f((number i) => i * 2)\n",
        "g()\n",
    );
    let checked = assert_parse(
        "lambdas_without_an_arrow",
        Entry::Body,
        input,
        &[
            no_arrow(input, "(number a)", "a", "a * 2"),
            no_arrow(input, "(number b, string c)", "\"", "\"x\""),
            no_arrow(input, "(number d)", "{", "{ g(d) }"),
            // A body over lines isn't quoted.
            no_arrow(input, "(number e)", "{", "{ … }"),
            no_arrow(input, "(number h)", "-", "-h"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 6);
}

/// "`(` then `)` … is a lambda" too, in the same place.
#[test]
fn a_body_right_after_empty_parentheses_is_the_same_error() {
    let input = concat!(
        "f(() 1)\n",
        "f(() g())\n",
        "f(() { g() })\n",
        "f(() => g())\n",
        "g()\n",
    );
    let nth = |nth: usize, first: &str, body: &str| {
        let start = at(input, "()", nth).start + 3;
        diag(
            Code::S145,
            start..start + first.len(),
            first,
            &format!("a lambda's parameters are followed by `=>`, and here `{first}` follows them"),
            &format!("Write () => {body}."),
        )
    };
    let checked = assert_parse(
        "lambdas_without_parameters_or_an_arrow",
        Entry::Body,
        input,
        &[nth(0, "1", "1"), nth(1, "g", "g()"), nth(3, "{", "{ g() }")],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 4);
}

/// With no body on their line, or a `(` or `[` that could go on with a value, only the `=>` is
/// missing.
#[test]
fn parameters_with_nothing_after_them_are_one_error_where_the_arrow_goes() {
    for (name, input, at, found) in [
        (
            "parameters_above_a_statement",
            "x = (number n)\ny = 2\n",
            15..16,
            "y",
        ),
        (
            "parameters_at_the_end_of_the_file",
            "x = (number n)",
            14..14,
            "",
        ),
        (
            "parameters_alone_in_a_call",
            "f((number n))\ny = 2\n",
            12..13,
            ")",
        ),
        (
            "parameters_before_parentheses",
            "x = (number m) (m)\ny = 2\n",
            15..16,
            "(",
        ),
        (
            "parameters_before_a_list",
            "x = (number m) [m]\ny = 2\n",
            15..16,
            "[",
        ),
    ] {
        let quoted = match found {
            "" => "end of file".to_owned(),
            found => format!("`{found}`"),
        };
        let expected = [diag(
            Code::S020,
            at,
            found,
            &format!("expected `=>`, found {quoted}"),
            "Add `=>` here.",
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 1, "{input:?}");
    }
}

/// "An extra one is skipped, and the text after it is read as if it weren't there" (Recovery, rule
/// 2).
#[test]
fn a_paren_too_many_before_the_arrow_is_one_error_and_the_lambda_stays() {
    let input = "x = (number m)) => m\ny = 2\n";
    let expected = [diag(
        Code::S022,
        14..15,
        ")",
        "this `)` closes nothing: no `(` is open here",
        "Remove it, or add the `(` it was meant to close.",
    )];
    assert_parse(
        "paren_too_many_before_an_arrow",
        Entry::Body,
        input,
        &expected,
    );
}

/// `()` with no `=>` and an operator after it isn't a lambda but a value left out.
#[test]
fn empty_parentheses_before_a_less_than_sign_are_a_missing_value() {
    let input = "x = () < b\ny = 2\n";
    let expected = [diag(
        Code::S065,
        5..6,
        ")",
        "a value is missing after `(`",
        "Write the value, or remove the `(`.",
    )];
    assert_parse(
        "empty_parentheses_before_a_less_than_sign",
        Entry::Body,
        input,
        &expected,
    );
}

#[test]
fn a_parameter_with_no_type_is_one_error_and_the_lambda_stays() {
    let input = concat!(
        "f(n => 1)\n",
        "f((a, b) => 1)\n",
        "f((c, number d) => { g(c) })\n",
        "f(m =>\n  1, 2)\n",
        "f((number k) => 1)\n",
        "g()\n",
    );
    let checked = assert_parse(
        "lambda_parameters_with_no_type",
        Entry::Body,
        input,
        &[
            no_type(input, "n", 0, "(string n)"),
            no_type(input, "a", 0, "string a"),
            no_type(input, "b", 0, "string b"),
            no_type(input, "c", 0, "string c"),
            // The first `m` of the text is in `number d`.
            no_type(input, "m", 1, "(string m)"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 5);
    assert_eq!(checked.count(SyntaxKind::PARAM), 7);
}

/// A type and a name with a capital letter are a parameter, so the lambda is one, and the name is
/// no type written alone. "A name with the wrong first letter is one error, where it's declared, and
/// it's still declared" (Language specification → Lexical structure → Names, rule 7).
#[test]
fn a_parameter_named_with_a_capital_letter_after_its_type_is_one_error_and_still_a_parameter() {
    let input = "f((number N) => 1)\nf((Item I, number b) => { g(b) })\ng()\n";
    let lowercase = |name: &str, right: &str| {
        let start = at(input, &format!(" {name}"), 0).start + 1;
        diag(
            Code::S106,
            start..start + 1,
            name,
            "parameter names start with a lowercase letter",
            &format!("Rename `{name}` to `{right}`."),
        )
    };
    let checked = assert_parse(
        "lambda_parameters_with_capital_letters",
        Entry::Body,
        input,
        &[lowercase("N", "n"), lowercase("I", "i")],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::PARAM), 3);
}

/// "The compiler infers only two things: a lambda's return type, and …" (Language specification →
/// Types), so none is written: TypeScript's, after the parameters, is one error, whose fix takes it
/// out.
#[test]
fn a_return_type_before_the_arrow_is_one_error_and_the_lambda_stays() {
    for (name, input, ty) in [
        (
            "lambda_with_a_return_type",
            "x = (number a): number => a\ny = 2\n",
            ": number",
        ),
        (
            "lambda_with_a_list_for_its_return_type",
            "f((number a): List<number> => [a], 1)\ny = 2\n",
            ": List<number>",
        ),
    ] {
        let colon = at(input, ty, 0).start;
        let expected = [diag(
            Code::S020,
            colon..colon + 1,
            ":",
            "expected `=>`, found `:`",
            &format!("Remove `{ty}`."),
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 1, "{input}");
    }
}

/// All of it is TypeScript's order, so the first type in the wrong place has the one error.
#[test]
fn a_parameter_and_a_return_type_in_typescripts_order_are_one_error() {
    let input = "x = (a: number): number => a\ny = 2\n";
    let expected = [diag(
        Code::S104,
        at(input, "a: number", 0),
        "a: number",
        "`a: number` is in TypeScript's order: in Laros the type comes first",
        "Write `number a`.",
    )];
    assert_parse("lambda_as_in_typescript", Entry::Body, input, &expected);
}

/// No value goes on with a `!`, so it starts the body.
#[test]
fn a_body_that_starts_with_a_bang_after_empty_parentheses_is_one_error_at_it() {
    let input = "x = () !a\ny = 2\n";
    let expected = [no_arrow(input, "()", "!", "!a")];
    assert_parse("lambda_body_with_a_bang", Entry::Body, input, &expected);
}
