//! A throw of a package arrives as an `Err(JsError)`, and a chain of calls has one `Result` for all of them (API
//! reference → 7.3 → A package call returns a `Result`).

use laros_diagnostics::messages::{T014, T019};

use super::{DRAW, dropped, mismatch, still_in_result};

#[test]
fn a_chain_of_calls_gives_one_result() {
    DRAW.assert_types(&[
        (
            "function Result<Chart.Bar, JsError> draw(Chart chart) { return chart.bar(1) }",
            &[
                "chart: Chart",
                "1: number",
                "chart.bar(1): Result<Chart.Bar, JsError>",
            ],
        ),
        (
            "function Result<number, JsError> draw(Chart chart) { return chart.bar(1).color(\"red\").value }",
            &[
                "chart: Chart",
                "1: number",
                "chart.bar(1): Chart.Bar",
                "\"red\": string",
                "chart.bar(1).color(\"red\"): Chart.Bar",
                "chart.bar(1).color(\"red\").value: Result<number, JsError>",
            ],
        ),
        // A call that returns nothing.
        (
            "function Result<void, JsError> draw(Chart chart) { return chart.resize(5).update() }",
            &[
                "chart: Chart",
                "5: number",
                "chart.resize(5): Chart",
                "chart.resize(5).update(): Result<void, JsError>",
            ],
        ),
        // A list of the package is a `List`, and what Laros has on one goes on with the chain.
        (
            "function Result<number, JsError> draw(Chart chart) { return chart.bars().length }",
            &[
                "chart: Chart",
                "chart.bars(): List<Chart.Bar>",
                "chart.bars().length: Result<number, JsError>",
            ],
        ),
        // A promise is waited for on its line.
        (
            "function Result<number, JsError> draw() { return Chart.load(\"sales\").bar(1).value }",
            &[
                "Chart: ChartClass",
                "\"sales\": string",
                "Chart.load(\"sales\"): Chart",
                "1: number",
                "Chart.load(\"sales\").bar(1): Chart.Bar",
                "Chart.load(\"sales\").bar(1).value: Result<number, JsError>",
            ],
        ),
    ]);
}

#[test]
fn the_end_of_a_chain_is_a_result_like_any_other() {
    DRAW.assert_types(&[
        (
            "function Result<number, JsError> draw(Chart chart) { number value = chart.bar(1).value?\n return Ok(value) }",
            &[
                "chart: Chart",
                "1: number",
                "chart.bar(1): Chart.Bar",
                "chart.bar(1).value: Result<number, JsError>",
                "chart.bar(1).value?: number",
                "value: number",
                "Ok(value): Result<number, JsError>",
            ],
        ),
        (
            "function Result<number, DrawError> draw(Chart chart) { return chart.bar(1).value.mapError((JsError e) => NoBar) }",
            &[
                "chart: Chart",
                "1: number",
                "chart.bar(1): Chart.Bar",
                "chart.bar(1).value: Result<number, JsError>",
                "NoBar: DrawError",
                "(JsError e) => NoBar: (JsError) => DrawError",
                "chart.bar(1).value.mapError((JsError e) => NoBar): Result<number, DrawError>",
            ],
        ),
        (
            "function number draw(Chart chart) { return chart.bar(1).value.orBug(\"it has one\") }",
            &[
                "chart: Chart",
                "1: number",
                "chart.bar(1): Chart.Bar",
                "chart.bar(1).value: Result<number, JsError>",
                "\"it has one\": string",
                "chart.bar(1).value.orBug(\"it has one\"): number",
            ],
        ),
        (
            "function string draw(Chart chart) { return match (chart.bar(1)) { Ok(Chart.Bar bar) => bar.label; Err(JsError e) => e.message } }",
            &[
                "chart: Chart",
                "1: number",
                "chart.bar(1): Result<Chart.Bar, JsError>",
                "bar: Chart.Bar",
                "bar.label: string",
                "e: JsError",
                "e.message: string",
                "match (chart.bar(1)) { Ok(Chart.Bar bar) => bar.label; Err(JsError e) => e.message }: string",
            ],
        ),
    ]);
}

/// What's behind the parentheses is no longer a part of the chain, and begins a new one where it's a call.
#[test]
fn a_question_mark_ends_a_chain() {
    DRAW.assert_types(&[
        (
            "function Result<number, JsError> draw(Chart chart) { return Ok((chart.bar(1)?).value) }",
            &[
                "chart: Chart",
                "1: number",
                "chart.bar(1): Result<Chart.Bar, JsError>",
                "chart.bar(1)?: Chart.Bar",
                "(chart.bar(1)?): Chart.Bar",
                "(chart.bar(1)?).value: number",
                "Ok((chart.bar(1)?).value): Result<number, JsError>",
            ],
        ),
        (
            "function Result<Chart.Bar, JsError> draw(Chart chart) { return (chart.bar(1)?).color(\"red\") }",
            &[
                "chart: Chart",
                "1: number",
                "chart.bar(1): Result<Chart.Bar, JsError>",
                "chart.bar(1)?: Chart.Bar",
                "(chart.bar(1)?): Chart.Bar",
                "\"red\": string",
                "(chart.bar(1)?).color(\"red\"): Result<Chart.Bar, JsError>",
            ],
        ),
    ]);
}

/// "A `?.` in it is about a `null`, as everywhere": `bar` never gives one, and its throw goes up at the end.
#[test]
fn a_question_mark_with_a_dot_hands_no_throw_on() {
    DRAW.assert_mistakes(vec![(
        "function Result<number, JsError> draw(Chart chart) { return Ok(chart.bar(1)«?.»value) }",
        T019::NeverNull { found: "Chart.Bar" }.into(),
        "function Result<number, JsError> draw(Chart chart) { return Ok(chart.bar(1).value?) }",
    )]);
}

/// `find` and `next` may give `null`, and `?.` reads on where they don't.
#[test]
fn what_may_be_null_in_a_chain_is_skipped_by_the_rest_of_it() {
    DRAW.assert_types(&[
        (
            "function Result<number?, JsError> draw(Chart chart) { return chart.find(\"a\")?.value }",
            &[
                "chart: Chart",
                "\"a\": string",
                "chart.find(\"a\"): Chart.Bar?",
                "chart.find(\"a\")?.value: Result<number?, JsError>",
            ],
        ),
        (
            "function Result<string?, JsError> draw(Chart chart) { return chart.find(\"a\")?.next()?.color(\"red\").label }",
            &[
                "chart: Chart",
                "\"a\": string",
                "chart.find(\"a\"): Chart.Bar?",
                "chart.find(\"a\")?.next(): Chart.Bar?",
                "\"red\": string",
                "chart.find(\"a\")?.next()?.color(\"red\"): Chart.Bar?",
                "chart.find(\"a\")?.next()?.color(\"red\").label: Result<string?, JsError>",
            ],
        ),
        (
            "function Result<number?, JsError> draw(Chart? chart) { return chart?.bar(1).value }",
            &[
                "chart: Chart?",
                "1: number",
                "chart?.bar(1): Chart.Bar?",
                "chart?.bar(1).value: Result<number?, JsError>",
            ],
        ),
    ]);
}

#[test]
fn a_call_in_the_arguments_of_another_belongs_to_its_chain() {
    DRAW.assert_types(&[
        (
            "function Result<Chart, JsError> draw(Chart chart, Chart other) { return chart.add(other.bar(1).color(\"red\")) }",
            &[
                "chart: Chart",
                "other: Chart",
                "1: number",
                "other.bar(1): Chart.Bar",
                "\"red\": string",
                "other.bar(1).color(\"red\"): Chart.Bar",
                "chart.add(other.bar(1).color(\"red\")): Result<Chart, JsError>",
            ],
        ),
        // In braces too.
        (
            "function Result<Chart, JsError> draw() { return Chart({ kind: \"bar\", data: parse(\"a,b\") }) }",
            &[
                "\"bar\": string",
                "\"a,b\": string",
                "parse(\"a,b\"): Chart.Data",
                "{ kind: \"bar\", data: parse(\"a,b\") }: Chart.Options",
                "Chart({ kind: \"bar\", data: parse(\"a,b\") }): Result<Chart, JsError>",
            ],
        ),
    ]);
}

/// A getter or a setter that throws is a panic, so a field alone has no `Result` (rule 6).
#[test]
fn a_field_of_a_packages_object_is_read_and_set_without_a_result() {
    DRAW.assert_types(&[
        (
            "function string? draw(Chart chart) { return chart.data.title }",
            &[
                "chart: Chart",
                "chart.data: Chart.Data",
                "chart.data.title: string?",
            ],
        ),
        (
            "function void draw(Chart chart) { chart.data.labels = [\"tea\"]\n chart.width += 5 }",
            &[
                "chart: Chart",
                "chart.data: Chart.Data",
                "chart.data.labels: List<string>",
                "\"tea\": string",
                "[\"tea\"]: List<string>",
                "chart: Chart",
                "chart.width: number",
                "5: number",
            ],
        ),
    ]);
}

#[test]
fn a_result_of_a_package_has_to_be_handled() {
    DRAW.assert_mistakes(vec![
        (
            "function void draw(Chart chart) { «chart.update()» }",
            dropped(),
            "function void draw(Chart chart) { chart.update().orBug(\"it's on the page\") }",
        ),
        (
            "function Result<void, JsError> draw(Chart chart) { «chart.resize(5).update()»\n return Ok() }",
            dropped(),
            "function Result<void, JsError> draw(Chart chart) { chart.resize(5).update()?\n return Ok() }",
        ),
        (
            "function number draw(Chart chart) { return «chart.bar(1).value» }",
            still_in_result("number"),
            "function Result<number, JsError> draw(Chart chart) { return chart.bar(1).value }",
        ),
        (
            "function Result<void, JsError> draw(Chart chart) { Chart.Bar bar = «chart.bar(1)»\n return Ok() }",
            still_in_result("Chart.Bar"),
            "function Result<void, JsError> draw(Chart chart) { Chart.Bar bar = chart.bar(1)?\n return Ok() }",
        ),
        // Only a call into a package joins the chain, and not one of a function of your own.
        (
            "function Result<number, JsError> draw(Chart chart) { return Ok(twice(«chart.bar(1).value»)) }",
            still_in_result("number"),
            "function Result<number, JsError> draw(Chart chart) { return Ok(twice(chart.bar(1).value?)) }",
        ),
        (
            "function number draw(Chart chart) { return «chart.bar(1).value?» }",
            T019::OutsideResultFn {}.into(),
            "function Result<number, JsError> draw(Chart chart) { return Ok(chart.bar(1).value?) }",
        ),
        (
            "function Result<number, DrawError> draw(Chart chart) { return Ok(«chart.bar(1).value?») }",
            T019::ErrMismatch {
                found: "JsError",
                expected: "DrawError",
            }
            .into(),
            "function Result<number, DrawError> draw(Chart chart) { return Ok(chart.bar(1).value.mapError((JsError e) => NoBar)?) }",
        ),
    ]);
}

#[test]
fn a_name_in_a_chain_is_one_that_the_package_has() {
    DRAW.assert_mistakes(vec![
        (
            "function Result<number, JsError> draw(Chart chart) { return «chart.find(\"a\").value» }",
            T014::NullableReceiver {
                inner: "Chart.Bar",
                name: "value",
            }
            .into(),
            "function Result<number, JsError> draw(Chart chart) { return Ok(chart.find(\"a\")?.value? ?? 0) }",
        ),
        (
            "function Result<number, JsError> draw(Chart chart) { return «chart.bar(1).weight» }",
            T014::NoSuchMember {
                ty: "Chart.Bar",
                name: "weight",
            }
            .into(),
            "function Result<number, JsError> draw(Chart chart) { return chart.bar(1).value }",
        ),
        (
            "function Result<string, JsError> draw(Chart chart) { return «chart.bar(1).lable» }",
            T014::Near {
                ty: "Chart.Bar",
                name: "lable",
                near: "label",
            }
            .into(),
            "function Result<string, JsError> draw(Chart chart) { return chart.bar(1).label }",
        ),
        (
            "function number draw(Chart chart) { return «chart.data.lables».length }",
            T014::Near {
                ty: "Chart.Data",
                name: "lables",
                near: "labels",
            }
            .into(),
            "function number draw(Chart chart) { return chart.data.labels.length }",
        ),
        (
            "function void draw(Chart chart) { chart.width = «\"5\"» }",
            mismatch("string", "number"),
            "function void draw(Chart chart) { chart.width = 5 }",
        ),
    ]);
}
