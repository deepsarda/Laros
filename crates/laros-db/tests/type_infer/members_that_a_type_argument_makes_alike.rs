//! "The check that no value fits two members runs wherever type arguments are written or inferred … Where a type
//! argument is itself a type parameter, inside generic code, the check waits, and runs where that parameter gets a
//! type" (Language specification → Types → Generic unions). What a union says of the members it's declared with is in
//! the tests of `type_decls`.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T034;

use crate::rows_in_a_project::assert_files;

const ABOVE: &str = "\
record Price { number paise }
union OrText<T> = type T | string
union Either<A, B> = type A | type B
function OrText<V> wrap<V>(V v) { return v }
";

fn two_strings() -> Message {
    T034::TwoAlike {
        union: "OrText<string>",
        member: "string",
        found: "string",
    }
    .into()
}

/// Checks declarations below those above, each in a file of its own.
#[track_caller]
fn assert_says(rows: Vec<(&str, Vec<Message>)>) {
    let files: Vec<(String, Vec<Message>)> = rows
        .into_iter()
        .map(|(row, says)| (format!("{ABOVE}{row}\n"), says))
        .collect();
    let files = files.iter();
    let files = files.map(|(text, says)| ("lib/a.lr", text.as_str(), says.clone()));
    assert_files(&[], files.collect());
}

/// The value that goes in, and what reads the variable, have no error beside it.
#[test]
fn a_union_with_two_members_of_one_type_is_refused_where_its_written() {
    assert_says(vec![
        ("«OrText<string>» label = \"x\"", vec![two_strings()]),
        (
            "function void show() {\n  «OrText<string>» label = \"x\"\n  log.info(\"a\", label: label)\n}",
            vec![two_strings()],
        ),
        (
            "function void show(«OrText<string>» label) { log.info(\"a\") }",
            vec![two_strings()],
        ),
        (
            "function «OrText<string>» show() { return \"x\" }",
            vec![two_strings()],
        ),
        (
            "record Shown { «OrText<string>» label }",
            vec![two_strings()],
        ),
        (
            "record Shown { List<«OrText<string>»> labels }",
            vec![two_strings()],
        ),
        (
            "«Either<number, number>» size = 1",
            vec![
                T034::TwoAlike {
                    union: "Either<number, number>",
                    member: "number",
                    found: "number",
                }
                .into(),
            ],
        ),
        // Two types, and a string fits both.
        (
            "function void show(«OrText<Markup>» label) { log.info(\"a\") }",
            vec![
                T034::FitsBoth {
                    ty: "string",
                    union: "OrText<Markup>",
                    first: "Markup",
                    second: "string",
                }
                .into(),
            ],
        ),
    ]);
}

#[test]
fn a_call_that_makes_two_members_alike_is_refused() {
    assert_says(vec![
        (
            "function void show(string name) { log.info(\"a\", name: «wrap(name)») }",
            vec![two_strings()],
        ),
        (
            "function void show(Price price) { log.info(\"a\", price: wrap(price)) }",
            vec![],
        ),
    ]);
}

#[test]
fn members_that_stay_apart_are_right() {
    assert_says(vec![
        ("OrText<Price> shown = \"Call us\"", vec![]),
        (
            "function OrText<Price> show(Price price) { return price }",
            vec![],
        ),
        ("record Shown { List<OrText<number>> labels }", vec![]),
        ("Either<number, string> size = 1", vec![]),
        // Nobody knows yet what `V` is.
        (
            "function List<OrText<V>> all<V>(V first) { return [first, \"none\"] }",
            vec![],
        ),
    ]);
}
