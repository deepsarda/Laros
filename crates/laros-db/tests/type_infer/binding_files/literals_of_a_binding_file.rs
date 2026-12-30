//! "A plain literal says its own type: `export const limit = 5` is a `number`, `name = \"SlugTaken\"` in a class a
//! `string`, and so is the parameter in `greet(name = \"you\")`" (Language specification → Modules → Binding files, rule 1).

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

use super::LIB;

/// A row is a whole function `show` of an ordinary file. No type is written in the binding file but what `greet` gives.
const GREETINGS: InProject<'static> = InProject {
    path: "lib/greet.lr",
    before: "import { limit, title, isOpen, greet, Refused } from \"~/bindings/greetings.ts\"",
    beside: &[(
        "bindings/greetings.ts",
        "\
export const limit = 5;
export const title = \"Guests\";
export const isOpen = true;
export function greet(name = \"you\", times = 2): string { return name.repeat(times); }
export class Refused {
  reason = \"full\";
  constructor(readonly code = 1) {}
}
",
    )],
    ..LIB
};

#[test]
fn a_literal_of_a_binding_file_has_its_type() {
    GREETINGS.assert_types(&[
        ("function number show() { return limit }", &["limit: number"]),
        ("function string show() { return title }", &["title: string"]),
        (
            "function boolean show() { return isOpen }",
            &["isOpen: boolean"],
        ),
        (
            "function string show(Refused refused) { return \"@{refused.reason} @{refused.code}\" }",
            &[
                "refused: Refused",
                "refused.reason: string",
                "refused: Refused",
                "refused.code: number",
                "\"@{refused.reason} @{refused.code}\": string",
            ],
        ),
        (
            "function Result<string, JsError> show() { return greet(\"Asha\", 3) }",
            &[
                "\"Asha\": string",
                "3: number",
                "greet(\"Asha\", 3): Result<string, JsError>",
            ],
        ),
        // A parameter with a default can be left out.
        (
            "function Result<string, JsError> show() { return greet() }",
            &["greet(): Result<string, JsError>"],
        ),
        (
            "function Result<Refused, JsError> show() { return Refused() }",
            &["Refused(): Result<Refused, JsError>"],
        ),
    ]);
}

#[test]
fn a_literal_has_to_fit_where_it_goes() {
    let mismatch = |found, expected| does_not_fit(found, expected).into();
    GREETINGS.assert_mistakes(vec![
        (
            "function string show() { return «limit» }",
            mismatch("number", "string"),
            "function string show() { return \"@{limit}\" }",
        ),
        (
            "function number show() { return «title» }",
            mismatch("string", "number"),
            "function number show() { return title.length }",
        ),
        (
            "function string show() { return «isOpen» }",
            mismatch("boolean", "string"),
            "function string show() { return if (isOpen) \"Come in\" else \"Closed\" }",
        ),
        (
            "function number show(Refused refused) { return «refused.reason» }",
            mismatch("string", "number"),
            "function number show(Refused refused) { return refused.code }",
        ),
        (
            "function Result<string, JsError> show() { return greet(«5») }",
            mismatch("number", "string"),
            "function Result<string, JsError> show() { return greet(\"5\") }",
        ),
        (
            "function Result<string, JsError> show() { return greet(\"Asha\", «\"3\"») }",
            mismatch("string", "number"),
            "function Result<string, JsError> show() { return greet(\"Asha\", 3) }",
        ),
        (
            "function Result<Refused, JsError> show() { return Refused(«\"2\"») }",
            mismatch("string", "number"),
            "function Result<Refused, JsError> show() { return Refused(2) }",
        ),
    ]);
}

/// It's any `number` and any `string`, and not only the one that stands there today.
#[test]
fn a_literal_may_be_compared_with_any_value_of_its_type() {
    GREETINGS.assert_right(&[
        "function boolean show() { return limit == 6 }",
        "function boolean show() { return title == \"Members\" }",
        "function boolean show(Refused refused) { return refused.reason != \"late\" && refused.code > 4 }",
        "function string show() { return match (title) { \"Members\" => \"Hello\"; _ => title } }",
        "function string show() { return if (isOpen) \"Come in\" else title }",
    ]);
}
