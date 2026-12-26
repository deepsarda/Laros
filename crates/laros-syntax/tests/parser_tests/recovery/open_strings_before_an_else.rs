//! A string left open in a block that closes on its line, before the `else` of its `if`:
//! `if (a) { log.info("x) } else {`. The string's text goes on to the end of its line, so the `else` is in
//! it, and its error is the one there. The `}` of that `else` is left over below.

use crate::Entry::File;
use crate::assert_errors;
use crate::recovery::open_strings_in_brackets::left_open;
use crate::recovery::stray_closers::brace_closes_nothing;

#[test]
fn a_string_left_open_before_an_else_and_the_brace_of_that_else_are_the_two_errors() {
    let input = concat!(
        "function void f(boolean a) {\n",
        "  if (a) { log.info(\"x) } else {\n",
        "    b()\n",
        "  }\n",
        "  c()\n",
        "}\n",
        "record Below { string s }\n",
    );
    assert_errors(
        File,
        input,
        &[left_open(input, 0), brace_closes_nothing(File, input, 2)],
    );
}
