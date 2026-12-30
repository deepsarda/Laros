//! Braces build a package's object, "checked field by field, with no type name" (API reference → 7.3 → Building a
//! package's object). Where the package takes one of several objects, it's the one that the fields say.

use laros_diagnostics::messages::{T010, T015};

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::{DRAW, mismatch};

/// `pay` takes a card or a bank, which say in a field with a text which of them they are. The two that `show` takes have
/// no field in common.
const PAY_KIT: (&str, &str) = (
    ".laros/npm/pay-kit.json",
    r#"{
  "exports": {
    ".": {
      "pay": { "value": { "named": { "name": "pay" } } },
      "show": { "value": { "named": { "name": "show" } } },
      "Card": { "type": { "named": { "name": "Card" } } },
      "Bank": { "type": { "named": { "name": "Bank" } } }
    }
  },
  "types": {
    "Card": { "fields": [{ "name": "type", "type": { "text": "card" } }, { "name": "digits", "type": "string" }] },
    "Bank": {
      "fields": [
        { "name": "type", "type": { "text": "bank" } },
        { "name": "iban", "type": "string" },
        { "name": "holder", "type": "string", "optional": true }
      ]
    },
    "Point": { "fields": [{ "name": "x", "type": "number" }, { "name": "y", "type": "number" }] },
    "Place": { "fields": [{ "name": "city", "type": "string" }, { "name": "country", "type": "string", "optional": true }] },
    "pay": {
      "calls": [
        {
          "params": [{ "name": "by", "type": { "union": [{ "named": { "name": "Card" } }, { "named": { "name": "Bank" } }] } }],
          "returns": "void"
        }
      ]
    },
    "show": {
      "calls": [
        {
          "params": [
            { "name": "at", "type": { "union": [{ "named": { "name": "Point" } }, { "named": { "name": "Place" } }] } }
          ],
          "returns": "void"
        }
      ]
    }
  }
}"#,
);

/// A row is a line of the function.
const CHECKOUT: InProject<'static> = InProject {
    before: "\
import { pay, show, Card, Bank } from \"pay-kit\"
function Result<void, JsError> draw(string digits) {",
    after: "  return Ok()\n}\n",
    beside: &[PAY_KIT],
    ..DRAW
};

fn missing(record: &'static str, field: &'static str) -> Says {
    T015::MissingField { record, field }.into()
}

#[test]
fn the_text_in_a_field_says_which_object_it_is() {
    CHECKOUT.assert_right(&[
        "pay({ type: \"card\", digits: \"42\" })?",
        "pay({ digits: digits, type: \"card\" })?",
        "pay({ type: \"bank\", iban: \"IT60\" })?",
        "pay({ type: \"bank\", iban: \"IT60\", holder: \"Asha\" })?",
        // Held as the object that it is, it needs no choice.
        "Bank bank = { type: \"bank\", iban: \"IT60\" }\npay(bank)?",
    ]);
    CHECKOUT.assert_types(&[(
        "pay({ type: \"bank\", iban: digits })?",
        &[
            "\"bank\": \"bank\"",
            "digits: string",
            "{ type: \"bank\", iban: digits }: Bank",
            "pay({ type: \"bank\", iban: digits }): Result<void, JsError>",
            "pay({ type: \"bank\", iban: digits })?: void",
            "Ok(): Result<void, JsError>",
        ],
    )]);
}

#[test]
fn a_field_that_only_one_of_them_has_says_which_object_it_is() {
    CHECKOUT.assert_right(&[
        "show({ x: 1, y: 2 })?",
        "show({ city: \"Pune\" })?",
        "show({ country: \"India\", city: \"Pune\" })?",
    ]);
}

/// The error is about the object that the braces are nearly, and says nothing of the other one.
#[test]
fn a_mistake_in_the_braces_is_one_about_the_object_that_they_say_most_about() {
    CHECKOUT.assert_mistakes(vec![
        (
            "pay(«{ type: \"card\" }»)?",
            missing("Card", "digits"),
            "pay({ type: \"card\", digits: \"42\" })?",
        ),
        (
            "pay(«{ type: \"bank\", holder: \"Asha\" }»)?",
            missing("Bank", "iban"),
            "pay({ type: \"bank\", holder: \"Asha\", iban: \"IT60\" })?",
        ),
        (
            "pay(«{ iban: \"IT60\" }»)?",
            missing("Bank", "type"),
            "pay({ type: \"bank\", iban: \"IT60\" })?",
        ),
        (
            "show(«{ x: 1 }»)?",
            missing("Point", "y"),
            "show({ x: 1, y: 2 })?",
        ),
        (
            "pay({ type: \"card\", digits: \"42\", «iban»: \"IT60\" })?",
            T015::UnknownField {
                record: "Card",
                field: "iban",
                fields: "`type` and `digits`",
            }
            .into(),
            "pay({ type: \"card\", digits: \"42\" })?",
        ),
        (
            "pay({ type: \"bank\", «ibn»: \"IT60\" })?",
            T015::NearField {
                record: "Bank",
                field: "ibn",
                near: "iban",
            }
            .into(),
            "pay({ type: \"bank\", iban: \"IT60\" })?",
        ),
        (
            "pay({ type: \"card\", digits: «42» })?",
            mismatch("number", "string"),
            "pay({ type: \"card\", digits: \"42\" })?",
        ),
        (
            "show({ city: «5» })?",
            mismatch("number", "string"),
            "show({ city: \"Pune\" })?",
        ),
    ]);
}

/// They say nothing, so they're the one that needs the fewest fields.
#[test]
fn empty_braces_are_an_object_without_its_fields() {
    CHECKOUT.assert_mistakes(vec![(
        "show(«{}»)?",
        missing("Place", "city"),
        "show({ city: \"Pune\" })?",
    )]);
}

/// With quotes around its name, a field is the same one.
#[test]
fn a_field_with_its_name_in_quotes_counts_too() {
    CHECKOUT.assert_right(&["pay({ \"type\": \"bank\", \"iban\": \"IT60\" })?"]);
    CHECKOUT.assert_mistakes(vec![(
        "pay({ type: «\"cash\"», digits: \"42\" })?",
        T010::Mismatch {
            found: "string",
            expected: "\"card\"",
        }
        .into(),
        "pay({ type: \"card\", digits: \"42\" })?",
    )]);
}
