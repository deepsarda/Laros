//! Braces build a package's object field by field, with no type name (API reference → 7.3 → Building a package's
//! object), and what a package's union and personal data have to do with it.

use laros_diagnostics::messages::{T010, T012, T015};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::{DRAW, mismatch};

/// Rows with a constant `options` that stand in one function.
const BRACES: InProject<'static> = InProject {
    before: "\
import Chart from \"chart-kit\"
record Point { string name; number at }
record Panel { string title; Chart.Options options }
function void draw(Chart chart, Chart.Bar bar, string kind, string? title, Point point) {",
    after: "}\n",
    ..DRAW
};

fn unknown_field(record: &'static str, field: &'static str, fields: &'static str) -> Says {
    T015::UnknownField {
        record,
        field,
        fields,
    }
    .into()
}

#[test]
fn braces_build_the_object_that_a_package_declares() {
    BRACES.assert_types(&[
        (
            "Chart.Options options = { kind: \"bar\", data: { labels: [\"tea\"] }, size: 5 }",
            &[
                "\"bar\": string",
                "\"tea\": string",
                "[\"tea\"]: List<string>",
                "{ labels: [\"tea\"] }: Chart.Data",
                "5: number",
                "{ kind: \"bar\", data: { labels: [\"tea\"] }, size: 5 }: Chart.Options",
            ],
        ),
        // The name in front of the `:` is the field's, and what stands behind it the parameter.
        (
            "Chart.Options options = { kind: kind }",
            &["kind: string", "{ kind: kind }: Chart.Options"],
        ),
        // A field with the name of a reserved word is quoted, and any other may be.
        (
            "Chart.Data data = { \"labels\": [], \"function\": kind, title: title }",
            &[
                "\"labels\": string",
                "[]: List<string>",
                "\"function\": string",
                "kind: string",
                "title: string?",
                "{ \"labels\": [], \"function\": kind, title: title }: Chart.Data",
            ],
        ),
        // In a list, and in a record of your own.
        (
            "List<Chart.Options> all = [{ kind: \"bar\" }]",
            &[
                "\"bar\": string",
                "{ kind: \"bar\" }: Chart.Options",
                "[{ kind: \"bar\" }]: List<Chart.Options>",
            ],
        ),
        (
            "Panel panel = Panel { title: \"Sales\", options: { kind: \"bar\" } }",
            &[
                "\"Sales\": string",
                "\"bar\": string",
                "{ kind: \"bar\" }: Chart.Options",
                "Panel { title: \"Sales\", options: { kind: \"bar\" } }: Panel",
            ],
        ),
        // A field that the package types as `unknown`.
        (
            "Chart.Options options = { kind: \"bar\", extra: point }",
            &[
                "\"bar\": string",
                "point: Point",
                "{ kind: \"bar\", extra: point }: Chart.Options",
            ],
        ),
    ]);
}

#[test]
fn braces_have_each_required_field_and_no_other() {
    let right = "Chart.Options options = { kind: \"bar\" }";
    BRACES.assert_mistakes(vec![
        (
            "Chart.Options options = { kind: \"bar\", «colour»: \"red\" }",
            unknown_field(
                "Chart.Options",
                "colour",
                "`kind`, `data`, `size` and `extra`",
            ),
            right,
        ),
        (
            "Chart.Options options = «{ size: 5 }»",
            T015::MissingField {
                record: "Chart.Options",
                field: "kind",
            }
            .into(),
            "Chart.Options options = { size: 5, kind: \"bar\" }",
        ),
        (
            "Chart.Options options = «{}»",
            T015::MissingField {
                record: "Chart.Options",
                field: "kind",
            }
            .into(),
            right,
        ),
        (
            "Chart.Options options = { kind: «5» }",
            mismatch("number", "string"),
            right,
        ),
        // Only a field that may be left out may be `null`.
        (
            "Chart.Options options = { kind: «title» }",
            mismatch("string?", "string"),
            "Chart.Data data = { labels: [], title: title }",
        ),
        // Further in.
        (
            "Chart.Options options = { kind: \"bar\", data: { labels: [], «titel»: \"Sales\" } }",
            T015::NearField {
                record: "Chart.Data",
                field: "titel",
                near: "title",
            }
            .into(),
            "Chart.Options options = { kind: \"bar\", data: { labels: [], title: \"Sales\" } }",
        ),
    ]);
}

/// Nothing could check them there, so a value for a `JsValue` is a record of yours.
#[test]
fn braces_for_a_value_of_no_known_shape_are_a_record() {
    let result = InProject {
        before: "\
import Chart from \"chart-kit\"
record Point { string name; number at }",
        ..DRAW
    };
    result.assert_mistakes(vec![(
        "function Result<void, JsError> draw(Chart chart) { return chart.send({ «name»: \"a\" }) }",
        T010::BareKey { name: "name" }.into(),
        "function Result<void, JsError> draw(Chart chart) { return chart.send(Point { name: \"a\", at: 1 }) }",
    )]);
}

/// `size` is a `number | string`, which has no name in Laros.
#[test]
fn a_union_of_a_package_is_read_with_is_or_a_match() {
    BRACES.assert_types(&[
        (
            "Chart.Options options = { kind: \"bar\", size: bar.size }",
            &[
                "\"bar\": string",
                "bar: Chart.Bar",
                "bar.size: number | string",
                "{ kind: \"bar\", size: bar.size }: Chart.Options",
            ],
        ),
        (
            "number wide = if (bar.size is number) bar.size else bar.size.length",
            &[
                "bar: Chart.Bar",
                "bar.size: number | string",
                "bar.size is number: boolean",
                "bar: Chart.Bar",
                "bar.size: number",
                "bar: Chart.Bar",
                "bar.size: string",
                "bar.size.length: number",
                "if (bar.size is number) bar.size else bar.size.length: number",
            ],
        ),
        (
            "number wide = match (bar.size) { number n => n; string s => s.length }",
            &[
                "bar: Chart.Bar",
                "bar.size: number | string",
                "n: number",
                "s: string",
                "s.length: number",
                "match (bar.size) { number n => n; string s => s.length }: number",
            ],
        ),
    ]);
    BRACES.assert_mistakes(vec![
        (
            "string wide = «bar.size»",
            mismatch("number | string", "string"),
            "string wide = if (bar.size is string) bar.size else \"\"",
        ),
        (
            "boolean wide = «bar.size is boolean»",
            T012::NotMember {
                target: "boolean",
                found: "number | string",
            }
            .into(),
            "boolean wide = bar.size is number",
        ),
        (
            "Chart.Options options = { kind: \"bar\", size: «true» }",
            mismatch("boolean", "number | string?"),
            "Chart.Options options = { kind: \"bar\", size: \"big\" }",
        ),
    ]);
}
