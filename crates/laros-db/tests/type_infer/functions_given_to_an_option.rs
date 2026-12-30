//! A lambda given where a function is taken: it's read with that function's types also where there may be none, and it
//! takes nothing where a `void` would be passed.

use laros_diagnostics::messages::T010;

use crate::rows_in_a_project::InProject;

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.lr",
    item: "show",
    before: "\
union Light = Shade | HalfSun | Sun
function void grow((() => Light)? choose = null, ((string) => void)? onPick = null) { }
function string told<T>(Result<T, string> saved, string say(T value)) {
  return match (saved) { Ok(value) => say(value); Err(text) => text }
}
function void show(Result<void, string> done, Result<number, string> counted) {",
    after: "}",
    beside: &[],
    without_a_type: &["log"],
};

/// "Given to a parameter whose function type has a known return type, it has that return type, and its body is read
/// against it" (Language specification → Expressions → Lambdas), also for an option that's `null` when it's left out.
#[test]
fn an_option_that_may_be_null_reads_a_lambda_with_its_types() {
    IN_SHOW.assert_types(&[
        (
            "grow(choose: () => Shade)",
            &[
                "Shade: Light",
                "() => Shade: () => Light",
                "grow(choose: () => Shade): void",
            ],
        ),
        (
            "grow(choose: null, onPick: (string name) => { log.info(\"picked\", name: name) })",
            &[
                "null: (() => Light)?",
                "\"picked\": string",
                "name: string",
                "log.info(\"picked\", name: name): void",
                "(string name) => { log.info(\"picked\", name: name) }: (string) => void",
                "grow(choose: null, onPick: (string name) => { log.info(\"picked\", name: name) }): void",
            ],
        ),
    ]);
    IN_SHOW.assert_mistakes(vec![
        (
            "grow(choose: () => «\"Shade\"»)",
            T010::CaseAsText {
                case: "Shade",
                r#union: "Light",
            }
            .into(),
            "grow(choose: () => Shade)",
        ),
        (
            "grow(onPick: (number «name») => { log.info(\"picked\", name: name) })",
            T010::LambdaParam {
                name: "name",
                written: "number",
                given: "string",
            }
            .into(),
            "grow(onPick: (string name) => { log.info(\"picked\", name: name) })",
        ),
    ]);
}

/// "`void` isn't a type that a variable, a field or a parameter can have" (Types → void and never). So where a type
/// parameter is `void`, the function that takes one takes nothing.
#[test]
fn a_function_without_parameters_goes_where_a_void_would_be_passed() {
    IN_SHOW.assert_types(&[
        (
            "string text = told(done, () => \"Saved\")",
            &[
                "done: Result<void, string>",
                "\"Saved\": string",
                "() => \"Saved\": () => string",
                "told(done, () => \"Saved\"): string",
            ],
        ),
        (
            "string text = told(counted, (number n) => \"@{n} saved\")",
            &[
                "counted: Result<number, string>",
                "n: number",
                "\"@{n} saved\": string",
                "(number n) => \"@{n} saved\": (number) => string",
                "told(counted, (number n) => \"@{n} saved\"): string",
            ],
        ),
    ]);
    // A `number` is passed here, and a function says so, also when it doesn't use it.
    IN_SHOW.assert_mistakes(vec![(
        "string text = told(counted, «() => \"Saved\"»)",
        T010::LambdaParamCount {
            found: "no arguments",
            given: "1 argument",
        }
        .into(),
        "string text = told(counted, (number n) => \"Saved\")",
    )]);
}
