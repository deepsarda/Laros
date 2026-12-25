//! `if (s is Circle found) { … }`, as C# and Java name the tested value, is one error: "a pattern can't
//! follow `is`" (Language specification → Expressions → is, rule 1). The name counts as declared from
//! there on, so its uses add none: "One mistake gives one message" (Compiler → 12. Diagnostics → What
//! stops a flood of follow-on errors). A name that nothing declares is reported beside it as ever.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, unknown};

const SHAPES: &str = "record Circle { number r }\nrecord Square { number r }\nunion Shape = type Circle | type Square\n";

fn no_pattern() -> Expected {
    error(
        Code::S170,
        "a pattern can't follow `is`",
        "To look inside a case, use `match`. To compare with a whole value, use `==`.",
    )
}

/// Asserts the errors of a file with `rest` below the shapes.
#[track_caller]
fn assert_beside_the_shapes(rest: &str, expected: &[Expected]) {
    println!("{rest}");
    assert_errors(&[("lib/a.lr", &format!("{SHAPES}{rest}\n"))], expected);
}

/// Bodies of a function with a shape `s`, which test it with a name for it, `«§»`, and use that name.
const BODIES: [&str; 9] = [
    "if (s is Circle«§») { return found.r }\n  return 1",
    "if (s is Circle«§» && found.r > 1) { return found.r }\n  return 1",
    "if (!(s is Circle«§»)) { return 1 }\n  return found.r",
    "if (s is Circle«§») { log.info(\"a\") }\n  return found.r",
    "if (s is Circle«§») { return 1 } else { return found.r }",
    "if (s is Circle«§») { return [1].map((number n) => n + found.r).length }\n  return 1",
    "while (s is Circle«§») { log.info(\"@{found.r}\") }\n  return 1",
    "return if (s is Circle«§») found.r else 1",
    "boolean b = s is Circle«§»\n  return if (b) found.r else 1",
];

fn function_with(body: &str) -> String {
    format!("function number area(Shape s) {{\n  {body}\n}}")
}

#[test]
fn a_name_after_a_tested_type_is_one_error_and_known_in_the_rest_of_the_function() {
    for body in BODIES {
        // The blank before the name is no part of the error.
        let body = function_with(&body.replace("«§»", " «found»"));
        assert_beside_the_shapes(&body, &[no_pattern()]);
    }
}

#[test]
fn the_same_uses_are_errors_where_no_name_stands_after_the_type() {
    for body in BODIES {
        let body = body.replace("«§»", "").replace("found", "«found»");
        let uses = body.matches('«').count();
        let expected = vec![unknown("found", None); uses];
        assert_beside_the_shapes(&function_with(&body), &expected);
    }
}

#[test]
fn the_names_in_a_cases_fields_are_known_too() {
    for (test, value) in [
        ("s is Circle«(found)»", "found"),
        ("s is Circle«(found) whole»", "found + whole.r"),
        ("s is Circle«(other, found)»", "found + other"),
        ("s is Circle «{ r: 1 } found»", "found.r"),
        ("s is Circle | Square «found»", "found.r"),
    ] {
        let body = format!("if ({test}) {{ return {value} }}\n  return 1");
        assert_beside_the_shapes(&function_with(&body), &[no_pattern()]);
    }
}

#[test]
fn a_name_after_an_instanceof_or_an_is_not_is_known_too() {
    let instanceof = error(
        Code::S149,
        "Laros has no `instanceof`",
        "Write `is` instead.",
    )
    .rewritten_as("is");
    assert_beside_the_shapes(
        &function_with("if (s «instanceof»\n    Circle «found») { return found.r }\n  return 1"),
        &[instanceof, no_pattern()],
    );
    let is_not = error(
        Code::S149,
        "Laros has no `is not Circle found`",
        "Write `!(s is Circle)`.",
    );
    assert_beside_the_shapes(
        &function_with("if (s «is not Circle found») { return 1 }\n  return found.r"),
        &[is_not],
    );
}

#[test]
fn a_name_after_a_tested_type_is_known_in_a_components_markup() {
    let area = concat!(
        "import { Circle, Shape } from \"../lib/a\"\n",
        "component Area(Shape s) {\n",
        "  if (s is Circle «found») { <p>@{found.r}</p> }\n",
        "  <p class:big=@{s is Circle «round» && round.r > 9}>a</p>\n",
        "}\n",
    );
    assert_errors(
        &[("lib/a.lr", SHAPES), ("components/area.component.lr", area)],
        &[no_pattern(), no_pattern()],
    );
}

/// Only where the name may be used: another function has never heard of it, and neither has a line above.
#[test]
fn the_name_is_unknown_outside_its_function_and_above_the_test() {
    assert_beside_the_shapes(
        concat!(
            "function number area(Shape s) {\n",
            "  log.info(\"@{«found».r}\")\n",
            "  if (s is Circle «found») { return found.r }\n",
            "  return 1\n",
            "}\n",
            "function number other() { return «found».r }",
        ),
        &[unknown("found", None), no_pattern(), unknown("found", None)],
    );
}

#[test]
fn a_misspelling_of_the_name_is_an_error_that_names_it() {
    assert_beside_the_shapes(
        &function_with("if (s is Circle «found») { return «foudn».r }\n  return 1"),
        &[no_pattern(), unknown("foudn", Some("found"))],
    );
}

/// "What the advice already writes is no error of its own": without the name, none is declared twice.
#[test]
fn a_name_that_another_declaration_has_adds_no_error() {
    assert_beside_the_shapes(
        concat!(
            "function number area(Shape s, number found) {\n",
            "  if (s is Circle «found») { return found }\n",
            "  return found\n",
            "}",
        ),
        &[no_pattern()],
    );
    assert_beside_the_shapes(
        &function_with(
            "if (s is Circle «found») { return found.r }\n  number found = 2\n  return found",
        ),
        &[no_pattern()],
    );
    assert_beside_the_shapes(
        &function_with(
            "if (s is Circle «found») { return found.r }\n  if (s is Square «found») { return found.r }\n  return 1",
        ),
        &[no_pattern(), no_pattern()],
    );
}
