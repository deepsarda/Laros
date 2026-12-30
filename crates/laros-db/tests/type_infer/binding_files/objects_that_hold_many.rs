//! Objects that hold many things without being a list: `[index: number]`, `[Symbol.iterator]` and `[name: string]`.
//! "A package's plain iterable is read with `for`" (API reference → 7.3 → Reading a package's stream), and "where the
//! package takes an index signature, which declares every name: a bare name is a key" (Building a package's object).

use laros_diagnostics::messages::{T015, T020, T024};

use crate::programs::{Says, does_not_fit};

use super::DRAWING;

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

#[test]
fn a_for_and_an_index_read_what_an_object_holds() {
    DRAWING.assert_types(&[
        (
            "function string? sketch(Circles all) { return all[0]?.name }",
            &[
                "all: Circles",
                "0: number",
                "all[0]: Circle?",
                "all[0]?.name: string?",
            ],
        ),
        (
            "function Result<Circle, JsError> sketch(Circles all) { return all.item(all.length - 1) }",
            &[
                "all: Circles",
                "all: Circles",
                "all.length: number",
                "1: number",
                "all.length - 1: number",
                "all.item(all.length - 1): Result<Circle, JsError>",
            ],
        ),
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function void sketch(Circles all) { for (string one of «all») { string same = one } }",
            T020::ElementMismatch {
                declared: "string",
                actual: "Circle",
            }
            .into(),
            "function void sketch(Circles all) { for (Circle one of all) { string same = one.name } }",
        ),
        // `Names` has only `[Symbol.iterator]`.
        (
            "function void sketch(Names all) { for (number one of «all») { number same = one } }",
            T020::ElementMismatch {
                declared: "number",
                actual: "string",
            }
            .into(),
            "function Result<void, JsError> sketch() { for (string one of names()?) { string same = one }\n return Ok() }",
        ),
        (
            "function Circle sketch(Circles all) { return «all[0]» }",
            mismatch("Circle?", "Circle"),
            "function Circle? sketch(Circles all) { return all[0] }",
        ),
        (
            "function Circle? sketch(Circles all) { return all[«\"first\"»] }",
            T024::IndexNotNumber { found: "string" }.into(),
            "function Circle? sketch(Circles all) { return all[1] }",
        ),
    ]);
}

/// A `Circle` holds nothing that way, and all its parents are known.
#[test]
fn an_object_that_holds_nothing_is_refused_by_a_for_and_an_index() {
    DRAWING.assert_mistakes(vec![
        (
            "function void sketch(Circle circle) { for (number tag of «circle») { number same = tag } }",
            T020::NotIterable { found: "Circle" }.into(),
            "function void sketch(Circle circle) { for (number tag of circle.tags) { number same = tag } }",
        ),
        (
            "function number? sketch(Circle circle) { return «circle[0]» }",
            T024::NotIndexable { found: "Circle" }.into(),
            "function number? sketch(Circle circle) { return circle.tags[0] }",
        ),
    ]);
}

/// `{ size: number; [name: string]: unknown }`.
#[test]
fn an_object_with_an_index_signature_may_have_any_name_beside_its_fields() {
    DRAWING.assert_types(&[
        (
            "function number sketch(Bag bag) { return bag.size }",
            &["bag: Bag", "bag.size: number"],
        ),
        (
            "function string sketch(Bag bag) { return bag.colour }",
            &["bag: Bag", "bag.colour: Unknown"],
        ),
    ]);
    DRAWING.assert_right(&[
        "function Result<void, JsError> sketch() { return pack({ size: 3 }) }",
        "function Result<void, JsError> sketch() { return tagged({ status: \"open\", \"by-hand\": \"yes\" }) }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function string sketch(Bag bag) { return «bag.size» }",
            mismatch("number", "string"),
            "function string sketch(Bag bag) { return \"@{bag.size}\" }",
        ),
        (
            "function Result<void, JsError> sketch() { return pack({ size: «\"3\"», colour: \"red\" }) }",
            mismatch("string", "number"),
            "function Result<void, JsError> sketch() { return pack({ size: 3, colour: \"red\" }) }",
        ),
        (
            "function Result<void, JsError> sketch() { return pack(«{ colour: \"red\" }») }",
            T015::MissingField {
                record: "Bag",
                field: "size",
            }
            .into(),
            "function Result<void, JsError> sketch() { return pack({ colour: \"red\", size: 3 }) }",
        ),
    ]);
}
