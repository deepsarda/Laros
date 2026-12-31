//! `Column { title: "Id", render: … }` for a package's `Column<T>`: the name "says which type is meant, and changes
//! nothing else" (API reference → 7.3 → Building a package's object), so its type arguments are worked out as they are
//! without it.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T013, T015};

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

use super::braces_behind_the_name_of_their_type::{
    assert_mistakes_on_both_ways, assert_types_on_both_ways,
};

const TABLES: &str = r#"
export interface Column<T> { title: string; render: (row: T) => string }
export interface Job<T> { name: string; data: T }
export interface Pair<A, B> { first: A; second: B }
export interface Line { id: string }
export type LineColumn = Column<Line>;
export interface Span<A, B = A> { from: A; to?: B }
export interface Setting<T = string> { name: string; value?: T }
export function table<T>(rows: T[], columns: Column<T>[]): string { return ""; }
export function enqueue<T>(job: Job<T>): Promise<void> { return Promise.resolve(); }
export function keep(value: unknown): Promise<void> { return Promise.resolve(); }
export function setText(setting: Setting): void {}
export function setAny<T = string>(setting: Setting<T>): Setting<T> { return setting; }
"#;

/// A row is a whole function `work`.
const WORK: InProject<'static> = InProject {
    path: "lib/work.server.lr",
    item: "work",
    before: "\
import { Column, Job, Pair, Span, LineColumn, Line, Setting } from \"~/bindings/tables.ts\"
import { table, enqueue, keep, setText, setAny } from \"~/bindings/tables.ts\"
import * as tables from \"~/bindings/tables.ts\"
record Row { string id; number age }
record Person { string id; Pii<string> email }",
    after: "",
    beside: &[("bindings/tables.ts", TABLES)],
    without_a_type: &[],
};

#[test]
fn its_type_arguments_are_worked_out_from_the_call_and_its_fields() {
    assert_types_on_both_ways(
        &WORK,
        &[
            (
                "function Result<string, JsError> work(List<Row> rows) { return table(rows, [§Column { title: \"Id\", render: (Row row) => row.id }]) }",
                &[
                    "rows: List<Row>",
                    "\"Id\": string",
                    "row: Row",
                    "row.id: string",
                    "(Row row) => row.id: (Row) => string",
                    "§Column { title: \"Id\", render: (Row row) => row.id }: Column<Row>",
                    "[§Column { title: \"Id\", render: (Row row) => row.id }]: List<Column<Row>>",
                    "table(rows, [§Column { title: \"Id\", render: (Row row) => row.id }]): Result<string, JsError>",
                ],
            ),
            (
                "function Result<void, JsError> work(Row row) { return enqueue(§Job { name: \"a\", data: row.id }) }",
                &[
                    "\"a\": string",
                    "row: Row",
                    "row.id: string",
                    "§Job { name: \"a\", data: row.id }: Job<string>",
                    "enqueue(§Job { name: \"a\", data: row.id }): Result<void, JsError>",
                ],
            ),
            // The place says them.
            (
                "function Job<Row?> work(Row row) { return §Job { name: \"a\", data: row } }",
                &[
                    "\"a\": string",
                    "row: Row",
                    "§Job { name: \"a\", data: row }: Job<Row?>",
                ],
            ),
            (
                "function Pair<string, number?> work() { return §Pair { first: \"a\", second: null } }",
                &[
                    "\"a\": string",
                    "null: number?",
                    "§Pair { first: \"a\", second: null }: Pair<string, number?>",
                ],
            ),
        ],
    );
}

#[test]
fn a_list_of_them_a_whole_import_and_an_alias_work_too() {
    WORK.assert_right(&[
        "function Result<string, JsError> work(List<Row> rows) { return table(rows, [Column { title: \"Id\", render: (Row row) => row.id }, Column { title: \"Age\", render: (Row row) => \"@{row.age}\" }]) }",
        "function Result<string, JsError> work(List<Row> rows) { return table(rows, [tables.Column { title: \"Id\", render: (Row row) => row.id }]) }",
        "function Result<string, JsError> work(List<Row> rows) { return table(rows, [tables.Column { title: \"Id\", render: (Row row) => row.id }, { title: \"Age\", render: (Row row) => \"@{row.age}\" }]) }",
        // Without its type argument, a `Job` holds anything.
        "function List<Job> work() { return [Job { name: \"a\", data: 1 }, Job { name: \"b\", data: \"c\" }] }",
        "function LineColumn work() { return LineColumn { title: \"Id\", render: (Line line) => line.id } }",
    ]);
    WORK.assert_mistakes(vec![
        // The alias says the type argument.
        (
            "function LineColumn work() { return LineColumn { title: \"Id\", render: (string «line») => line } }",
            T010::LambdaParam {
                name: "line",
                written: "string",
                given: "Line",
            }
            .into(),
            "function LineColumn work() { return LineColumn { title: \"Id\", render: (Line line) => line.id } }",
        ),
        // As for a generic record of yours, a list whose type nothing says has one item type.
        (
            "function Result<void, JsError> work() { return keep(«[Job { name: \"a\", data: 1 }, Job { name: \"b\", data: \"c\" }]») }",
            T010::ListJoinMismatch { first: "Job<number>", second: "Job<string>" }.into(),
            "function Result<void, JsError> work() { return keep([Job { name: \"a\", data: 1 }, Job { name: \"b\", data: 2 }]) }",
        ),
    ]);
}

/// As in TypeScript, for a `Setting<T = string>`.
#[test]
fn a_type_argument_that_no_field_says_is_its_default() {
    assert_types_on_both_ways(
        &WORK,
        &[
            (
                "function Result<void, JsError> work() { return setText(§Setting { name: \"a\" }) }",
                &[
                    "\"a\": string",
                    "§Setting { name: \"a\" }: Setting<string>",
                    "setText(§Setting { name: \"a\" }): Result<void, JsError>",
                ],
            ),
            (
                "function Result<Setting<string>, JsError> work() { return setAny(§Setting { name: \"a\" }) }",
                &[
                    "\"a\": string",
                    "§Setting { name: \"a\" }: Setting<string>",
                    "setAny(§Setting { name: \"a\" }): Result<Setting<string>, JsError>",
                ],
            ),
            // A field says another one.
            (
                "function Result<Setting<number>, JsError> work() { return setAny(§Setting { name: \"a\", value: 5 }) }",
                &[
                    "\"a\": string",
                    "5: number",
                    "§Setting { name: \"a\", value: 5 }: Setting<number>",
                    "setAny(§Setting { name: \"a\", value: 5 }): Result<Setting<number>, JsError>",
                ],
            ),
        ],
    );
}

/// Only the name can say what the braces are there.
#[test]
fn its_fields_say_its_type_arguments_where_nothing_is_expected() {
    WORK.assert_types(&[
        (
            "function string work(Row row) { return Job { name: \"a\", data: row }.data.id }",
            &[
                "\"a\": string",
                "row: Row",
                "Job { name: \"a\", data: row }: Job<Row>",
                "Job { name: \"a\", data: row }.data: Row",
                "Job { name: \"a\", data: row }.data.id: string",
            ],
        ),
        (
            "function number work() { return Pair { first: \"a\", second: 5 }.second }",
            &[
                "\"a\": string",
                "5: number",
                "Pair { first: \"a\", second: 5 }: Pair<string, number>",
                "Pair { first: \"a\", second: 5 }.second: number",
            ],
        ),
        // By default, `B` is what `A` is.
        (
            "function number? work() { return Span { from: 5 }.to }",
            &[
                "5: number",
                "Span { from: 5 }: Span<number, number>",
                "Span { from: 5 }.to: number?",
            ],
        ),
        (
            "function string? work() { return Setting { name: \"a\" }.value }",
            &[
                "\"a\": string",
                "Setting { name: \"a\" }: Setting<string>",
                "Setting { name: \"a\" }.value: string?",
            ],
        ),
    ]);
}

#[test]
fn a_mistake_in_it_is_the_same_with_the_name_and_without_it() {
    let needs_reveal = || -> Message { T010::LabelNeedsReveal { inner: "string" }.into() };
    let columns = "function Result<string, JsError> work(List<Row> rows) { return table(rows, [§Column { title: \"Id\", render: (Row row) => row.id }]) }";
    let job = "function Result<void, JsError> work(Row row) { return enqueue(§Job { name: \"a\", data: row.id }) }";
    assert_mistakes_on_both_ways(
        &WORK,
        vec![
            (
                "function Result<void, JsError> work(Person row) { return enqueue(§Job { name: \"a\", data: «row.email» }) }",
                needs_reveal(),
                job,
            ),
            (
                "function Result<void, JsError> work(Row row) { return enqueue(§Job { «nam»: \"a\", data: row.id }) }",
                T015::NearField {
                    record: "Job",
                    field: "nam",
                    near: "name",
                }
                .into(),
                job,
            ),
            // Nothing says what's in the list.
            (
                "function Result<void, JsError> work(Row row) { return «enqueue(§Job { name: \"a\", data: [] })» }",
                T013::UninferredTypeParam {
                    callee: "enqueue",
                    param: "T",
                }
                .into(),
                "function Result<void, JsError> work(Row row) { return enqueue(§Job { name: \"a\", data: [row.id] }) }",
            ),
            (
                "function Result<string, JsError> work(List<Row> rows) { return table(rows, [§Column { title: «5», render: (Row row) => row.id }]) }",
                does_not_fit("number", "string"),
                columns,
            ),
            (
                "function Result<string, JsError> work(List<Row> rows, Person who) { return table(rows, [§Column { title: \"Id\", render: (Row row) => «who.email» }]) }",
                needs_reveal(),
                columns,
            ),
            // A `Setting` alone is one of a `string`.
            (
                "function Setting work() { return §Setting { name: \"a\", value: «5» } }",
                does_not_fit("number", "string"),
                "function Setting work() { return §Setting { name: \"a\", value: \"b\" } }",
            ),
        ],
    );
    // The parameter of the lambda says the type argument too, and then `table` gets two of them.
    let right = "function Result<string, JsError> work(List<Row> rows) { return table(rows, [Column { title: \"Id\", render: (Row row) => row.id }]) }";
    WORK.assert_mistakes(vec![
        (
            "function Result<string, JsError> work(List<Row> rows) { return «table(rows, [Column { title: \"Id\", render: (string row) => row }])» }",
            T013::NoOneType { callee: "table", param: "T", first: "Row", second: "string" }.into(),
            right,
        ),
        (
            "function Result<string, JsError> work(List<Row> rows) { return table(rows, [{ title: \"Id\", render: (string «row») => row }]) }",
            T010::LambdaParam {
                name: "row",
                written: "string",
                given: "Row",
            }
            .into(),
            right,
        ),
    ]);
}
