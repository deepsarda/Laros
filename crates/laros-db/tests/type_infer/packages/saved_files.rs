//! The saved file of a package: where it lies, what the types in it become, and one that can't be read (API reference →
//! 7.3 npm packages and JavaScript → How JavaScript's types cross).

use laros_diagnostics::messages::F062;

use crate::programs::{Program, types_beside_errors_of_imports};
use crate::rows_in_a_project::InProject;

use super::{CHART_KIT, DRAW};

/// One object with a field of each type.
const FACTS: (&str, &str) = (
    ".laros/npm/facts.json",
    r#"{
  "exports": { ".": { "facts": { "value": { "named": { "name": "Facts" } } } } },
  "types": {
    "Facts": {
      "fields": [
        { "name": "when", "type": { "named": { "name": "Date" } } },
        { "name": "buffer", "type": { "named": { "name": "Buffer" } } },
        { "name": "view", "type": { "named": { "name": "Uint8Array" } } },
        { "name": "memory", "type": { "named": { "name": "ArrayBuffer" } } },
        { "name": "missing", "type": { "union": ["number", "undefined"] } },
        { "name": "empty", "type": { "union": ["null", "boolean", "undefined"] } },
        { "name": "left", "type": "string", "optional": true },
        { "name": "both", "type": { "union": ["string", "null"] }, "optional": true },
        { "name": "any", "type": "unknown" },
        { "name": "table", "type": { "named": { "name": "WeakMap", "args": ["string", "number"] } } }
      ]
    }
  }
}"#,
);

#[test]
fn a_type_of_javascript_is_read_as_the_one_that_laros_has_for_it() {
    let facts = InProject {
        before: "import { facts } from \"facts\"",
        beside: &[FACTS],
        ..DRAW
    };
    facts.assert_types(&[
        (
            "function Instant draw() { return facts.when }",
            &["facts: Facts", "facts.when: Instant"],
        ),
        (
            "function List<Bytes> draw() { return [facts.buffer, facts.view, facts.memory] }",
            &[
                "facts: Facts",
                "facts.buffer: Bytes",
                "facts: Facts",
                "facts.view: Bytes",
                "facts: Facts",
                "facts.memory: Bytes",
                "[facts.buffer, facts.view, facts.memory]: List<Bytes>",
            ],
        ),
        // `undefined` and an optional property are `null`, and one `?` is enough for both.
        (
            "function number? draw() { return facts.missing }",
            &["facts: Facts", "facts.missing: number?"],
        ),
        (
            "function boolean? draw() { return facts.empty }",
            &["facts: Facts", "facts.empty: boolean?"],
        ),
        (
            "function List<string?> draw() { return [facts.left, facts.both] }",
            &[
                "facts: Facts",
                "facts.left: string?",
                "facts: Facts",
                "facts.both: string?",
                "[facts.left, facts.both]: List<string?>",
            ],
        ),
        // `unknown`, and a type that Laros has nothing for.
        (
            "function List<JsValue> draw() { return [facts.any, facts.table] }",
            &[
                "facts: Facts",
                "facts.any: JsValue",
                "facts: Facts",
                "facts.table: JsValue",
                "[facts.any, facts.table]: List<JsValue>",
            ],
        ),
    ]);
}

/// The `/` in its name makes a folder: `.laros/npm/@charts/kit.json`.
#[test]
fn a_package_with_a_scope_has_its_file_in_a_folder() {
    let scoped = InProject {
        before: "\
import { measure } from \"@charts/kit\"
import { darker } from \"@charts/kit/colors\"",
        beside: &[(".laros/npm/@charts/kit.json", CHART_KIT.1)],
        ..DRAW
    };
    scoped.assert_types(&[
        (
            "function Result<number, JsError> draw() { return measure(\"tea\") }",
            &[
                "\"tea\": string",
                "measure(\"tea\"): Result<number, JsError>",
            ],
        ),
        (
            "function Result<string, JsError> draw() { return darker(\"red\") }",
            &[
                "\"red\": string",
                "darker(\"red\"): Result<string, JsError>",
            ],
        ),
    ]);
}

/// Each import says so. Nothing is known of such a package, as of one that nobody has saved, so what uses it has no
/// error.
#[test]
fn a_saved_file_that_cannot_be_read_is_an_error_at_its_imports_and_nowhere_else() {
    let whole = CHART_KIT.1;
    let texts = [
        "",
        "{",
        "[]",
        "{ \"exports\": 5, \"types\": {} }",
        "{ \"exports\": { \".\": { \"measure\": { \"value\": \"text\" } } }, \"types\": {} }",
        &whole[..whole.len() / 2],
        &whole[..whole.trim_end().len() - 1],
    ];
    let rows: [(&str, &[&str]); 2] = [
        (
            "function number draw() { return measure(\"tea\") }",
            &["\"tea\": string", "measure(\"tea\"): Unknown"],
        ),
        (
            "function string draw(Chart.Bar bar) { return bar.label.anything() }",
            &[
                "bar: Unknown",
                "bar.label: Unknown",
                "bar.label.anything(): Unknown",
            ],
        ),
    ];
    for text in texts {
        for (row, types) in rows {
            let program = Program {
                path: DRAW.path,
                item: DRAW.item,
                source: &format!("{}\n{row}\n", DRAW.before),
                beside: &[(CHART_KIT.0, text)],
            };
            // The three imports are the first lines of `DRAW`.
            let unreadable = [1, 2, 3].map(|line| {
                let package = "chart-kit";
                (line, F062 { package }.into())
            });
            let found = types_beside_errors_of_imports(program, &unreadable);
            let types = types.iter().map(ToString::to_string).collect();
            assert_eq!(found, Ok(types), "{text}");
        }
    }
}
