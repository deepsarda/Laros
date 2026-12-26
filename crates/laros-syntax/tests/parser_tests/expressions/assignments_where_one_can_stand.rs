//! A `=` in a lambda's body, on a line of its own or over two lines gives something a value, and has no
//! error. After any other value it's a mistake (`S173`), which the examples in `programs/mistakes` hold.

use crate::{Entry, assert_parse};

/// "Assignment isn't an expression. It's a statement", and a lambda's body can be one.
#[test]
fn an_assignment_where_one_can_stand_is_no_error() {
    let input = concat!(
        "f(() => a = 1)\n",
        "f(() => a += 1, b)\n",
        "f((number n) => a.b = n)\n",
        "f(c: () => a[0] = 1)\n",
        "x = () => a = 1\n",
        "x = Todo { b: () => a = 1 }\n",
        "x = { \"b\": () => a = 1 }\n",
        "if (f(() => a = b)) { a = 1 }\n",
        "while (a == b) { a -= 1 }\n",
        "x = y\n",
        "z = 1\n",
        "x\n  = 1\n",
    );
    assert_parse("assignments_where_one_can_stand", Entry::Body, input, &[]);
    assert_parse(
        "assignments_in_a_tags_handlers",
        Entry::Content,
        "<button on:click=@{() => a = 1} disabled=@{a == 1}>x</button>\n",
        &[],
    );
}

/// A value ends with its line, also that of an `assert`, so what stands below is a statement of its own.
#[test]
fn an_assignment_below_a_whole_value_is_a_statement_of_its_own() {
    let input = concat!(
        "test \"a\" {\n",
        "  assert e\n",
        "  x = 1\n",
        "  assert (e)\n",
        "  x = 1\n",
        "  assert a && (b)\n",
        "  x = 1\n",
        "  y = a && (b)\n",
        "  x = 1\n",
        "}\n",
    );
    assert_parse("assignments_below_whole_values", Entry::File, input, &[]);
}
