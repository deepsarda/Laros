//! What `import * as kit from "chart-kit"` brings in has its types, as each name in braces has: "`laros add` saves each
//! export as TypeScript resolves it" (API reference → 7.3 npm packages and JavaScript → `laros add`'s translation,
//! binding files and checks). The names that a package doesn't have are in
//! `name_errors/names_a_package_does_not_have.rs`, apart from those inside of an exported type.

use laros_diagnostics::messages::{T010, T014, T015};

use crate::programs::{
    Program, Says, assert_no_row_is_wrong, does_not_fit, wrong_errors_of_the_checker,
};
use crate::rows_in_a_project::{InProject, assert_files};

use super::{CHART_KIT, DRAW, mismatch};

/// `title` may be `null`, and `clsx` exports a function of its own name.
const SITE_KIT: (&str, &str) = (
    ".laros/npm/site-kit.json",
    r#"{ "exports": { ".": { "title": { "value": { "union": ["string", "null"] } } } }, "types": {} }"#,
);

const CLSX: (&str, &str) = (
    ".laros/npm/clsx.json",
    r#"{
  "exports": { ".": { "clsx": { "value": { "named": { "name": "clsx" } } } } },
  "types": {
    "clsx": { "calls": [{ "params": [{ "name": "name", "type": "string" }], "returns": "string" }] }
  }
}"#,
);

/// A row is a whole function `draw`.
const WHOLE: InProject<'static> = InProject {
    before: "\
import * as kit from \"chart-kit\"
import * as colors from \"chart-kit/colors\"
import * as site from \"site-kit\"
import * as names from \"clsx\"
import * as none from \"not-saved\"
import * as missing from \"chart-kit/not-there\"
function string greet(string name) { return name }
function number twice(number n) { return n * 2 }",
    beside: &[CHART_KIT, SITE_KIT, CLSX],
    // The packages, in front of the dot.
    without_a_type: &["kit", "colors", "site", "names", "none", "missing"],
    ..DRAW
};

#[test]
fn what_stands_behind_the_dot_has_the_type_that_the_package_exports() {
    WHOLE.assert_types(&[
        (
            "function Result<number, JsError> draw() { return kit.measure(\"tea\") }",
            &[
                "\"tea\": string",
                "kit.measure(\"tea\"): Result<number, JsError>",
            ],
        ),
        (
            "function Result<string, JsError> draw() { return colors.darker(\"red\") }",
            &[
                "\"red\": string",
                "colors.darker(\"red\"): Result<string, JsError>",
            ],
        ),
        (
            "function Result<string, JsError> draw() { return names.clsx(\"tea\") }",
            &[
                "\"tea\": string",
                "names.clsx(\"tea\"): Result<string, JsError>",
            ],
        ),
        (
            "function string draw() { return kit.plain.kind }",
            &["kit.plain: Chart.Options", "kit.plain.kind: string"],
        ),
        (
            "function number draw(kit.Series<number> series) { return series.value }",
            &["series: Series<number>", "series.value: number"],
        ),
        (
            "function string draw(kit.default.Bar bar) { return bar.label }",
            &["bar: Chart.Bar", "bar.label: string"],
        ),
    ]);
}

#[test]
fn a_value_behind_the_dot_that_may_be_null_is_tested_first() {
    WHOLE.assert_types(&[(
        "function string draw() { return if (site.title != null) greet(site.title) else \"\" }",
        &[
            "site.title: string?",
            "null: string?",
            "site.title != null: boolean",
            "site.title: string",
            "greet(site.title): string",
            "\"\": string",
            "if (site.title != null) greet(site.title) else \"\": string",
        ],
    )]);
    let found = "string?";
    WHOLE.assert_mistakes(vec![(
        "function string draw() { return greet(«site.title») }",
        T010::MaybeNull { found }.into(),
        "function string draw() { return greet(site.title ?? \"\") }",
    )]);
}

#[test]
fn a_wrong_call_behind_the_dot_has_the_error_of_any_other() {
    let left_out = |callee, name| T015::MissingArg { callee, name }.into();
    WHOLE.assert_mistakes(vec![
        (
            "function Result<string, JsError> draw() { return colors.darker(«1») }",
            mismatch("number", "string"),
            "function Result<string, JsError> draw() { return colors.darker(\"1\") }",
        ),
        (
            "function Result<string, JsError> draw() { return «colors.darker()» }",
            left_out("darker", "color"),
            "function Result<string, JsError> draw() { return colors.darker(\"red\") }",
        ),
        (
            "function string draw() { return «names.clsx(\"tea\")» }",
            super::still_in_result("string"),
            "function string draw() { return names.clsx(\"tea\").orBug(\"no name\") }",
        ),
        // The package is no function itself.
        (
            "function void draw() { «kit()» }",
            T015::NotCallable {
                found: "npm:chart-kit",
            }
            .into(),
            "function Result<void, JsError> draw() { kit.parse(\"a\")?\n return Ok() }",
        ),
    ]);
}

/// "Did you mean" names a type that stands beside it, inside of the same exported one.
#[test]
fn a_type_inside_of_an_exported_one_that_is_not_there() {
    let near = |ty, name, near| T014::Near { ty, name, near }.into();
    let row = |import: &str, ty: &str| format!("{import}\nfunction void draw({ty} it) {{ }}\n");
    let by_name = "import Chart from \"chart-kit\"";
    let whole = "import * as kit from \"chart-kit\"";
    let rows = [
        (
            row(by_name, "«Chart.Siz»"),
            vec![near("Chart", "Siz", "Size")],
        ),
        (row(by_name, "Chart.Size"), vec![]),
        (
            row(by_name, "«Chart.Nope»"),
            vec![
                T014::NoSuchMember {
                    ty: "Chart",
                    name: "Nope",
                }
                .into(),
            ],
        ),
        (
            row(whole, "«kit.default.Nope»"),
            vec![
                T014::NoSuchMember {
                    ty: "kit.default",
                    name: "Nope",
                }
                .into(),
            ],
        ),
        (row(whole, "kit.default.Size"), vec![]),
    ];
    let rows = rows
        .iter()
        .map(|(text, says)| ("lib/draw.lr", text.as_str(), says.clone()));
    assert_files(&[CHART_KIT], rows.collect());
}

/// What the checker says of `row` beside the error that its name has already.
fn wrong(row: &str, says: &[Says]) -> Option<String> {
    let source = format!("{}\n{row}\n", WHOLE.before);
    let program = Program {
        path: WHOLE.path,
        item: WHOLE.item,
        source: &source,
        beside: WHOLE.beside,
    };
    let difference = wrong_errors_of_the_checker(program, says)?;
    Some(format!("{row}\n{difference}"))
}

#[test]
fn a_name_that_the_package_does_not_have_has_no_second_error() {
    let rows = [
        "function string draw() { return kit.mesure(\"tea\") }",
        "function number draw() { return twice(kit.nope) }",
        "function string draw() { return colors.darkr(\"red\").orBug(\"no\").length }",
        "function string draw(kit.Nope it) { return it.name }",
        "function number draw(kit.Seris<number> it) { return it.value }",
    ];
    let mut wrong_rows: Vec<String> = rows.iter().filter_map(|row| wrong(row, &[])).collect();
    // What such a function is given is checked all the same.
    let given = "function void draw() { kit.mesure(twice(«\"tea\"»)) }";
    wrong_rows.extend(wrong(given, &[does_not_fit("string", "number").into()]));
    assert_no_row_is_wrong(rows.len() + 1, &wrong_rows);
}

/// Neither the package `not-saved` nor the entry point `chart-kit/not-there` is in a saved file.
#[test]
fn nothing_is_known_behind_the_dot_where_no_saved_file_says_it() {
    WHOLE.assert_types(&[
        (
            "function string draw(none.Any any) { return none.any(any) }",
            &["any: Unknown", "none.any(any): Unknown"],
        ),
        (
            "function string draw(missing.Any any) { return missing.any(any).name }",
            &[
                "any: Unknown",
                "missing.any(any): Unknown",
                "missing.any(any).name: Unknown",
            ],
        ),
    ]);
}
