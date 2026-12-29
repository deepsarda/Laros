//! Lambdas as Laros writes them: "every parameter is a type and a name", in parentheses, then `=>`, then
//! "one expression, one assignment, or a block" (Language specification → Expressions → Lambdas). And
//! values in parentheses, which no `=>` follows.

use laros_syntax::SyntaxKind;

use super::{PLACES, assert_correct};
use crate::around::{assert_none, differs_by};
use crate::reads_as::shape;
use crate::{Entry, assert_parse, check};

const LAMBDAS: [&str; 28] = [
    "() => 1",
    "() => g()",
    "() => {}",
    "() => { g() }",
    "() => { \"a\": 1 }",
    "() => count = 1",
    "() => count += 1",
    "(number a) => a * 2",
    "(number a) => -a",
    "(number a) => a > 1",
    "(number a) => a - b > 1",
    "(number a) => { return a }",
    "(number a, string b) => a",
    "(\n  number a,\n  string b\n) => a",
    "(number a) =>\n  a * 2",
    "(Todo t) => t.title",
    "(ui.Todo t) => t",
    "(Todo? t) => t?.title",
    "(List<Todo> l) => l[0]",
    "(Map<string, number> m) => m",
    "(() => void f) => f()",
    "((number, string) => void f) => f(1, \"a\")",
    "(number a) => (number b) => a + b",
    "(Todo t) => t is Done",
    "(Todo t) => R { a: t }",
    "(Todo t) => if (t.done) 1 else 2",
    "(Todo t) => match (t) {\n  Done d => 1\n  _ => 2\n}",
    "(Todo t) => <li>@{t.title}</li>",
];

#[test]
fn a_lambda_has_no_error_in_any_place_of_a_value() {
    assert_correct(&LAMBDAS, &PLACES);
}

#[test]
fn a_lambda_has_no_error_in_the_places_that_take_one() {
    let places = [
        (Entry::Body, "l.each(§)\ny = 1\n"),
        (Entry::Body, "x = l.map(§).filter(§)\ny = 1\n"),
        (Entry::Body, "x = f(1, §, a: §)\ny = 1\n"),
        (Entry::Body, "x = l.fold(0, §)?\ny = 1\n"),
        (Entry::Body, "x = await f(§)\ny = 1\n"),
        (Entry::Body, "() => void cb = §\ny = 1\n"),
        (Entry::Body, "((number) => void)? cb = §\ny = 1\n"),
        (Entry::Body, "x = [§, §]\n"),
        (Entry::Body, "x = Button { on: §, off: § }\n"),
        (Entry::Content, "<button on:click=@{§}>b</button>\n"),
        (Entry::Content, "<A f=@{§} g=@{§} />\n<i>z</i>\n"),
        (Entry::Content, "<p>@{l.map(§)}</p>\n"),
    ];
    assert_correct(&LAMBDAS, &places);
}

/// Lambdas that give back a lambda, each with its tree. What stands behind the last `=>` tells them from a
/// function's type: `() => () => Plan` could be one.
/// That no `await` may stand in a lambda isn't the parser's to say.
const LAMBDAS_IN_LAMBDAS: [(&str, &str); 4] = [
    (
        "() => () => raise Missing",
        "LAMBDA_EXPR[PARAM_LIST[( )] => LAMBDA_EXPR[PARAM_LIST[( )] => RAISE_EXPR[raise PATH_EXPR[Missing]]]]",
    ),
    (
        "(number n) => (boolean b) => raise Missing",
        "LAMBDA_EXPR[PARAM_LIST[( PARAM[NAME_TYPE[number] NAME_DEF[n]] )] => LAMBDA_EXPR[PARAM_LIST[( PARAM[NAME_TYPE[boolean] NAME_DEF[b]] )] => RAISE_EXPR[raise PATH_EXPR[Missing]]]]",
    ),
    (
        "() => (boolean b) => await save(b)",
        "LAMBDA_EXPR[PARAM_LIST[( )] => LAMBDA_EXPR[PARAM_LIST[( PARAM[NAME_TYPE[boolean] NAME_DEF[b]] )] => PREFIX_EXPR[await CALL_EXPR[PATH_EXPR[save] ARG_LIST[( ARG[PATH_EXPR[b]] )]]]]]",
    ),
    (
        "() => () => () => raise Missing",
        "LAMBDA_EXPR[PARAM_LIST[( )] => LAMBDA_EXPR[PARAM_LIST[( )] => LAMBDA_EXPR[PARAM_LIST[( )] => RAISE_EXPR[raise PATH_EXPR[Missing]]]]]",
    ),
];

#[test]
fn a_lambda_in_a_lambda_is_read_as_one_in_any_place_of_a_value() {
    let more = [
        (Entry::Body, "x =\n  §\ny = 1\n"),
        (Entry::Body, "Fn f =\n  §\nFn g = f\n"),
        (Entry::Body, "§\ny = 1\n"),
        (Entry::Body, "g()\n§\ny = 1\n"),
    ];
    let mut wrong = Vec::new();
    for place in PLACES.iter().chain(&more).copied() {
        for (lambda, tree) in LAMBDAS_IN_LAMBDAS {
            wrong.extend(differs_by(place, lambda, "1", |_| Vec::new()));
            let root = check(place.0, &place.1.replace('§', lambda)).root();
            let read = root
                .descendants()
                .find(|node| node.kind() == SyntaxKind::LAMBDA_EXPR && node.text() == lambda);
            let read = read.map(|node| shape(&node));
            if read.as_deref() != Some(tree) {
                wrong.push(format!("{lambda:?} in {:?}\n  {read:?}", place.1));
            }
        }
    }
    assert_none(
        &wrong,
        (PLACES.len() + more.len()) * LAMBDAS_IN_LAMBDAS.len(),
    );
}

/// "`(High < low > b)` is two comparisons", since `low` can't be a type, and no name follows it.
#[test]
fn a_value_in_parentheses_is_no_lambdas_parameter() {
    let values = [
        "(a)",
        "(A)",
        "(a.b)",
        "(a - b) > c",
        "(a) - b > c",
        "(High < low > b)",
        "(Level.High < low > b)",
        "(a < b)",
        "((a))",
        "(a) ?? b",
        "(a ?? b).c",
        "(a).f((b), (c))",
        "(a is B)",
    ];
    assert_correct(&values, &PLACES);
}

#[test]
fn the_trees_of_lambdas_and_the_statements_below_them() {
    let input = concat!(
        "() => void f = () => g()\n",
        "(number) => number h = (number a) => a * 2\n",
        "l.each((Todo t) => { g(t) })\n",
        "x = (number a) => a\n",
        "(b).c()\n",
        "x = l.map((Todo t) => t.title)\n",
        "Todo t = a\n",
        "after(1s) { g() }\n",
    );
    assert_parse("lambdas_above_statements", Entry::Body, input, &[]);
}
