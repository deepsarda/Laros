//! Every required expression that isn't written is exactly one error, right behind the token
//! before it (docs/errors.md → What an error looks like; Language specification → How to read
//! this specification → Grammar notation; Compiler → 10. The front end → The parser → Its
//! method, its two failing cases), and nothing cascades from it.

use laros_diagnostics::Code;

use crate::{Entry, assert_parse, at, diag};

macro_rules! missing_value {
    ($($name:ident: $code:ident, $input:literal, behind $before:literal, $message:literal, $fix:literal;)*) => {$(
        #[test]
        fn $name() {
            let input: &str = $input;
            let behind = at(input, $before, 0).end;
            assert_parse(
                stringify!($name),
                Entry::File,
                input,
                &[diag(Code::$code, behind..behind, "", $message, $fix)],
            );
        }
    )*};
}

missing_value! {
    an_if_with_no_condition: S066,
        "function void f() {\n  if () {}\n}\n", behind "if (",
        "a value is missing: `if` tests a condition, and there's none here",
        "Write the condition between the parentheses, like `if (done)`.";
    a_while_with_no_condition: S066,
        "function void f() {\n  while () {}\n}\n", behind "while (",
        "a value is missing: `while` tests a condition, and there's none here",
        "Write the condition between the parentheses, like `while (done)`.";
    a_for_with_nothing_after_of: S065,
        "function void f(List<number> xs) {\n  for (number x of ) {}\n}\n", behind "x of",
        "a value is missing after `of`",
        "Write the value, or remove the `of`.";
    a_declaration_ending_at_its_equals_sign: S065,
        "function void f() {\n  number x =\n}\n", behind "x =",
        "a value is missing after `=`",
        "Write the value, or remove the `=`.";
    an_assignment_ending_at_its_equals_sign: S065,
        "function void f() {\n  x = \n}\n", behind "x =",
        "a value is missing after `=`",
        "Write the value, or remove the `=`.";
    a_match_with_no_value: S087,
        "function void f() {\n  y = match () {\n    _ => 1\n  }\n}\n", behind "match (",
        "a value is missing: `match` tests a value, and there's none here",
        "Write the value between the parentheses, like `match (status)`.";
    a_plus_at_a_line_end_before_a_closing_brace: S065,
        "function void f() {\n  number x = a +\n}\n", behind "a +",
        "a value is missing after `+`",
        "Write the value, or remove the `+`.";
}
