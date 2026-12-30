//! The forms of a type that Laros doesn't read yet. Such a type is unknown, so neither a value of it nor what follows from
//! one has an error, and what stands beside it has its types.

use crate::programs::does_not_fit;
use crate::rows_in_a_project::InProject;

use super::LIB;

/// `later.ts` has a function for each form, and `all.ts` hands on whatever another file exports.
const LATER: InProject<'static> = InProject {
    before: "\
import { status, Status, each, pair, sizes, both, row, Box } from \"~/bindings/later.ts\"
import { status as handedOn } from \"~/bindings/all.ts\"
import * as all from \"~/bindings/all.ts\"
function number twice(number n) { return n * 2 }",
    beside: &[
        (
            "bindings/later.ts",
            "\
interface Base { id: string }
export type Status = \"open\" | \"done\";
export interface Row extends Base { name: string }
export function status(id: string): Status { return \"open\"; }
export function each(found: (name: string) => void): void {}
export function pair(): [string, number] { return [\"a\", 1]; }
export function sizes(): { [name: string]: number } { return {}; }
export function both(): Base & { name: string } { return { id: \"\", name: \"\" }; }
export function row(): Row { return { id: \"\", name: \"\" }; }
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
            "function Result<number, JsError> show() { return Ok(twice(status(\"a\")?)) }",
            &[
                "\"a\": string",
                "status(\"a\"): Unknown",
                "status(\"a\")?: Unknown",
                "twice(status(\"a\")?): number",
                "Ok(twice(status(\"a\")?)): Result<number, JsError>",
            ],
        ),
        (
            "function string show(Status now) { return now.anything.at.all }",
            &[
                "now: Unknown",
                "now.anything: Unknown",
                "now.anything.at: Unknown",
                "now.anything.at.all: Unknown",
            ],
        ),
    ]);
    LATER.assert_right(&[
        "function Result<void, JsError> show() { each((string name) => log.info(\"Found\"))?\n return Ok() }",
        "function Result<number, JsError> show() { return Ok(pair()?[1]) }",
        "function Result<number, JsError> show() { return Ok(sizes()?[\"tea\"] ?? 0) }",
        "function Result<string, JsError> show() { return Ok(both()?.name) }",
        "function Result<string, JsError> show() { return Ok(row()?.id) }",
        "function Result<number, JsError> show() { return Ok(Box()?.size) }",
        "function Result<number, JsError> show() { return Ok(handedOn(\"a\", 1)?.length) }",
        "function Result<number, JsError> show() { return Ok(all.anything(true)?.length) }",
    ]);
}

/// What's beside it is checked all the same.
#[test]
fn what_stands_beside_a_type_that_is_not_read_yet_keeps_its_errors() {
    LATER.assert_mistakes(vec![(
        "function Result<Status, JsError> show() { return status(«5») }",
        does_not_fit("number", "string").into(),
        "function Result<Status, JsError> show() { return status(\"5\") }",
    )]);
}
