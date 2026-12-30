//! Calls into a database's package, which stand in `db/`. A `?` there hands the error to the runtime, so the function
//! needs no `Result` for it (Language specification → Errors → JavaScript, rule 6).

use laros_diagnostics::messages::{T010, T019};

use crate::rows_in_a_project::InProject;

use super::{ROW_STORE, dropped, still_in_result};

const CONFIG: (&str, &str) = (
    "app.config.lr",
    "\
config {
  db {
    packages: [\"row-store\"]
    databases: { \"row-store\": \"a file beside the server\" }
  }
}
",
);

/// A row is a function `load` of a database file.
pub(super) const DB: InProject<'static> = InProject {
    path: "db/prices.lr",
    item: "load",
    before: "\
import Store from \"row-store\"
tag Prices
record Price { string name; number cents }
union LoadError = Broken
Store store = Store(\"prices.db\")
@writes(Prices)",
    after: "",
    beside: &[CONFIG, ROW_STORE],
    without_a_type: &[],
};

#[test]
fn a_question_mark_hands_the_error_to_the_runtime() {
    DB.assert_types(&[
        (
            "function number load() { return store.count(\"prices\")? }",
            &[
                "store: Store",
                "\"prices\": string",
                "store.count(\"prices\"): Result<number, JsError>",
                "store.count(\"prices\")?: number",
            ],
        ),
        (
            "function void load(Price price) { store.run(\"insert\", price.name, price.cents)? }",
            &[
                "store: Store",
                "\"insert\": string",
                "price: Price",
                "price.name: string",
                "price: Price",
                "price.cents: number",
                "store.run(\"insert\", price.name, price.cents): Result<Store.Done, JsError>",
                "store.run(\"insert\", price.name, price.cents)?: Store.Done",
            ],
        ),
        (
            "function boolean load() { return store.run(\"delete\")?.changes == 1 }",
            &[
                "store: Store",
                "\"delete\": string",
                "store.run(\"delete\"): Result<Store.Done, JsError>",
                "store.run(\"delete\")?.changes: number",
                "1: number",
                "store.run(\"delete\")?.changes == 1: boolean",
            ],
        ),
        // In a function that has a `Result`, for an error of its own, the `?` does the same.
        (
            "function Result<number, LoadError> load() { return Ok(store.count(\"prices\")?) }",
            &[
                "store: Store",
                "\"prices\": string",
                "store.count(\"prices\"): Result<number, JsError>",
                "store.count(\"prices\")?: number",
                "Ok(store.count(\"prices\")?): Result<number, LoadError>",
            ],
        ),
    ]);
}

/// Then nothing goes to the runtime (rule 6), so a `match` has no `Failed`.
#[test]
fn a_function_may_decide_for_itself() {
    DB.assert_types(&[
        (
            "function number load() { return store.count(\"prices\").orBug(\"the file is there\") }",
            &[
                "store: Store",
                "\"prices\": string",
                "store.count(\"prices\"): Result<number, JsError>",
                "\"the file is there\": string",
                "store.count(\"prices\").orBug(\"the file is there\"): number",
            ],
        ),
        (
            "function number load() { return match (store.count(\"prices\")) { Ok(number n) => n; Err(JsError e) => 0 } }",
            &[
                "store: Store",
                "\"prices\": string",
                "store.count(\"prices\"): Result<number, JsError>",
                "n: number",
                "0: number",
                "match (store.count(\"prices\")) { Ok(number n) => n; Err(JsError e) => 0 }: number",
            ],
        ),
        (
            "function Result<number, LoadError> load() { return store.count(\"prices\").mapError((JsError e) => Broken) }",
            &[
                "store: Store",
                "\"prices\": string",
                "store.count(\"prices\"): Result<number, JsError>",
                "Broken: LoadError",
                "(JsError e) => Broken: (JsError) => LoadError",
                "store.count(\"prices\").mapError((JsError e) => Broken): Result<number, LoadError>",
            ],
        ),
    ]);
}

#[test]
fn a_call_in_a_database_file_is_handled_too() {
    DB.assert_mistakes(vec![
        (
            "function void load() { «store.run(\"delete\")» }",
            dropped(),
            "function void load() { store.run(\"delete\")? }",
        ),
        (
            "function number load() { return «store.count(\"prices\")» }",
            still_in_result("number"),
            "function number load() { return store.count(\"prices\")? }",
        ),
        // The runtime takes the package's error and no other one.
        (
            "function number load() { return «store.count(\"prices\").mapError((JsError e) => LoadError.Broken)?» }",
            T019::OutsideResultFn {}.into(),
            "function Result<number, LoadError> load() { return Ok(store.count(\"prices\").mapError((JsError e) => LoadError.Broken)?) }",
        ),
        (
            "function string load() { return «store.count(\"prices\")?» }",
            T010::Mismatch {
                found: "number",
                expected: "string",
            }
            .into(),
            "function string load() { return \"@{store.count(\"prices\")?}\" }",
        ),
    ]);
}
