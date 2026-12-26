//! Every required expression that isn't written is exactly one error, right behind the token
//! before it (docs/errors.md → What an error looks like; Language specification → How to read
//! this specification → Grammar notation; Compiler → 10. The front end → The parser → Its
//! method, its two failing cases), and nothing cascades from it.

use laros_diagnostics::{
    NoteId,
    messages::{S065, S066, S087},
};

use crate::{Entry, assert_errors, assert_tree, at, diag};

macro_rules! missing_value {
    ($($name:ident: $message:expr, $input:literal, behind $before:literal;)*) => {$(
        #[test]
        fn $name() {
            let input: &str = $input;
            let behind = at(input, $before, 0).end;
            assert_errors(
                Entry::File,
                input,
                &[diag($message, behind..behind, "")],
            );
        }
    )*};
}

missing_value! {
    an_if_with_no_condition: S066 { word: "if" },
        "function void f() {\n  if () {}\n}\n", behind "if (";
    a_while_with_no_condition: S066 { word: "while" },
        "function void f() {\n  while () {}\n}\n", behind "while (";
    a_for_with_nothing_after_of: S065 { sign: "of", what: NoteId::MissingValue },
        "function void f(List<number> xs) {\n  for (number x of ) {}\n}\n", behind "x of";
    a_declaration_ending_at_its_equals_sign: S065 { sign: "=", what: NoteId::MissingValue },
        "function void f() {\n  number x =\n}\n", behind "x =";
    an_assignment_ending_at_its_equals_sign: S065 { sign: "=", what: NoteId::MissingValue },
        "function void f() {\n  x = \n}\n", behind "x =";
    a_match_with_no_value: S087 { word: "match" },
        "function void f() {\n  y = match () {\n    _ => 1\n  }\n}\n", behind "match (";
    a_plus_at_a_line_end_before_a_closing_brace: S065 { sign: "+", what: NoteId::MissingValue },
        "function void f() {\n  number x = a +\n}\n", behind "a +";
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_missing_values() {
    for (name, entry, input) in [
        (
            "a_while_with_no_condition",
            Entry::File,
            "function void f() {\n  while () {}\n}\n",
        ),
        (
            "a_match_with_no_value",
            Entry::File,
            "function void f() {\n  y = match () {\n    _ => 1\n  }\n}\n",
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
