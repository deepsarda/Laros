//! A lambda's parameter is a type and a name "and nothing else" (Language specification →
//! Expressions → Lambdas: "`LambdaParam = Type identifier`").

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error over `written`, the attributes before one parameter.
fn takes_none(input: &str, written: &str, nth: usize) -> Diag {
    diag(
        Code::S110,
        at(input, written, nth),
        written,
        "a parameter of a lambda takes no attributes",
        &format!(
            "Remove `{written}`. A record's fields take attributes, so a record can hold a value \
             that needs one."
        ),
    )
}

/// Whether the attributes stand before the first parameter or a later one, or are several, the
/// lambda is one all the same.
#[test]
fn attributes_before_a_lambdas_parameter_are_one_error_and_the_lambda_stays() {
    let input = concat!(
        "xs.map((@check(nope) number x) => x)\n",
        "xs.map((number y, @min(1) number x) => x)\n",
        "xs.map((@check @b(1, \"a)\") number x, number y) => { c() })\n",
        "(@trim string x) => x\n",
        "f((@one number x, @two number y) => x)\n",
        "g()\n",
    );
    let checked = assert_parse(
        "attributes_on_lambda_parameters",
        Entry::Body,
        input,
        &[
            takes_none(input, "@check(nope)", 0),
            takes_none(input, "@min(1)", 0),
            takes_none(input, "@check @b(1, \"a)\")", 0),
            takes_none(input, "@trim", 0),
            takes_none(input, "@one", 0),
            takes_none(input, "@two", 0),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 5);
}

/// `@if` and `@match` are markup's own words, and `@{` its insertion, so in code each has the
/// error it has anywhere there (Markup → Back to code with @, rule 6).
#[test]
fn the_at_of_markup_in_parentheses_has_its_own_error() {
    let input = concat!(
        "number a = (@if (b) 1 else 2)\n",
        "number a = (@match (b) { 1 => 2 })\n",
        "f((@{a}))\n",
    );
    let in_code = |word: &str| {
        let start = at(input, word, 0).start;
        diag(
            Code::S034,
            start..start + 1,
            "@",
            "@ only switches to code inside markup, and here you're in code already",
            &format!("Write `{}` without the `@`.", &word[1..]),
        )
        .safe("")
    };
    let checked = assert_parse(
        "the_at_of_markup_in_parentheses",
        Entry::Body,
        input,
        &[
            in_code("@if"),
            in_code("@match"),
            diag(
                Code::S062,
                at(input, "@{", 0),
                "@{",
                "this place is code already, so @{ } isn't needed here",
                "Write the expression directly without `@{ }`.",
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 0);
}

/// A `(` starts a lambda when "a type then a lowercase name then `,` or `)`" follows it, and
/// "anything else is a value in parentheses" (Compiler → 10. The front end → The parser → Where
/// the grammar alone can't choose). So with a third word there, the value ends after its first.
#[test]
fn parentheses_that_break_off_with_no_arrow_after_them_are_one_error() {
    let input = "f((number x y))\nf((number x, 3) + 1)\ng()\n";
    assert_parse(
        "broken_parentheses_without_an_arrow",
        Entry::Body,
        input,
        &[
            diag(
                Code::S020,
                at(input, "x", 0),
                "x",
                "expected `)`, found `x`",
                "Add `)` here.",
            ),
            diag(
                Code::S020,
                at(input, "3", 0),
                "3",
                "expected a type, found `3`",
                "Add a type here.",
            ),
        ],
    );
}
