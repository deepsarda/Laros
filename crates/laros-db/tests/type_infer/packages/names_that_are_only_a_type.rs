//! `ErrorResponse()`: "the name of an interface or an alias from a package" is no value (Language specification →
//! Expressions → Type names as values). `laros add` saves a type and a value of one name side by side, so a name without
//! a `value` is only a type.

use laros_diagnostics::messages::T010;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::{CHART_KIT, DRAW};

const KITS: InProject<'static> = InProject {
    before: "\
import { Resend, ErrorResponse } from \"resend\"
import { Tone } from \"paint-kit\"
import Fuse from \"fuse.js\"
import { FuseResult as Found } from \"fuse.js\"
import { ChartError } from \"chart-kit\"",
    beside: &[
        (".laros/npm/resend.json", include_str!("resend.json")),
        (".laros/npm/paint-kit.json", include_str!("paint-kit.json")),
        (".laros/npm/fuse.js.json", include_str!("fuse.js.json")),
        CHART_KIT,
    ],
    ..DRAW
};

fn is_a_type(name: &str) -> Says {
    T010::TypeForAValue { name }.into()
}

#[test]
fn a_name_that_a_package_exports_as_a_type_only_is_no_value() {
    KITS.assert_mistakes(vec![
        (
            "function Result<ErrorResponse, JsError> draw() { return «ErrorResponse»() }",
            is_a_type("ErrorResponse"),
            "function Result<Resend, JsError> draw() { return Resend(\"key\") }",
        ),
        (
            "function string draw(ErrorResponse error) { return «ErrorResponse».message }",
            is_a_type("ErrorResponse"),
            "function string draw(ErrorResponse error) { return error.message }",
        ),
        (
            "function Tone draw(Tone tone) { return «Tone» }",
            is_a_type("Tone"),
            "function Tone draw(Tone tone) { return tone }",
        ),
        // By the name that this file gives it.
        (
            "function string draw(Found<string> found) { return «Found».item }",
            is_a_type("Found"),
            "function string draw(Found<string> found) { return found.item }",
        ),
    ]);
}

#[test]
fn a_class_of_a_package_is_a_value_and_a_type() {
    KITS.assert_right(&[
        "function boolean draw(JsError e) { return e.thrown is ChartError }",
        "function Result<Fuse<string>, JsError> draw(List<string> names) { return Fuse(names) }",
    ]);
}
