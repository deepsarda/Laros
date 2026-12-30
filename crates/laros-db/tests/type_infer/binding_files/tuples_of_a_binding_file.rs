//! "A tuple of mixed types fits a record of yours by position, the one place field order means anything. An item that may
//! be left out, `number?`, is a nullable one. A tuple whose items share a type is a list" (API reference → 7.3 →
//! Receiving).

use laros_diagnostics::messages::{T010, T024};

use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

use super::{DB, LIB};

const FILE: (&str, &str) = ("bindings/tuples.ts", include_str!("tuples.ts"));

const RECORDS: &str = "\
import { createBucket, counted, named, maybe, many, first, nested, put, Entry, entry, marked, words } from \"~/bindings/tuples.ts\"
import { some, none, kinds, timed, step, rows, Bucket } from \"~/bindings/tuples.ts\"
newtype RowId(string)
record Created { Bucket bucket }
record Count { string title; number count }
record Swapped { number count; string title }
record Noted { string title; number count; string note }
record Open { string title; number count; string? note; number more = 1 }
record First { Count pair }
record FirstSwapped { Swapped pair }
record Nested { Count one; boolean isOn }
record NestedSwapped { Swapped one; boolean isOn }
record Place { string name; number region }
record Placed { Place bucket }
union Plan = Free | Paid
union NamedPlan = @named(\"free\") Free | @named(\"paid\") Paid
record Step { Plan plan; number at }
record NamedStep { NamedPlan plan; number at }
record Marked { number it; boolean isOn }";

/// A row is a whole function `show` of an ordinary file.
const TUPLES: InProject<'static> = InProject {
    path: "lib/tuples.lr",
    before: RECORDS,
    beside: &[FILE],
    ..LIB
};

/// A row is a whole function `load` of a database file.
const STORED: InProject<'static> = InProject {
    path: "db/tuples.lr",
    before: RECORDS,
    beside: &[FILE],
    ..DB
};

fn mismatch(found: &'static str, expected: &'static str) -> Says {
    does_not_fit(found, expected).into()
}

/// What an item of the `tuple` is, and the field of the `record` that stands at its place.
fn differs(
    (tuple, item): (&'static str, &'static str),
    record: &'static str,
    (field, written): (&'static str, &'static str),
) -> Says {
    T010::ItemDiffers {
        record,
        tuple,
        field,
        item,
        written,
    }
    .into()
}

/// Whatever the fields are called. The items behind the last field are left out, like the `unknown` of `createBucket`.
#[test]
fn a_tuple_is_held_as_a_record_by_the_order_of_its_fields() {
    TUPLES.assert_types(&[
        (
            "function Result<string, JsError> show() { Created made = createBucket(\"tea\")?\n return Ok(made.bucket.region) }",
            &[
                "\"tea\": string",
                "createBucket(\"tea\"): Result<[Bucket, unknown], JsError>",
                "createBucket(\"tea\")?: [Bucket, unknown]",
                "made: Created",
                "made.bucket: Bucket",
                "made.bucket.region: string",
                "Ok(made.bucket.region): Result<string, JsError>",
            ],
        ),
        (
            "function Result<number, JsError> show() { Count it = counted(\"tea\")?\n return Ok(it.count) }",
            &[
                "\"tea\": string",
                "counted(\"tea\"): Result<[string, number], JsError>",
                "counted(\"tea\")?: [string, number]",
                "it: Count",
                "it.count: number",
                "Ok(it.count): Result<number, JsError>",
            ],
        ),
    ]);
    TUPLES.assert_right(&[
        "function Result<Count, JsError> show() { return counted(\"tea\") }",
        "function Result<Count?, JsError> show() { return maybe() }",
        "function Result<List<Count>, JsError> show() { return many() }",
        // Inside an object, and inside another tuple.
        "function Result<First, JsError> show() { return first() }",
        "function Result<Nested, JsError> show() { return nested() }",
        // An item that may be left out needs a field that may be `null`. One more field needs a default, or to be nullable.
        "function Result<Open, JsError> show() { return named() }",
        "function Result<Open, JsError> show() { return counted(\"tea\") }",
        "function Result<Count, JsError> show() { return named() }",
        // `Entry<string, number>`, and a tuple of what it's given.
        "function Result<Count, JsError> show() { return entry() }",
        "function Count show(Entry<string, number> it) { return it }",
        "function Result<Marked, JsError> show() { return marked(5) }",
        // The other way round.
        "function Result<void, JsError> show(Count it) { return put(it) }",
        "function Result<void, JsError> show() { return put(Count { title: \"tea\", count: 1 }) }",
    ]);
}

#[test]
fn a_tuple_in_another_order_or_with_too_few_items_is_an_error() {
    let swapped = || {
        let first_item = ("[string, number]", "string");
        differs(first_item, "Swapped", ("count", "number"))
    };
    TUPLES.assert_mistakes(vec![
        (
            "function Result<Swapped, JsError> show() { return Ok(«counted(\"tea\")?») }",
            swapped(),
            "function Result<Count, JsError> show() { return Ok(counted(\"tea\")?) }",
        ),
        (
            "function Result<List<Swapped>, JsError> show() { return Ok(«many()?») }",
            swapped(),
            "function Result<List<Count>, JsError> show() { return Ok(many()?) }",
        ),
        // Inside an object, and inside another tuple.
        (
            "function Result<FirstSwapped, JsError> show() { return Ok(«first()?») }",
            swapped(),
            "function Result<First, JsError> show() { return Ok(first()?) }",
        ),
        (
            "function Result<NestedSwapped, JsError> show() { return Ok(«nested()?») }",
            swapped(),
            "function Result<Nested, JsError> show() { return Ok(nested()?) }",
        ),
        (
            "function Result<Noted, JsError> show() { return Ok(«counted(\"tea\")?») }",
            T010::FieldNotReceived {
                to: "Noted",
                field: "note",
                from: "[string, number]",
            }
            .into(),
            "function Result<Open, JsError> show() { return Ok(counted(\"tea\")?) }",
        ),
        (
            "function Result<Noted, JsError> show() { return Ok(«named()?») }",
            differs(
                ("[title: string, count: number, note?: string]", "string?"),
                "Noted",
                ("note", "string"),
            ),
            "function Result<Open, JsError> show() { return Ok(named()?) }",
        ),
        (
            "function Result<Marked, JsError> show() { return Ok(«marked(\"tea\")?») }",
            differs(
                ("[T, boolean]<string>", "string"),
                "Marked",
                ("it", "number"),
            ),
            "function Result<Marked, JsError> show() { return Ok(marked(5)?) }",
        ),
        // Given to a function that takes one.
        (
            "function Result<void, JsError> show(Swapped it) { return put(«it») }",
            swapped(),
            "function Result<void, JsError> show(Count it) { return put(it) }",
        ),
        // It's no list, and a list is no record.
        (
            "function Result<List<string>, JsError> show() { return Ok(«counted(\"tea\")?») }",
            mismatch("[string, number]", "List<string>"),
            "function Result<List<string>, JsError> show() { return Ok(words()?) }",
        ),
        (
            "function Result<Count, JsError> show() { return Ok(«words()?») }",
            mismatch("List<string>", "Count"),
            "function Result<Count, JsError> show() { return Ok(counted(\"tea\")?) }",
        ),
        (
            "function Result<Count, JsError> show() { return Ok(«maybe()?») }",
            T010::MaybeNull {
                found: "[string, number]?",
            }
            .into(),
            "function Result<Count?, JsError> show() { return Ok(maybe()?) }",
        ),
    ]);
}

/// The order is right there, so the advice is that of any other field.
#[test]
fn an_item_at_the_right_place_has_the_advice_of_its_own_mistake() {
    TUPLES.assert_mistakes(vec![
        (
            "function Result<Placed, JsError> show() { return Ok(«createBucket(\"tea\")?») }",
            T010::FieldDiffers {
                from: "Bucket",
                field: "region",
                found: "string",
                to: "Place",
                expected: "number",
            }
            .into(),
            "function Result<Created, JsError> show() { return Ok(createBucket(\"tea\")?) }",
        ),
        (
            "function Result<Step, JsError> show() { return Ok(«step()?») }",
            T010::FieldTextsNotNamed {
                from: "[\"free\" | \"paid\", number]",
                field: "plan",
                found: "\"free\" | \"paid\"",
                to: "Step",
                expected: "Plan",
                line: "union Plan = @named(\"free\") Free | @named(\"paid\") Paid",
            }
            .into(),
            "function Result<NamedStep, JsError> show() { return Ok(step()?) }",
        ),
    ]);
}

/// "Laros has no tuples", so a value of one is held as a record first.
#[test]
fn an_item_of_a_tuple_is_not_read_by_its_number() {
    TUPLES.assert_mistakes(vec![
        (
            "function Result<string, JsError> show() { return Ok(«(counted(\"tea\")?)[0]») }",
            T024::ItemOfTuple {
                found: "[string, number]",
            }
            .into(),
            "function Result<string, JsError> show() { Count it = counted(\"tea\")?\n return Ok(it.title) }",
        ),
        (
            "function Result<string?, JsError> show() { return Ok(«(maybe()?)[0]») }",
            T024::ItemOfTuple {
                found: "[string, number]",
            }
            .into(),
            "function Result<string?, JsError> show() { Count? it = maybe()?\n return Ok(it?.title) }",
        ),
    ]);
    TUPLES.assert_right(&[
        "function Result<string?, JsError> show() { return Ok((words()?)[0]) }",
        "function Result<Count?, JsError> show() { return Ok((many()?)[0]) }",
    ]);
}

#[test]
fn a_tuple_of_a_database_call_is_read_into_your_record() {
    STORED.assert_mistakes(vec![
        (
            "tag Shop\nrecord Row { boolean done; RowId id }\n@reads(Shop) function List<Row> load() { return «rows()?» }",
            differs(
                ("[id: string, done: boolean | null]", "string"),
                "Row",
                ("done", "boolean"),
            ),
            "tag Shop\nrecord Row { RowId id; boolean? done }\n@reads(Shop) function List<Row> load() { return rows()? }",
        ),
        // `null` is only read into a field that may be `null`, or has a default.
        (
            "tag Shop\nrecord Row { RowId id; boolean done }\n@reads(Shop) function List<Row> load() { return «rows()?» }",
            differs(
                ("[id: string, done: boolean | null]", "boolean?"),
                "Row",
                ("done", "boolean"),
            ),
            "tag Shop\nrecord Row { RowId id; boolean done = false }\n@reads(Shop) function List<Row> load() { return rows()? }",
        ),
    ]);
}

/// It may be a list or a tuple, or it has a part that isn't read yet.
#[test]
fn a_tuple_that_nobody_can_tell_from_a_list_has_no_error() {
    TUPLES.assert_right(&[
        "function Result<List<string>, JsError> show() { return Ok(some()?) }",
        "function Result<Count, JsError> show() { return Ok(some()?) }",
        "function Result<List<string>, JsError> show() { return Ok(none()?) }",
        "function Result<List<string>, JsError> show() { return Ok(kinds()?) }",
        "record Timed { number ms; boolean isOn; string kind }\nfunction Result<Timed, JsError> show() { return Ok(timed()?) }",
    ]);
}
