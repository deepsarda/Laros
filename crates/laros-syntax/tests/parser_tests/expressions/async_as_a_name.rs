//! JavaScript's `async` is no keyword of Laros, so a value may have the name (Language specification →
//! Lexical structure → Operators and punctuation).

use crate::{Entry, assert_parse};

#[test]
fn async_with_no_lambda_after_it_on_its_line_is_a_name() {
    assert_parse(
        "async_as_a_value",
        Entry::Body,
        "x = async (a)\nx = async(a, b)\nx = async\n(number a) => a\nasync\nasync = async + 1\n",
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
