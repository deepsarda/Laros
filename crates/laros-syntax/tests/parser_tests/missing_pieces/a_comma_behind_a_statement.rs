//! A `,` behind a statement, on its line. JavaScript joins two things to do with it, and Python several
//! values. Between two things to do, the fix puts a `;` in its place.

use laros_diagnostics::Message;
use laros_diagnostics::messages::S067;

use super::{Fix, assert_all_right, wrong_errors};
use crate::{Entry, check};

/// Each with what the fix makes of it.
#[test]
fn a_comma_between_two_things_to_do_is_marked_and_the_fix_writes_a_semicolon() {
    let cases = [
        ("f()«,» g()\ny = 2\n", "f(); g()\ny = 2\n"),
        ("f(a)«,» b.g(1)", "f(a); b.g(1)"),
        ("a = 1«,» b = 2\ny = 2\n", "a = 1; b = 2\ny = 2\n"),
        ("a += 1«,» f()\ny = 2\n", "a += 1; f()\ny = 2\n"),
        ("f()«,» a[0] = 1\ny = 2\n", "f(); a[0] = 1\ny = 2\n"),
        (
            "f()«,» g() <!-- a note -->\ny = 2\n",
            "f(); g() <!-- a note -->\ny = 2\n",
        ),
    ];
    let says = S067::Comma {}.into();
    assert_all_right(
        cases.map(|(text, fixed)| wrong_errors(Entry::Body, text, &says, Fix::To(fixed))),
    );
}

#[test]
fn a_comma_between_two_things_to_do_on_a_lambdas_line_is_marked() {
    let text = "x = () => { f()«,» g() }\ny = 2\n";
    let says = S067::Comma {}.into();
    assert_all_right([wrong_errors(Entry::Body, text, &says, Fix::Any)]);
}

/// Only the reader knows whether it's a list, a record or one of the two.
#[test]
fn a_comma_between_two_values_is_marked_and_has_no_fix() {
    let cases = [
        "return a«,» b\n",
        "return f()«,» g()\n",
        "return 1«,» \"b\"\n",
        "x = 1«,» 2\ny = 2\n",
        "x = f(a)«,» b\ny = 2\n",
    ];
    let says: Message = S067::CommaBetweenValues {}.into();
    assert_all_right(cases.map(|text| wrong_errors(Entry::Body, text, &says, Fix::No)));
}

/// The correct code that looks most like them.
#[test]
fn a_comma_in_brackets_and_a_semicolon_between_two_statements_are_right() {
    let cases = [
        "return [a, b]\n",
        "return f(a, b)\n",
        "return Size { width: a, height: b }\n",
        "x = [\n  1,\n  2,\n]\ny = 2\n",
        "f(); g()\n",
        "f();\ng()\n",
        "a = 1; b = 2\n",
        "a = f(1, 2); b = [1, 2]\n",
        "x = match (a) { 1 | 2 => f(); _ => g() }\n",
    ];
    for text in cases {
        assert_eq!(check(Entry::Body, text).diags, [], "{text:?}");
    }
}
