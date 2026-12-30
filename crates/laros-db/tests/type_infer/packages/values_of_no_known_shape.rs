//! What a package types as `unknown` or `any` is a `JsValue` (API reference → 7.3 → `JsValue`). Held as a type of yours
//! it's decoded there, `is` may test it, and nothing else looks inside it.

use laros_diagnostics::messages::{T010, T014, T015};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::DRAW;
use super::calls_in_a_database_file::DB;

/// `chart.raw(…)` gives an `unknown`, and `chart.points()` an `unknown[]`.
pub(super) const RAW: InProject<'static> = InProject {
    before: "\
import Chart from \"chart-kit\"
import { ChartError, anything } from \"chart-kit\"
record Point { string name; number at }
function number twice(number n) { return n * 2 }",
    ..DRAW
};

#[test]
fn a_value_is_decoded_where_a_type_of_yours_holds_it() {
    RAW.assert_types(&[
        (
            "function Result<number, JsError> draw(Chart chart) { Point point = chart.raw(\"a\")?\n return Ok(point.at) }",
            &[
                "chart: Chart",
                "\"a\": string",
                "chart.raw(\"a\"): Result<JsValue, JsError>",
                "chart.raw(\"a\")?: JsValue",
                "point: Point",
                "point.at: number",
                "Ok(point.at): Result<number, JsError>",
            ],
        ),
        (
            "function Point draw() { return anything }",
            &["anything: JsValue"],
        ),
        (
            "function number draw() { return twice(anything) }",
            &["anything: JsValue", "twice(anything): number"],
        ),
        // One that may be missing, and a list.
        (
            "function string draw() { Point? point = anything\n return point?.name ?? \"\" }",
            &[
                "anything: JsValue",
                "point: Point?",
                "point?.name: string?",
                "\"\": string",
                "point?.name ?? \"\": string",
            ],
        ),
        (
            "function Result<number, JsError> draw(Chart chart) { List<Point> points = chart.points()?\n return Ok(points.length) }",
            &[
                "chart: Chart",
                "chart.points(): Result<List<JsValue>, JsError>",
                "chart.points()?: List<JsValue>",
                "points: List<Point>",
                "points.length: number",
                "Ok(points.length): Result<number, JsError>",
            ],
        ),
    ]);
}

#[test]
fn a_loop_and_a_pattern_hold_a_value_as_the_type_they_write() {
    RAW.assert_types(&[
        (
            "function Result<number, JsError> draw(Chart chart) { mut number sum = 0\n for (Point point of chart.points()?) { sum += point.at }\n return Ok(sum) }",
            &[
                "0: number",
                "chart: Chart",
                "chart.points(): Result<List<JsValue>, JsError>",
                "chart.points()?: List<JsValue>",
                "sum: number",
                "point: Point",
                "point.at: number",
                "sum: number",
                "Ok(sum): Result<number, JsError>",
            ],
        ),
        (
            "function number draw(Chart chart) { return match (chart.raw(\"a\")) { Ok(Point point) => point.at; Err(JsError e) => 0 } }",
            &[
                "chart: Chart",
                "\"a\": string",
                "chart.raw(\"a\"): Result<JsValue, JsError>",
                "point: Point",
                "point.at: number",
                "0: number",
                "match (chart.raw(\"a\")) { Ok(Point point) => point.at; Err(JsError e) => 0 }: number",
            ],
        ),
    ]);
}

#[test]
fn a_value_is_passed_on_as_it_is() {
    RAW.assert_types(&[
        (
            "function Result<void, JsError> draw(Chart chart, JsValue value) { return chart.send(value) }",
            &[
                "chart: Chart",
                "value: JsValue",
                "chart.send(value): Result<void, JsError>",
            ],
        ),
        (
            "function Result<void, JsError> draw(Chart chart) { return chart.send(chart.raw(\"a\")) }",
            &[
                "chart: Chart",
                "chart: Chart",
                "\"a\": string",
                "chart.raw(\"a\"): JsValue",
                "chart.send(chart.raw(\"a\")): Result<void, JsError>",
            ],
        ),
        // A value of yours goes in as its JSON form.
        (
            "function Result<void, JsError> draw(Chart chart, Point point) { return chart.send(point) }",
            &[
                "chart: Chart",
                "point: Point",
                "chart.send(point): Result<void, JsError>",
            ],
        ),
    ]);
}

/// "Test it with `is`: `string`, `number`, `boolean`, or a package's class."
#[test]
fn a_test_with_is_says_what_a_value_is() {
    RAW.assert_types(&[
        (
            "function number draw(JsValue value) { if (value is string) { return value.length }\n return 0 }",
            &[
                "value: JsValue",
                "value is string: boolean",
                "value: string",
                "value.length: number",
                "0: number",
            ],
        ),
        (
            "function number draw(JsValue value) { return if (value is Chart) value.width else if (value is number) value * 2 else 0 }",
            &[
                "value: JsValue",
                "value is Chart: boolean",
                "value: Chart",
                "value.width: number",
                "value: JsValue",
                "value is number: boolean",
                "value: number",
                "2: number",
                "value * 2: number",
                "0: number",
                "if (value is number) value * 2 else 0: number",
                "if (value is Chart) value.width else if (value is number) value * 2 else 0: number",
            ],
        ),
        // A package's own class of errors.
        (
            "function number draw(JsError e) { if (e.thrown is ChartError) { return e.thrown.code }\n return 0 }",
            &[
                "e: JsError",
                "e.thrown: JsValue",
                "e.thrown is ChartError: boolean",
                "e: JsError",
                "e.thrown: ChartError",
                "e.thrown.code: number",
                "0: number",
            ],
        ),
    ]);
}

#[test]
fn nothing_else_looks_inside_a_value() {
    let inside = |name| -> Says { T014::InsideJsValue { name }.into() };
    RAW.assert_mistakes(vec![
        (
            "function string draw() { return «anything.name» }",
            inside("name"),
            "function string draw() { Point point = anything\n return point.name }",
        ),
        (
            "function Result<string, JsError> draw(Chart chart) { return Ok(«chart.raw(\"a\")?.name») }",
            inside("name"),
            "function Result<string, JsError> draw(Chart chart) { Point point = chart.raw(\"a\")?\n return Ok(point.name) }",
        ),
        (
            "function void draw() { «anything.name» = \"a\" }",
            inside("name"),
            "function void draw(Chart chart) { chart.title = \"a\" }",
        ),
        (
            "function void draw() { «anything()» }",
            T015::JsValueCall {}.into(),
            "function void draw() { Point point = anything\n log.info(\"seen\", name: point.name) }",
        ),
        (
            "function number draw(JsValue value) { return if (value is string) value.length else «value.length» }",
            inside("length"),
            "function number draw(JsValue value) { return if (value is string) value.length else 0 }",
        ),
        // A lambda's parameter isn't a place that decodes: the list is, before it.
        (
            "function Result<List<string>, JsError> draw(Chart chart) { return Ok(chart.points().map((Point «point») => point.name)?) }",
            T010::LambdaParam {
                name: "point",
                written: "Point",
                given: "JsValue",
            }
            .into(),
            "function Result<List<string>, JsError> draw(Chart chart) { List<Point> points = chart.points()?\n return Ok(points.map((Point point) => point.name)) }",
        ),
    ]);
}

/// The rows of a database are the everyday case.
#[test]
fn a_row_of_a_database_is_a_record_of_yours() {
    DB.assert_types(&[
        (
            "function List<Price> load() { return store.query(\"select\")? }",
            &[
                "store: Store",
                "\"select\": string",
                "store.query(\"select\"): Result<List<JsValue>, JsError>",
                "store.query(\"select\")?: List<JsValue>",
            ],
        ),
        (
            "function Price? load(string name) { return store.one(\"select\", name)? }",
            &[
                "store: Store",
                "\"select\": string",
                "name: string",
                "store.one(\"select\", name): Result<JsValue, JsError>",
                "store.one(\"select\", name)?: JsValue",
            ],
        ),
    ]);
    DB.assert_mistakes(vec![(
        "function string load() { return «store.one(\"select\")?.name» }",
        T014::InsideJsValue { name: "name" }.into(),
        "function string load() { Price price = store.one(\"select\")?\n return price.name }",
    )]);
}
