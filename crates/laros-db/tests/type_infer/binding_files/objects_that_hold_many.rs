//! Objects that hold many things without being a list: `[index: number]`, `[Symbol.iterator]` and `[name: string]`.
//! "A package's plain iterable is read with `for`" (API reference → 7.3 → Reading a package's stream), and "where the
//! package takes an index signature, which declares every name: a bare name is a key" (Building a package's object).

use laros_diagnostics::messages::{T010, T014, T015, T020, T024};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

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
            &["bag: Bag", "bag.colour: JsValue"],
        ),
    ]);
    DRAWING.assert_right(&[
        "function string sketch(Bag bag) { return if (bag.colour is string) bag.colour else \"\" }",
        "function Result<void, JsError> sketch() { return pack({ size: 3 }) }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function string sketch(Bag bag) { return «bag.colour.name» }",
            T014::InsideJsValue { name: "name" }.into(),
            "function string sketch(Bag bag) { Named colour = bag.colour\n return colour.name }",
        ),
        (
            "function string sketch(Bag bag) { return «bag.colour()» }",
            T015::JsValueCall {}.into(),
            "function string sketch(Bag bag) { return bag.colour }",
        ),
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

/// "Only an index signature, `{ [name: string]: T }`: `Map<string, T>`", in an alias, an interface and in place.
#[test]
fn an_object_with_any_names_and_nothing_else_is_a_map() {
    DRAWING.assert_types(&[
        (
            "function Result<Map<string, number>, JsError> sketch() { return points() }",
            &["points(): Result<Map<string, number>, JsError>"],
        ),
        (
            "function Result<Map<string, string>, JsError> sketch() { return colours() }",
            &["colours(): Result<Map<string, string>, JsError>"],
        ),
        (
            "function Result<Map<string, Map<string, number>>, JsError> sketch() { return totals() }",
            &["totals(): Result<Map<string, Map<string, number>>, JsError>"],
        ),
        (
            "function Result<number?, JsError> sketch() { return points()[\"tea\"] }",
            &[
                "points(): Map<string, number>",
                "\"tea\": string",
                "points()[\"tea\"]: Result<number?, JsError>",
            ],
        ),
        (
            "function Result<number?, JsError> sketch() { return totals()[\"tea\"][\"june\"] }",
            &[
                "totals(): Map<string, Map<string, number>>",
                "\"tea\": string",
                "totals()[\"tea\"]: Map<string, number>?",
                "\"june\": string",
                "totals()[\"tea\"][\"june\"]: Result<number?, JsError>",
            ],
        ),
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function Map<string, string> sketch(Points all) { return «all» }",
            mismatch("Map<string, number>", "Map<string, string>"),
            "function Map<string, number> sketch(Points all) { return all }",
        ),
        (
            "function number sketch(Points all) { return «all[\"tea\"]» }",
            mismatch("number?", "number"),
            "function number? sketch(Points all) { return all[\"tea\"] }",
        ),
        (
            "function number? sketch(Points all) { return all[«1»] }",
            mismatch("number", "string"),
            "function number? sketch(Points all) { return all[\"1\"] }",
        ),
    ]);
}

/// "Where the package takes an index signature, which declares every name: a bare name is a key … A key that isn't a name
/// is quoted." In a map of your own, a bare name is no key.
#[test]
fn an_object_with_any_names_is_given_in_braces_or_as_a_map() {
    DRAWING.assert_right(&[
        "function Result<void, JsError> sketch() { return tagged({ status: \"open\", \"by-hand\": \"yes\" }) }",
        "function Result<void, JsError> sketch() { return send({}) }",
        "function Result<void, JsError> sketch(string name) { return send({ (name): 1 }) }",
        "function Result<void, JsError> sketch() { Style style = { size: Small, colours: { ink: \"red\" } }\n return make(style) }",
    ]);
    DRAWING.assert_mistakes(vec![
        (
            "function Result<void, JsError> sketch() { return send({ tea: «\"3\"» }) }",
            mismatch("string", "number"),
            "function Result<void, JsError> sketch() { return send({ tea: 3 }) }",
        ),
        (
            "function Result<void, JsError> sketch(Map<string, string> all) { return send(«all») }",
            mismatch("Map<string, string>", "Map<string, number>"),
            "function Result<void, JsError> sketch(Map<string, number> all) { return send(all) }",
        ),
        (
            "function Result<void, JsError> sketch() { return make({ size: Small, colours: { ink: «3» } }) }",
            mismatch("number", "string"),
            "function Result<void, JsError> sketch() { return make({ size: Small, colours: { ink: \"red\" } }) }",
        ),
        (
            "function Result<void, JsError> sketch() { Map<string, number> all = { «tea»: 3 }\n return send(all) }",
            T010::BareKey { name: "tea" }.into(),
            "function Result<void, JsError> sketch() { Map<string, number> all = { \"tea\": 3 }\n return send(all) }",
        ),
    ]);
}

/// The same in a `db/` file, where each value is decoded.
#[test]
fn a_database_reads_an_object_with_any_names_as_a_map() {
    let database = InProject {
        path: "db/sketch.lr",
        before: "import { points } from \"~/bindings/drawing.ts\"\ntag Shop",
        ..DRAWING
    };
    database.assert_mistakes(vec![(
        "@reads(Shop)\nfunction Map<string, string> sketch() { return «points()?» }",
        mismatch("Map<string, number>", "Map<string, string>"),
        "@reads(Shop)\nfunction Map<string, number> sketch() { return points()? }",
    )]);
}

/// TypeScript calls `{ [name: string]: number }` a `Record<string, number>` too. A file may use that name for a type of its
/// own, like the lines that a name server keeps.
#[test]
fn a_type_called_record_is_the_files_own_beside_objects_with_any_names() {
    let with_records = InProject {
        before: "import { Record, found, counts, keep, send } from \"~/bindings/names.ts\"",
        beside: &[(
            "bindings/names.ts",
            "\
export type Record = { id: string };
export function found(): Record { return { id: \"\" }; }
export function counts(): { [name: string]: number } { return {}; }
export function keep(it: Record): void {}
export function send(counts: { [name: string]: number }): void {}
",
        )],
        ..DRAWING
    };
    with_records.assert_types(&[
        (
            "function Result<Map<string, number>, JsError> sketch() { return counts() }",
            &["counts(): Result<Map<string, number>, JsError>"],
        ),
        (
            "function Result<Record, JsError> sketch() { return found() }",
            &["found(): Result<Record, JsError>"],
        ),
    ]);
    with_records.assert_mistakes(vec![
        (
            "function Result<void, JsError> sketch() { return send({ id: «\"a\"» }) }",
            mismatch("string", "number"),
            "function Result<void, JsError> sketch() { return send({ id: 1 }) }",
        ),
        (
            "function Result<void, JsError> sketch() { return keep({ id: «1» }) }",
            mismatch("number", "string"),
            "function Result<void, JsError> sketch() { return keep({ id: \"a\" }) }",
        ),
    ]);
}
