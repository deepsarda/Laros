//! A lambda is its parameters in parentheses, a `=>` and a body, and "every parameter is a type
//! and a name" (Language specification → Expressions → Lambdas). With no `=>` after them, or with
//! a type missing, it's a lambda all the same: "`(number n) n * 2`, a lambda with no `=>`: one
//! error at `n`" (Compiler → 10. The front end → The parser → Where the grammar alone can't
//! choose), whose quick fix writes the arrow.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S022, S065, S103, S104, S106, S145},
    words::Place,
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, behind, diag, of_word};

/// The error at `first`, the first token of the body behind the `nth` `params`, where the quick fix writes the
/// arrow.
fn no_arrow(input: &str, params: &str, nth: usize, first: &str) -> Diag {
    let start = at(input, params, nth).end + 1;
    diag(S145 {}, start..start + first.len(), first).safe_over(start..start, "=> ")
}

fn no_type(input: &str, name: &str, nth: usize, example: &str) -> Diag {
    diag(
        S103 {
            name,
            what: NoteId::Type,
            fix: NoteId::WriteItBeforeTheName.with([example]),
        },
        at(input, name, nth),
        name,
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
    let checked = assert_errors(
        Entry::Body,
        input,
        &[
            no_arrow(input, "(number a)", 0, "a"),
            no_arrow(input, "(number b, string c)", 0, "\""),
            no_arrow(input, "(number d)", 0, "{"),
            no_arrow(input, "(number e)", 0, "{"),
            no_arrow(input, "(number h)", 0, "-"),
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
    let checked = assert_errors(
        Entry::Body,
        input,
        &[
            no_arrow(input, "()", 0, "1"),
            no_arrow(input, "()", 1, "g"),
            no_arrow(input, "()", 3, "{"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 4);
}

/// "An extra one is skipped, and the text after it is read as if it weren't there" (Recovery, rule
/// 2).
#[test]
fn a_paren_too_many_before_the_arrow_is_one_error_and_the_lambda_stays() {
    let input = "x = (number m)) => m\ny = 2\n";
    let expected = [diag(
        S022 {
            close: ")",
            open: "(",
        },
        14..15,
        ")",
    )
    .not_safe("")];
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
    let sign = "(";
    let what = NoteId::MissingValue;
    let expected = [diag(S065::Value { sign, what }, behind(input, "(", 0), "")];
    assert_errors(Entry::Body, input, &expected);
}

#[test]
fn a_parameter_with_no_type_is_one_error_and_the_lambda_stays() {
    let input = concat!(
        "f(n => 1)\n",
        "f((a,\n  b) => 1)\n",
        "f((c, number d) => { g(c) })\n",
        "f(m =>\n  1, 2)\n",
        "f((number k) => 1)\n",
        "g()\n",
    );
    let checked = assert_errors(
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
            S106::Lowercase {
                kind: NoteId::AParameter,
                right,
            },
            start..start + 1,
            name,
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
    for (input, ty) in [
        ("x = (number a): number => a\ny = 2\n", ": number"),
        (
            "f((number a): List<number> => [a], 1)\ny = 2\n",
            ": List<number>",
        ),
    ] {
        let colon = at(input, ty, 0).start;
        let expected = [diag(
            S020::WithAdvice {
                expected: NoteId::Quoted.with(["=>"]),
                found: NoteId::Quoted.with([":"]),
                fix: NoteId::RemoveIt.with([ty]),
            },
            colon..colon + 1,
            ":",
        )];
        let checked = assert_errors(Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 1, "{input}");
    }
}

/// All of it is TypeScript's order, so the first type in the wrong place has the one error.
#[test]
fn a_parameter_and_a_return_type_in_typescripts_order_are_one_error() {
    let input = "x = (a: number): number => a\ny = 2\n";
    let expected = [diag(
        S104 {
            found: "a: number",
            fix: NoteId::WriteType.with(["number a"]),
        },
        at(input, "a: number", 0),
        "a: number",
    )];
    assert_parse("lambda_as_in_typescript", Entry::Body, input, &expected);
}

/// No value goes on with a `!`, so it starts the body.
#[test]
fn a_body_that_starts_with_a_bang_after_empty_parentheses_is_one_error_at_it() {
    let input = "x = () !a\ny = 2\n";
    let expected = [no_arrow(input, "()", 0, "!")];
    assert_parse("lambda_body_with_a_bang", Entry::Body, input, &expected);
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_lambdas_without_an_arrow() {
    assert_tree(
        "lambda_with_a_return_type",
        Entry::Body,
        "x = (number a): number => a\ny = 2\n",
    );
}

/// Rust's parameters stand between bars. The rows of the table of words say how Laros writes them, and the
/// lambda stays one.
#[test]
fn parameters_between_bars_are_one_error_and_the_lambda_stays() {
    let input = "f(|v| v + 1)\nf(1, |a, b| { g(a, b) })\nf(|| save())\ny = 2\n";
    let between_bars = |word: &str, written: &str| Diag {
        text: written.to_owned(),
        ..of_word(word, Place::Before, at(input, written, 0))
    };
    let checked = assert_parse(
        "lambdas_with_their_parameters_between_bars",
        Entry::Body,
        input,
        &[
            between_bars("|v|", "|v|"),
            between_bars("|v|", "|a, b|"),
            between_bars("||", "||"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 3);
}
