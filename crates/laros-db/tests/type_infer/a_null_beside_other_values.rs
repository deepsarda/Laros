//! "A `null` among them makes it a `T?`: `[1, null]` is a `List<number?>` … The order never matters" (Language
//! specification → Types → The expected type, rule 3), where nothing else says the type. The values of a lambda are in
//! `what_a_lambda_gives`.

use laros_diagnostics::messages::T010;

use crate::programs::{Around, assert_rows, does_not_fit};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
union Plan = Free | Pro
function T same<T>(T value) {
  log.debug(\"Same\")
  return value
}
function void show(boolean a, number n, number? maybe, Plan plan) {
  ",
    after: "\n}\n",
};

#[test]
fn a_null_in_a_list_a_map_or_a_branch_makes_the_type_nullable() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "same([1, null])",
                &[
                    "1: number",
                    "null: number?",
                    "[1, null]: List<number?>",
                    "same([1, null]): List<number?>",
                ],
            ),
            (
                "same([null, plan, Free])",
                &[
                    "null: Plan?",
                    "plan: Plan",
                    "Free: Plan",
                    "[null, plan, Free]: List<Plan?>",
                    "same([null, plan, Free]): List<Plan?>",
                ],
            ),
            // In front of a `.` nothing expects a type.
            (
                "number count = [null, 1, null].length",
                &[
                    "null: number?",
                    "1: number",
                    "null: number?",
                    "[null, 1, null]: List<number?>",
                    "[null, 1, null].length: number",
                ],
            ),
            // What may be `null` already stays what it is.
            (
                "same([null, maybe, 1])",
                &[
                    "null: number?",
                    "maybe: number?",
                    "1: number",
                    "[null, maybe, 1]: List<number?>",
                    "same([null, maybe, 1]): List<number?>",
                ],
            ),
            (
                "same({ \"a\": 1, \"b\": null })",
                &[
                    "\"a\": string",
                    "1: number",
                    "\"b\": string",
                    "null: number?",
                    "{ \"a\": 1, \"b\": null }: Map<string, number?>",
                    "same({ \"a\": 1, \"b\": null }): Map<string, number?>",
                ],
            ),
            (
                "same(if (a) null else n)",
                &[
                    "a: boolean",
                    "null: number?",
                    "n: number",
                    "if (a) null else n: number?",
                    "same(if (a) null else n): number?",
                ],
            ),
            (
                "same(match (n) {\n1 => \"one\"\n_ => null\n})",
                &[
                    "n: number",
                    "\"one\": string",
                    "null: string?",
                    "match (n) { 1 => \"one\" _ => null }: string?",
                    "same(match (n) { 1 => \"one\" _ => null }): string?",
                ],
            ),
        ],
        vec![
            (
                "List<number> all = [n, «null»]",
                vec![does_not_fit("null", "number").into()],
            ),
            // Nothing beside it says a type.
            (
                "log.info(\"a\", v: «null»)",
                vec![T010::UnreadableNull {}.into()],
            ),
            // It doesn't join two types that neither fits the other. The second branch is an `if` of its own.
            (
                "log.info(\"a\", v: «if (a) 1 else if (n > 1) null else \"x\"»)",
                vec![
                    T010::BranchJoinMismatch {
                        first: "number",
                        second: "string?",
                    }
                    .into(),
                ],
            ),
        ],
    );
}
