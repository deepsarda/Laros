//! Go's and Python's `:=` in a value's place declares a variable there, and Laros declares it "on a
//! line of its own" (Language specification → Expressions, rule 2). So that line, written above, and
//! the variable in its place leave no error, and the variable is known below the mistake: "One
//! mistake gives one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors).

use laros_diagnostics::Code;

use crate::advice_put_into_the_program::{Advised, assert_advice_works};
use crate::{assert_errors, error, unknown};

const PATH: &str = "lib/a.lr";

#[test]
fn the_declaration_a_colon_equals_is_told_to_write_works_on_the_line_above() {
    let in_a_body = concat!(
        "record R { number b }\n",
        "function number one(number n) { return n }\n",
        "function void f(boolean ready) {\n",
        "  mut R r = R { b: one(1) }\n",
        "  mut List<number> l = [1]\n",
        "  §\n",
        "  log.info(ready, r.b, l)\n",
        "}\n",
    );
    let returned = "function number f() {\n  §\n}\n";
    let rows = [
        (
            in_a_body,
            "number y = x := 1\n  log.info(y)",
            "number x = 1",
            "number x = 1\n  number y = x\n  log.info(y)",
        ),
        (
            in_a_body,
            "log.info((x := true))",
            "boolean x = true",
            "boolean x = true\n  log.info(x)",
        ),
        (
            in_a_body,
            "log.info([x := \"b\"])",
            "string x = \"b\"",
            "string x = \"b\"\n  log.info([x])",
        ),
        (
            in_a_body,
            "log.info((x := [1, 2]))",
            "List<number> x = [1, 2]",
            "List<number> x = [1, 2]\n  log.info(x)",
        ),
        (
            in_a_body,
            "log.info((x := one(1)))",
            "string x = …",
            "number x = one(1)\n  log.info(x)",
        ),
        (
            in_a_body,
            "log.info(if (ready) x := 1 else 2)",
            "number x = 1",
            "number x = 1\n  log.info(if (ready) x else 2)",
        ),
        (
            in_a_body,
            "log.info((r.b := 1))",
            "r.b",
            "r.b = 1\n  log.info(r.b)",
        ),
        (
            in_a_body,
            "log.info((l[0] := 1))",
            "l[0]",
            "l[0] = 1\n  log.info(l[0])",
        ),
        (
            returned,
            "return x := 1",
            "number x = 1",
            "number x = 1\n  return x",
        ),
    ]
    .map(|(text, written, advice, followed)| Advised {
        place: (PATH, text),
        written,
        advice,
        followed,
    });
    assert_advice_works(&rows);
}

/// Asserts that `code`, in a function's body, has the one error of its `«:=»`, whose advice declares
/// `name`, and then `others`.
#[track_caller]
fn assert_one_error(code: &str, name: &str, others: &[crate::Expected]) {
    let source = format!(
        "function string? next() {{ return null }}\nfunction void f(boolean ready) {{\n  {code}\n  log.info(ready)\n}}\n"
    );
    let mut expected = vec![error(
        Code::S173,
        "an assignment has no value of its own, so nothing can use it here",
        &format!(
            "Write it on a line of its own with its type, like `string {name} = …`, and use `{name}` here."
        ),
    )];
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
        assert_one_error(code, "line", &[]);
    }
}

#[test]
fn a_name_declared_nowhere_is_still_an_error_beside_a_colon_equals() {
    assert_one_error(
        "if ((line «:=» next()) != null) { log.info(«nope») }",
        "line",
        &[unknown("nope", None)],
    );
}
