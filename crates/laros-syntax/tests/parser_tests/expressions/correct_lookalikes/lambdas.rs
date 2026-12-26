//! Lambdas as Laros writes them: "every parameter is a type and a name", in parentheses, then `=>`, then
//! "one expression, one assignment, or a block" (Language specification → Expressions → Lambdas). And
//! values in parentheses, which no `=>` follows.

use super::{PLACES, assert_correct};
use crate::{Entry, assert_parse};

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
