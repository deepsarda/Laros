//! A field typed `this` in a saved package is the type of the object that it's read from, as the one of a binding file is
//! (API reference → 7.3 → Making a class instance, and handles).

use crate::rows_in_a_project::InProject;

use super::{DRAW, mismatch};

/// `Chain extends Link`.
const LINK_KIT: (&str, &str) = (
    ".laros/npm/link-kit.json",
    r#"{
  "exports": {
    ".": {
      "Link": { "type": { "named": { "name": "Link" } } },
      "Chain": { "type": { "named": { "name": "Chain" } } }
    }
  },
  "types": {
    "Link": {
      "fields": [
        { "name": "label", "type": "string" },
        { "name": "not", "type": "this" },
        { "name": "next", "type": { "union": ["this", "null"] } },
        { "name": "where", "type": { "function": { "params": [{ "name": "by", "type": "string" }], "returns": "this" } } }
      ]
    },
    "Chain": {
      "parents": [{ "named": { "name": "Link" } }],
      "fields": [{ "name": "length", "type": "number" }]
    }
  }
}"#,
);

const LINKS: InProject<'static> = InProject {
    before: "import { Link, Chain } from \"link-kit\"",
    beside: &[LINK_KIT],
    ..DRAW
};

#[test]
fn a_field_typed_as_this_is_the_type_of_its_object() {
    LINKS.assert_types(&[
        (
            "function Link draw(Link link) { return link.not }",
            &["link: Link", "link.not: Link"],
        ),
        (
            "function number draw(Chain chain) { return chain.not.length }",
            &[
                "chain: Chain",
                "chain.not: Chain",
                "chain.not.length: number",
            ],
        ),
        (
            "function Chain? draw(Chain chain) { return chain.next }",
            &["chain: Chain", "chain.next: Chain?"],
        ),
        (
            "function Result<Chain, JsError> draw(Chain chain) { return chain.where(\"a\") }",
            &[
                "chain: Chain",
                "\"a\": string",
                "chain.where(\"a\"): Result<Chain, JsError>",
            ],
        ),
    ]);
    LINKS.assert_mistakes(vec![(
        "function Chain draw(Link link) { return «link.not» }",
        mismatch("Link", "Chain"),
        "function Chain draw(Chain chain) { return chain.not }",
    )]);
}
