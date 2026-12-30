//! `asserts it is Dog` in a binding file: such a function gives nothing, and throws if it isn't one. `it is Dog` gives a
//! yes or no.

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

const CHECKS: &str = r#"
export interface Dog { name: string }
export function assertDog(it: unknown): asserts it is Dog {}
export function assertThere(it: unknown): asserts it {}
export function isDog(it: unknown): it is Dog { return true; }
export class Kennel { assertOpen(): asserts this is Kennel {} isOpen(): this is Kennel { return true; } }
"#;

/// A row is a whole function `work`.
const WORK: InProject<'static> = InProject {
    path: "lib/work.lr",
    item: "work",
    before: "import { assertDog, assertThere, isDog, Kennel } from \"~/bindings/checks.ts\"",
    after: "",
    beside: &[("bindings/checks.ts", CHECKS)],
    without_a_type: &[],
};

#[test]
fn a_function_that_asserts_something_gives_nothing() {
    WORK.assert_types(&[
        (
            "function Result<void, JsError> work(JsValue it) { return assertDog(it) }",
            &["it: JsValue", "assertDog(it): Result<void, JsError>"],
        ),
        (
            "function Result<void, JsError> work(JsValue it) { return assertThere(it) }",
            &["it: JsValue", "assertThere(it): Result<void, JsError>"],
        ),
        (
            "function Result<void, JsError> work(Kennel kennel) { return kennel.assertOpen() }",
            &[
                "kennel: Kennel",
                "kennel.assertOpen(): Result<void, JsError>",
            ],
        ),
        (
            "function Result<boolean, JsError> work(JsValue it) { return isDog(it) }",
            &["it: JsValue", "isDog(it): Result<boolean, JsError>"],
        ),
        (
            "function Result<boolean, JsError> work(Kennel kennel) { return kennel.isOpen() }",
            &[
                "kennel: Kennel",
                "kennel.isOpen(): Result<boolean, JsError>",
            ],
        ),
    ]);
    WORK.assert_mistakes(vec![(
        "function Result<boolean, JsError> work(JsValue it) { return «assertDog(it)» }",
        does_not_fit("Result<void, JsError>", "Result<boolean, JsError>").into(),
        "function Result<boolean, JsError> work(JsValue it) { return isDog(it) }",
    )]);
}
