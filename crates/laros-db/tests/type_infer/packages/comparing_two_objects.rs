//! "Refs and other handles, JavaScript objects … don't support `==`", and "`same(a, b)` checks whether two functions, refs
//! or JavaScript objects are the same object" (Language specification → Expressions → Comparison and equality, rule 4).

use laros_diagnostics::messages::T011;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::DRAW;

/// Two objects of one type of a package, and one of another. The same of the browser's.
const OBJECTS: InProject<'static> = InProject {
    before: "\
import Chart from \"chart-kit\"
function void draw(Chart chart, Chart other, Chart? last, Chart.Bar bar, dom.HTMLElement box, dom.HTMLInputElement input, dom.Event event) {",
    after: "}\n",
    ..DRAW
};

fn never(op: &'static str, what: &'static str) -> Says {
    T011::EqualsNever { op, what }.into()
}

#[test]
fn two_objects_are_compared_with_same() {
    OBJECTS.assert_mistakes(vec![
        (
            "boolean equal = «chart == other»",
            never("==", "`Chart` values"),
            "boolean equal = same(chart, other)",
        ),
        (
            "boolean equal = «box != input»",
            never("!=", "`dom.HTMLElement` values"),
            "boolean equal = !same(box, input)",
        ),
        // One of them may be missing.
        (
            "boolean equal = «last == chart»",
            never("==", "`Chart` values"),
            "boolean equal = same(last, chart)",
        ),
        (
            "if («event.target != input») { log.info(\"a\") }",
            never("!=", "`dom.EventTarget` values"),
            "if (!same(event.target, input)) { log.info(\"a\") }",
        ),
    ]);
}

/// Another type wouldn't help, since `==` takes no object at all.
#[test]
fn two_objects_of_different_types_are_the_same_mistake() {
    OBJECTS.assert_mistakes(vec![
        (
            "boolean equal = «chart == bar»",
            never("==", "`Chart` values"),
            "boolean equal = chart.width == bar.value",
        ),
        (
            "boolean equal = «input == chart»",
            never("==", "`dom.HTMLInputElement` values"),
            "boolean equal = input.id == chart.title",
        ),
    ]);
}

#[test]
fn an_object_that_can_be_missing_is_tested_for_null() {
    OBJECTS.assert_right(&[
        "boolean missing = last == null",
        "if (event.target != null) { log.info(\"a\") }",
    ]);
}

/// One side is no object, so it's the types that don't fit.
#[test]
fn an_object_and_a_plain_value_do_not_fit_each_other() {
    OBJECTS.assert_mistakes(vec![(
        "boolean equal = «input == \"tea\"»",
        T011::Comparison {
            op: "==",
            left: "dom.HTMLInputElement",
            right: "string",
        }
        .into(),
        "boolean equal = input.value == \"tea\"",
    )]);
}
