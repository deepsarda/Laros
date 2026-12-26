//! `xs[]` and `()`, where a value goes. The first line of the message is about the two brackets, so
//! they're what's marked (docs/errors.md → What an error looks like).

use laros_diagnostics::messages::S065;

use super::{Fix, assert_all_right, wrong_errors};
use crate::{Entry, check};

/// Only the reader knows which item it is.
#[test]
fn square_brackets_with_nothing_in_them_are_marked_behind_a_value() {
    let cases = [
        (Entry::Body, "x = xs«[]»\ny = 2\n"),
        (Entry::Body, "x = xs«[ ]»\ny = 2\n"),
        (Entry::Body, "x = xs«[]».name\ny = 2\n"),
        (Entry::Body, "x = xs[0]«[]»\ny = 2\n"),
        (Entry::Body, "x = f(a)«[]»\ny = 2\n"),
        (Entry::Body, "f(xs«[]», 1)\ny = 2\n"),
        (Entry::Body, "if (xs«[]») { g() }\ny = 2\n"),
        (Entry::Body, "x = \"hi @{xs«[]»} there\"\ny = 2\n"),
        (Entry::Content, "<p>@{xs«[]»}</p>\n<p>b</p>"),
        (Entry::Content, "<p title=@{xs«[]»}>a</p>\n<p>b</p>"),
    ];
    let says = S065::Index {}.into();
    assert_all_right(cases.map(|(entry, text)| wrong_errors(entry, text, &says, Fix::No)));
}

/// What was meant may be a group, a lambda or nothing, so there's no fix.
#[test]
fn parentheses_with_nothing_in_them_are_marked_where_a_value_goes() {
    let cases = [
        (Entry::Body, "x = «()»\ny = 2\n"),
        (Entry::Body, "x = «( )»\ny = 2\n"),
        (Entry::Body, "x = «()» + 1\ny = 2\n"),
        (Entry::Body, "x = 1 + «()»\ny = 2\n"),
        (Entry::Body, "return «()»\n"),
        (Entry::Body, "x = [«()», 1]\ny = 2\n"),
        (Entry::Body, "x = \"hi @{«()»} there\"\ny = 2\n"),
        (Entry::Content, "<p>@{«()»}</p>\n<p>b</p>"),
        (Entry::Body, "f(1, «()»)\ny = 2\n"),
        (Entry::Body, "f(«()»)\ny = 2\n"),
        (Entry::Body, "x = a.f(«()»)\ny = 2\n"),
    ];
    let says = S065::Parentheses {}.into();
    assert_all_right(cases.map(|(entry, text)| wrong_errors(entry, text, &says, Fix::No)));
}

/// The correct code that looks most like them.
#[test]
fn an_empty_list_a_call_without_values_and_a_lambda_without_parameters_are_right() {
    let cases = [
        (Entry::Body, "x = []\n"),
        (Entry::Body, "f([])\n"),
        (Entry::Body, "x = xs[0]\n"),
        (Entry::Body, "x = xs[ys[0]]\n"),
        (Entry::Body, "f()\n"),
        (Entry::Body, "f( )\n"),
        (Entry::Body, "x = f()()\n"),
        (Entry::Body, "x = f()[0]()\n"),
        (Entry::Body, "x = () => g()\n"),
        (Entry::Body, "f(() => g())\n"),
        (Entry::Body, "f(1, () => { g() })\n"),
        (Entry::Body, "() => void x = () => g()\n"),
        (Entry::File, "function void f() { }\n"),
        (Entry::File, "function void f(() => void g) { g() }\n"),
    ];
    for (entry, text) in cases {
        assert_eq!(check(entry, text).diags, [], "{text:?}");
    }
}
