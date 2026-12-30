//! How a call of a package's function picks one of its signatures, and what it's given (API reference → 7.3 → Calling
//! package values, tagged strings and callbacks). JavaScript has no names in a call, so an option goes by its place.

use laros_diagnostics::messages::{T013, T015};

use super::{DRAW, mismatch};

#[test]
fn a_call_picks_the_signature_that_its_arguments_fit() {
    DRAW.assert_types(&[
        // By the type of an argument.
        (
            "function Result<number, JsError> draw() { return measure(\"tea\") }",
            &["\"tea\": string", "measure(\"tea\"): Result<number, JsError>"],
        ),
        (
            "function Result<Chart.Size, JsError> draw(Chart chart) { return measure(chart) }",
            &[
                "chart: Chart",
                "measure(chart): Result<Chart.Size, JsError>",
            ],
        ),
        // By how many there are.
        (
            "function Result<string, JsError> draw() { return measure(\"tea\", { kind: \"bar\" }) }",
            &[
                "\"tea\": string",
                "\"bar\": string",
                "{ kind: \"bar\" }: Chart.Options",
                "measure(\"tea\", { kind: \"bar\" }): Result<string, JsError>",
            ],
        ),
        // A class is made by calling its name, and has several constructors.
        (
            "function Result<Chart, JsError> draw() { return Chart(\"here\", { kind: \"bar\" }) }",
            &[
                "\"here\": string",
                "\"bar\": string",
                "{ kind: \"bar\" }: Chart.Options",
                "Chart(\"here\", { kind: \"bar\" }): Result<Chart, JsError>",
            ],
        ),
        (
            "function Result<Chart, JsError> draw(Chart.Options options) { return Chart(options) }",
            &[
                "options: Chart.Options",
                "Chart(options): Result<Chart, JsError>",
            ],
        ),
    ]);
}

/// Where none fits, the error is the first one's.
#[test]
fn a_call_that_no_signature_fits_has_the_error_of_the_first() {
    DRAW.assert_mistakes(vec![
        (
            "function Result<number, JsError> draw() { return measure(«true») }",
            mismatch("boolean", "string"),
            "function Result<number, JsError> draw() { return measure(\"true\") }",
        ),
        (
            "function Result<number, JsError> draw() { return «measure()» }",
            T015::MissingArg {
                callee: "measure",
                name: "text",
            }
            .into(),
            "function Result<number, JsError> draw() { return measure(\"\") }",
        ),
        // Two arguments fit only one of them by their number, so the error is that one's.
        (
            "function Result<string, JsError> draw() { return measure(\"tea\", «\"bar\"») }",
            mismatch("string", "Chart.Options"),
            "function Result<string, JsError> draw() { return measure(\"tea\", { kind: \"bar\" }) }",
        ),
        (
            "function Result<Chart, JsError> draw() { return Chart(«5», { kind: \"bar\" }) }",
            mismatch("number", "string"),
            "function Result<Chart, JsError> draw() { return Chart(\"5\", { kind: \"bar\" }) }",
        ),
    ]);
}

#[test]
fn an_option_of_a_package_goes_by_its_place() {
    DRAW.assert_types(&[
        (
            "function Result<Chart, JsError> draw(Chart chart) { return chart.resize(5) }",
            &[
                "chart: Chart",
                "5: number",
                "chart.resize(5): Result<Chart, JsError>",
            ],
        ),
        (
            "function Result<Chart, JsError> draw(Chart chart) { return chart.resize(5, 3) }",
            &[
                "chart: Chart",
                "5: number",
                "3: number",
                "chart.resize(5, 3): Result<Chart, JsError>",
            ],
        ),
        // An option of JavaScript may be `undefined`, which is Laros's `null`.
        (
            "function Result<string, JsError> draw(number? by) { return darker(\"red\", by) }",
            &[
                "\"red\": string",
                "by: number?",
                "darker(\"red\", by): Result<string, JsError>",
            ],
        ),
        // `...names` takes as many as there are.
        (
            "function Result<Chart, JsError> draw(Chart chart) { return chart.tag().tag(\"a\", \"b\", \"c\") }",
            &[
                "chart: Chart",
                "chart.tag(): Chart",
                "\"a\": string",
                "\"b\": string",
                "\"c\": string",
                "chart.tag().tag(\"a\", \"b\", \"c\"): Result<Chart, JsError>",
            ],
        ),
    ]);
}

#[test]
fn an_argument_of_a_package_has_to_fit_its_parameter() {
    DRAW.assert_mistakes(vec![
        (
            "function Result<Chart, JsError> draw(Chart chart) { return chart.resize(5, «\"3\"») }",
            mismatch("string", "number?"),
            "function Result<Chart, JsError> draw(Chart chart) { return chart.resize(5, 3) }",
        ),
        (
            "function Result<Chart, JsError> draw(Chart chart) { return «chart.resize(5, 3, 1)» }",
            T015::WrongArgCount {
                callee: "resize",
                expected: "2 arguments",
                found: "3",
            }
            .into(),
            "function Result<Chart, JsError> draw(Chart chart) { return chart.resize(5, 3) }",
        ),
        (
            "function Result<Chart, JsError> draw(Chart chart) { return chart.tag(\"a\", «1») }",
            mismatch("number", "string"),
            "function Result<Chart, JsError> draw(Chart chart) { return chart.tag(\"a\", \"1\") }",
        ),
        // In Laros, an option has its name in front.
        (
            "function number wide(number width, number height = 1) { return width * height }\n\
             function number draw() { return wide(5, «3») }",
            T015::OptionByPosition {
                name: "height",
                callee: "wide",
            }
            .into(),
            "function number wide(number width, number height = 1) { return width * height }\n\
             function number draw() { return wide(5, height: 3) }",
        ),
    ]);
}

/// `Series<T>` is made of a `List<T>`, and stays generic (→ How a package's types are read).
#[test]
fn a_type_parameter_of_a_package_is_worked_out_by_the_call() {
    DRAW.assert_types(&[
        (
            "function Result<Series<string>, JsError> draw() { return Series([\"tea\"]) }",
            &[
                "\"tea\": string",
                "[\"tea\"]: List<string>",
                "Series([\"tea\"]): Result<Series<string>, JsError>",
            ],
        ),
        (
            "function Result<number?, JsError> draw(Series<string> names) { return names.with(names.value.length).first() }",
            &[
                "names: Series<string>",
                "names: Series<string>",
                "names.value: string",
                "names.value.length: number",
                "names.with(names.value.length): Series<number>",
                "names.with(names.value.length).first(): Result<number?, JsError>",
            ],
        ),
        (
            "function Result<Series<number>, JsError> draw() { return Series<number>([]) }",
            &[
                "[]: List<number>",
                "Series<number>([]): Result<Series<number>, JsError>",
            ],
        ),
    ]);
    DRAW.assert_mistakes(vec![
        (
            "function Result<Series<number>, JsError> draw() { return Series<number>([«\"tea\"»]) }",
            mismatch("string", "number"),
            "function Result<Series<number>, JsError> draw() { return Series<number>([5]) }",
        ),
        (
            "function Result<Series<number>, JsError> draw(Series<string> names) { return «names.with(\"tea\")» }",
            mismatch("Result<Series<string>, JsError>", "Result<Series<number>, JsError>"),
            "function Result<Series<number>, JsError> draw(Series<string> names) { return names.with(5) }",
        ),
        (
            "function Result<Series<number>, JsError> draw() { return «Series<number, string>([5])» }",
            T013::WrongTypeArgCount {
                callee: "Series",
                expected: "1 type",
                found: "2",
            }
            .into(),
            "function Result<Series<number>, JsError> draw() { return Series<number>([5]) }",
        ),
    ]);
}
