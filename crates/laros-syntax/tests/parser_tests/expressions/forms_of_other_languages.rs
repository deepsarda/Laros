//! A case with its fields after an `is`, as other languages write a pattern. It's one error at the fields, and
//! the statements around it stay.

use laros_diagnostics::messages::S170;

use crate::{Diag, Entry, assert_errors, assert_parse, at, check, diag};

/// What the fields `fields` after a case in `input` are reported as.
fn no_pattern_after_is(input: &str, fields: &str) -> Diag {
    let start = at(input, &format!("Circle{fields}"), 0).start + "Circle".len();
    diag(S170 {}, start..start + fields.len(), fields).not_safe("")
}

/// "What follows `is` is a type, or a union's case without its fields. `shape is Circle(r)` is one
/// compile error" (Lexical structure → Operators and punctuation; Expressions → is, rule 1).
#[test]
fn a_case_with_its_fields_after_is_is_one_error_over_the_fields() {
    for (line, fields) in [
        ("x = c is Circle(r)", "(r)"),
        ("x = c is Circle(r) && e", "(r)"),
        ("x = c is Circle(3, 4)", "(3, 4)"),
        ("x = c is Circle(number r)", "(number r)"),
        ("x = c is Circle()", "()"),
        ("x = c is Shape.Circle(r)", "(r)"),
        ("f(c is Circle(r), 2)", "(r)"),
        ("if (c is Circle(r)) { d() }", "(r)"),
        ("while (c is Circle(r)) { d() }", "(r)"),
    ] {
        let input = format!("a()\n{line}\nb()\n");
        assert_eq!(
            check(Entry::Body, &input).diags,
            [no_pattern_after_is(&input, fields)],
            "{input:?}"
        );
    }
}

#[test]
fn the_fields_of_a_case_after_is_are_an_error_node_of_their_own() {
    let input = "if (shape is Circle(r) && r > 2) { d(r) }\nb()\n";
    assert_errors(Entry::Body, input, &[no_pattern_after_is(input, "(r)")]);
    assert_parse(
        "a_case_without_its_fields_after_is",
        Entry::Body,
        "x = plan is Free\nx = (c is Circle) && e\nif (c is Shape.Circle) { d() }\n",
        &[],
    );
}
