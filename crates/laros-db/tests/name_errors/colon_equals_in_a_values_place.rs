//! Go's and Python's `:=` in a value's place declares a variable there. The variable is known below the
//! mistake: "One mistake gives one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on
//! errors).

use laros_diagnostics::messages::S173;

use crate::{assert_errors, error, unknown_or_text};

const PATH: &str = "lib/a.lr";

/// Asserts that `code`, in a function's body, has the one error of its `«:=»`, and then `others`.
#[track_caller]
fn assert_one_error(code: &str, others: &[crate::Expected]) {
    let source = format!(
        "function string? next() {{ return null }}\nfunction void f(boolean ready) {{\n  {code}\n  log.info(ready)\n}}\n"
    );
    let mut expected = vec![error(S173::InsideAValue {})];
    expected.extend_from_slice(others);
    assert_errors(&[(PATH, &source)], &expected);
}

/// Python's loop over what's read, and Go's and Python's test of what's found.
#[test]
fn a_variable_a_colon_equals_declares_in_a_values_place_is_known_after_it() {
    for code in [
        "while ((line «:=» next()) != null) { log.info(line) }",
        "if ((line «:=» next()) != null) { log.info(line) }",
        "if ((line «:=» next()) != null && line != \"\") { log.info(line) }",
        "if ((line «:=» next()) == null) { return }\n  log.info(line)",
        "log.info((line «:=» next()))\n  log.info(line)",
        "log.info([line «:=» next(), line])",
        "string? a = line «:=» next()\n  log.info(a, line)",
    ] {
        assert_one_error(code, &[]);
    }
}

#[test]
fn a_name_declared_nowhere_is_still_an_error_beside_a_colon_equals() {
    assert_one_error(
        "if ((line «:=» next()) != null) { log.info(«nope») }",
        &[unknown_or_text("nope")],
    );
}
