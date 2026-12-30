//! What a test for `null` still says once a part has been assigned.

use laros_diagnostics::messages::{T014, T016};

use crate::programs::Says;

use super::{In, assert_errors, assert_types};

#[test]
fn assigning_a_part_leaves_what_a_test_said_about_the_rest() {
    use In::Function;
    assert_types(&[
        (
            Function,
            "mut Profile? user = maybe\nif (user != null) {\n  user.age = 1\n  user.name = \"a\"\n}",
            &[
                "maybe: Profile?",
                "user: Profile?",
                "null: Profile?",
                "user != null: boolean",
                "user: Profile",
                "user.age: number",
                "1: number",
                "user: Profile",
                "user.name: string",
                "\"a\": string",
            ],
        ),
        // A part beside the tested one, and one below it.
        (
            Function,
            "mut Profile p = who\nif (p.home != null) {\n  p.age = 1\n  p.home.city = \"Surat\"\n  string city = p.home.city\n}",
            &[
                "who: Profile",
                "p: Profile",
                "p.home: Address?",
                "null: Address?",
                "p.home != null: boolean",
                "p: Profile",
                "p.age: number",
                "1: number",
                "p: Profile",
                "p.home: Address",
                "p.home.city: string",
                "\"Surat\": string",
                "p: Profile",
                "p.home: Address",
                "p.home.city: string",
            ],
        ),
        // An item, and an entry.
        (
            Function,
            "mut List<string>? xs = words\nif (xs == null) { return }\nxs[0] = \"b\"\nnumber n = xs.length",
            &[
                "words: List<string>",
                "xs: List<string>?",
                "null: List<string>?",
                "xs == null: boolean",
                "xs: List<string>",
                "0: number",
                "xs[0]: string",
                "\"b\": string",
                "xs: List<string>",
                "xs.length: number",
            ],
        ),
        (
            Function,
            "mut Map<string, number>? counts = ages\nif (counts == null) { return }\ncounts[key] = 4\nnumber n = counts.length",
            &[
                "ages: Map<string, number>",
                "counts: Map<string, number>?",
                "null: Map<string, number>?",
                "counts == null: boolean",
                "counts: Map<string, number>",
                "key: string",
                "counts[key]: number",
                "4: number",
                "counts: Map<string, number>",
                "counts.length: number",
            ],
        ),
        // A loop that assigns only a part.
        (
            Function,
            "mut Profile? user = maybe\nif (user != null) {\n  for (Todo todo of all) { user.age += 1 }\n  user.name = \"a\"\n}",
            &[
                "maybe: Profile?",
                "user: Profile?",
                "null: Profile?",
                "user != null: boolean",
                "all: List<Todo>",
                "user: Profile",
                "user.age: number",
                "1: number",
                "user: Profile",
                "user.name: string",
                "\"a\": string",
            ],
        ),
    ]);
}

#[test]
fn assigning_a_part_ends_what_a_test_said_about_it_and_about_what_is_below() {
    use In::Function;
    let nullable = |inner, name| -> Says { T014::NullableReceiver { inner, name }.into() };
    assert_errors(vec![
        (
            Function,
            "mut Profile p = who\nif (p.home != null) {\n  p.home = null\n  string city = «p.home.city»\n}",
            nullable("Address", "city"),
        ),
        (
            Function,
            "mut Profile? user = maybe\nif (user != null && user.home != null) {\n  user.home = who.home\n  string city = «user.home.city»\n}",
            nullable("Address", "city"),
        ),
        // The whole variable: all of its parts are open again.
        (
            Function,
            "mut Profile? user = maybe\nif (user != null) {\n  user = maybe\n  number age = «user.age»\n}",
            nullable("Profile", "age"),
        ),
        (
            Function,
            "mut Profile p = who\nif (p.home != null) {\n  p = who\n  string city = «p.home.city»\n}",
            nullable("Address", "city"),
        ),
        // A loop that assigns the tested part, below the line that reads it.
        (
            Function,
            "mut Profile p = who\nif (p.home != null) {\n  for (Todo todo of all) {\n    string city = «p.home.city»\n    p.home = null\n  }\n}",
            T016::NarrowingEndedByLoop { name: "p.home" }.into(),
        ),
    ]);
}

#[test]
fn a_target_steps_through_a_nullable_only_after_a_test() {
    use In::Function;
    let nullable = |inner, name| -> Says { T014::NullableTarget { inner, name }.into() };
    assert_errors(vec![
        (
            Function,
            "mut Profile? user = maybe\n«user.age» = 1",
            nullable("Profile", "age"),
        ),
        (
            Function,
            "mut Profile p = who\n«p.home.city» = \"Surat\"",
            nullable("Address", "city"),
        ),
    ]);
}
