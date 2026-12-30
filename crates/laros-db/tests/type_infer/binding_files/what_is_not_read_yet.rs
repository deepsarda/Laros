//! The forms of a type that Laros doesn't read yet. Such a type is unknown, so neither a value of it nor what follows from
//! one has an error, and what stands beside it has its types.

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

use super::LIB;

/// `later.ts` has a function for each form, and `all.ts` hands on whatever another file exports.
const LATER: InProject<'static> = InProject {
    before: "\
import { named, Named, pair, sizes, Box } from \"~/bindings/later.ts\"
import { named as handedOn } from \"~/bindings/all.ts\"
import * as all from \"~/bindings/all.ts\"
function number twice(number n) { return n * 2 }",
    beside: &[
        (
            "bindings/later.ts",
            "\
export type Named = { id: string } & { name: string };
export function named(id: string): Named { return { id, name: \"\" }; }
export function pair(): [string, number] { return [\"a\", 1]; }
export function sizes(): { [at: number]: number } { return {}; }
export class Box { size: number = 1; }
",
        ),
        ("bindings/all.ts", "export * from \"./later\";\n"),
    ],
    ..LIB
};

/// Each of them is held as any type, given on, and asked for any member.
#[test]
fn a_type_that_is_not_read_yet_has_no_error_and_nothing_that_follows_from_it_does() {
    LATER.assert_types(&[
        (
            "function Result<number, JsError> show() { return Ok(twice(pair()?[1])) }",
            &[
                "pair(): Unknown",
                "pair()?: Unknown",
                "1: number",
                "pair()?[1]: Unknown",
                "twice(pair()?[1]): number",
                "Ok(twice(pair()?[1])): Result<number, JsError>",
            ],
        ),
        (
            "function string show(Named it) { return it.name.toUpperCase() }",
            &[
                "it: Unknown",
                "it.name: Unknown",
                "it.name.toUpperCase(): Unknown",
            ],
        ),
    ]);
    LATER.assert_right(&[
        "function Result<string, JsError> show() { return Ok(named(\"a\")?.id) }",
        "function Result<number, JsError> show() { return Ok(sizes()?[0] ?? 0) }",
        "function Result<number, JsError> show() { return Ok(Box()?.size) }",
        "function Result<string, JsError> show() { return Ok(handedOn(\"a\")?.name) }",
        "function Result<string, JsError> show() { return Ok(all.named(\"a\")?.name) }",
    ]);
}

/// What `Maybe<number>` is depends on its `number`, which isn't read where another file has declared `Maybe`.
#[test]
fn an_alias_of_another_file_with_a_type_of_its_own_choice_has_no_error() {
    let people = InProject {
        before: "import { Person } from \"~/bindings/persons.ts\"",
        beside: &[
            (
                "bindings/persons.ts",
                "\
import type { Maybe } from \"./types\";
export interface Person { name: string; age: Maybe<number> }
",
            ),
            ("bindings/types.ts", "export type Maybe<T> = T | null;\n"),
        ],
        ..LIB
    };
    people.assert_types(&[(
        "function number show(Person person) { return (person.age ?? 0) + 1 }",
        &[
            "person: Person",
            "person.age: Unknown",
            "0: number",
            "person.age ?? 0: Unknown",
            "1: number",
            "(person.age ?? 0) + 1: Unknown",
        ],
    )]);
    people.assert_right(&[
        "function boolean show(Person person) { return person.age != null && person.age > 17 }",
    ]);
    people.assert_mistakes(vec![(
        "function number show(Person person) { return «person.name» }",
        does_not_fit("string", "number").into(),
        "function string show(Person person) { return person.name }",
    )]);
}

/// What's beside it is checked all the same.
#[test]
fn what_stands_beside_a_type_that_is_not_read_yet_keeps_its_errors() {
    LATER.assert_mistakes(vec![(
        "function Result<Named, JsError> show() { return named(«5») }",
        does_not_fit("number", "string").into(),
        "function Result<Named, JsError> show() { return named(\"5\") }",
    )]);
}
