//! What can't be read by itself, like a bare case, also can't inside an `if`, a `match`, a `??`, a list or a block:
//! the place where that stands says the type (Language specification → Types → The expected type, rules 1 to 4).

use laros_diagnostics::messages::{T010, T013};

use super::mismatch;
use crate::programs::{Around, assert_rows};

const IN_SHOW: Around = Around {
    path: "lib/a.lr",
    item: "show",
    before: "\
union Plan = Free | Pro
union Speed = Slow | Fast
function T same<T>(T one) { return one }
function T pair<T>(T a, T b) { return a }
function void show(boolean a, number n, Plan plan, Plan? maybe, List<Plan> plans) {
  ",
    after: "\n}\n",
};

#[test]
fn an_argument_of_bare_cases_takes_the_type_that_the_call_is_expected_to_have() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Plan found = same(if (a) Free else Pro)",
                &[
                    "a: boolean",
                    "Free: Plan",
                    "Pro: Plan",
                    "if (a) Free else Pro: Plan",
                    "same(if (a) Free else Pro): Plan",
                ],
            ),
            (
                "Plan found = same(if (a) { log.info(\"a\")\nFree } else { Pro })",
                &[
                    "a: boolean",
                    "log: no type",
                    "\"a\": string",
                    "log.info(\"a\"): void",
                    "Free: Plan",
                    "{ log.info(\"a\") Free }: Plan",
                    "Pro: Plan",
                    "{ Pro }: Plan",
                    "if (a) { log.info(\"a\") Free } else { Pro }: Plan",
                    "same(if (a) { log.info(\"a\") Free } else { Pro }): Plan",
                ],
            ),
            (
                "Plan found = same(match (n) {\n1 => Free\n_ => { Pro }\n})",
                &[
                    "n: number",
                    "Free: Plan",
                    "Pro: Plan",
                    "match (n) { 1 => Free _ => { Pro } }: Plan",
                    "same(match (n) { 1 => Free _ => { Pro } }): Plan",
                ],
            ),
            (
                "Plan found = same(maybe ?? Free)",
                &[
                    "maybe: Plan?",
                    "Free: Plan",
                    "maybe ?? Free: Plan",
                    "same(maybe ?? Free): Plan",
                ],
            ),
            (
                "Plan? found = same(if (a) null else Free)",
                &[
                    "a: boolean",
                    "null: Plan?",
                    "Free: Plan",
                    "if (a) null else Free: Plan?",
                    "same(if (a) null else Free): Plan?",
                ],
            ),
            (
                "List<Plan> found = same([Free, Pro])",
                &[
                    "Free: Plan",
                    "Pro: Plan",
                    "[Free, Pro]: List<Plan>",
                    "same([Free, Pro]): List<Plan>",
                ],
            ),
            (
                "List<Plan> found = same([if (a) Free else Pro])",
                &[
                    "a: boolean",
                    "Free: Plan",
                    "Pro: Plan",
                    "if (a) Free else Pro: Plan",
                    "[if (a) Free else Pro]: List<Plan>",
                    "same([if (a) Free else Pro]): List<Plan>",
                ],
            ),
            (
                "List<Plan> found = same(if (a) [Free] else [])",
                &[
                    "a: boolean",
                    "Free: Plan",
                    "[Free]: List<Plan>",
                    "[]: List<Plan>",
                    "if (a) [Free] else []: List<Plan>",
                    "same(if (a) [Free] else []): List<Plan>",
                ],
            ),
            (
                "Set<Plan> found = Set(Free)",
                &["Free: Plan", "Set(Free): Set<Plan>"],
            ),
        ],
        vec![
            // Nothing says what's in the set, whether the set fits there or not.
            (
                "string found = Set(«Free»)",
                vec![T010::UnreadableBareCase { case: "Free" }.into()],
            ),
            (
                "Speed found = same(if (a) «Free» else Fast)",
                vec![mismatch("Free", "Speed")],
            ),
            (
                "log.info(\"a\", v: if (a) «Free» else «Pro»)",
                vec![
                    T010::UnreadableBareCase { case: "Free" }.into(),
                    T010::UnreadableBareCase { case: "Pro" }.into(),
                ],
            ),
        ],
    );
}

#[test]
fn bare_cases_beside_a_value_take_its_type() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "Plan found = pair(plan, if (a) Free else Pro)",
                &[
                    "plan: Plan",
                    "a: boolean",
                    "Free: Plan",
                    "Pro: Plan",
                    "if (a) Free else Pro: Plan",
                    "pair(plan, if (a) Free else Pro): Plan",
                ],
            ),
            (
                "Plan found = pair(if (a) Free else Pro, plan)",
                &[
                    "a: boolean",
                    "Free: Plan",
                    "Pro: Plan",
                    "if (a) Free else Pro: Plan",
                    "plan: Plan",
                    "pair(if (a) Free else Pro, plan): Plan",
                ],
            ),
            (
                "List<Plan> found = pair([Free], plans)",
                &[
                    "Free: Plan",
                    "[Free]: List<Plan>",
                    "plans: List<Plan>",
                    "pair([Free], plans): List<Plan>",
                ],
            ),
            (
                "match (if (a) plan else { Free }) {\nFree => {}\nPro => {}\n}",
                &[
                    "a: boolean",
                    "plan: Plan",
                    "Free: Plan",
                    "{ Free }: Plan",
                    "if (a) plan else { Free }: Plan",
                    "{}: void",
                    "{}: void",
                    "match (if (a) plan else { Free }) { Free => {} Pro => {} }: void",
                ],
            ),
            (
                "match (if (a) { Free } else plan) {\nFree => {}\nPro => {}\n}",
                &[
                    "a: boolean",
                    "Free: Plan",
                    "{ Free }: Plan",
                    "plan: Plan",
                    "if (a) { Free } else plan: Plan",
                    "{}: void",
                    "{}: void",
                    "match (if (a) { Free } else plan) { Free => {} Pro => {} }: void",
                ],
            ),
            (
                "match (match (n) {\n1 => { Free }\n2 => if (a) Pro else Free\n_ => plan\n}) {\nFree => {}\nPro => {}\n}",
                &[
                    "n: number",
                    "Free: Plan",
                    "a: boolean",
                    "Pro: Plan",
                    "Free: Plan",
                    "if (a) Pro else Free: Plan",
                    "plan: Plan",
                    "match (n) { 1 => { Free } 2 => if (a) Pro else Free _ => plan }: Plan",
                    "{}: void",
                    "{}: void",
                    "match (match (n) { 1 => { Free } 2 => if (a) Pro else Free _ => plan }) { Free => {} Pro => {} }: void",
                ],
            ),
            (
                "number count = [plan, if (a) Free else Pro].length",
                &[
                    "plan: Plan",
                    "a: boolean",
                    "Free: Plan",
                    "Pro: Plan",
                    "if (a) Free else Pro: Plan",
                    "[plan, if (a) Free else Pro]: List<Plan>",
                    "[plan, if (a) Free else Pro].length: number",
                ],
            ),
            (
                "number count = (if (a) [Free] else plans).length",
                &[
                    "a: boolean",
                    "Free: Plan",
                    "[Free]: List<Plan>",
                    "plans: List<Plan>",
                    "if (a) [Free] else plans: List<Plan>",
                    "(if (a) [Free] else plans).length: number",
                ],
            ),
            (
                "number count = [plans, [Free, Pro], []].length",
                &[
                    "plans: List<Plan>",
                    "Free: Plan",
                    "Pro: Plan",
                    "[Free, Pro]: List<Plan>",
                    "[]: List<Plan>",
                    "[plans, [Free, Pro], []]: List<List<Plan>>",
                    "[plans, [Free, Pro], []].length: number",
                ],
            ),
            // `Ok` and `Err` are `Result`'s, and each says one part of it.
            (
                "number count = [Ok(n), Err(Plan.Free)].length",
                &[
                    "n: number",
                    "Ok(n): Result<number, Plan>",
                    "Plan: no type",
                    "Plan.Free: Plan",
                    "Err(Plan.Free): Result<number, Plan>",
                    "[Ok(n), Err(Plan.Free)]: List<Result<number, Plan>>",
                    "[Ok(n), Err(Plan.Free)].length: number",
                ],
            ),
            (
                "match (maybe ?? if (a) Free else Pro) {\nFree => {}\nPro => {}\n}",
                &[
                    "maybe: Plan?",
                    "a: boolean",
                    "Free: Plan",
                    "Pro: Plan",
                    "if (a) Free else Pro: Plan",
                    "maybe ?? if (a) Free else Pro: Plan",
                    "{}: void",
                    "{}: void",
                    "match (maybe ?? if (a) Free else Pro) { Free => {} Pro => {} }: void",
                ],
            ),
        ],
        vec![
            (
                "Plan found = pair(plan, if (a) Free else «Slow»)",
                vec![mismatch("Slow", "Plan")],
            ),
            (
                "match (if (a) plan else { «Slow» }) {\nFree => {}\nPro => {}\n}",
                vec![mismatch("Slow", "Plan")],
            ),
            (
                "match (if (a) «Free» else «Pro») {\nFree => {}\nPro => {}\n}",
                vec![
                    T010::UnreadableBareCase { case: "Free" }.into(),
                    T010::UnreadableBareCase { case: "Pro" }.into(),
                ],
            ),
            (
                "number count = [Ok(n), Err(«Free»), Ok(n)].length",
                vec![T010::UnreadableBareCase { case: "Free" }.into()],
            ),
            (
                "number count = [«Free», if (a) «Pro» else { «Free» }].length",
                vec![
                    T010::UnreadableBareCase { case: "Free" }.into(),
                    T010::UnreadableBareCase { case: "Pro" }.into(),
                    T010::UnreadableBareCase { case: "Free" }.into(),
                ],
            ),
        ],
    );
}

#[test]
fn bare_cases_on_either_side_of_an_equals_sign_take_the_type_of_the_other() {
    assert_rows(
        IN_SHOW,
        &[
            (
                "boolean equal = plan == (if (a) Free else Pro)",
                &[
                    "plan: Plan",
                    "a: boolean",
                    "Free: Plan",
                    "Pro: Plan",
                    "if (a) Free else Pro: Plan",
                    "plan == (if (a) Free else Pro): boolean",
                ],
            ),
            (
                "boolean equal = (if (a) Free else Pro) == plan",
                &[
                    "a: boolean",
                    "Free: Plan",
                    "Pro: Plan",
                    "if (a) Free else Pro: Plan",
                    "plan: Plan",
                    "(if (a) Free else Pro) == plan: boolean",
                ],
            ),
            (
                "boolean equal = maybe != (if (a) null else { Pro })",
                &[
                    "maybe: Plan?",
                    "a: boolean",
                    "null: Plan?",
                    "Pro: Plan",
                    "{ Pro }: Plan",
                    "if (a) null else { Pro }: Plan?",
                    "maybe != (if (a) null else { Pro }): boolean",
                ],
            ),
            (
                "boolean equal = plan == (match (n) {\n1 => Free\n_ => Pro\n})",
                &[
                    "plan: Plan",
                    "n: number",
                    "Free: Plan",
                    "Pro: Plan",
                    "match (n) { 1 => Free _ => Pro }: Plan",
                    "plan == (match (n) { 1 => Free _ => Pro }): boolean",
                ],
            ),
            (
                "boolean equal = plans == [Free, Pro]",
                &[
                    "plans: List<Plan>",
                    "Free: Plan",
                    "Pro: Plan",
                    "[Free, Pro]: List<Plan>",
                    "plans == [Free, Pro]: boolean",
                ],
            ),
            (
                "boolean equal = [Free, Pro] != plans",
                &[
                    "Free: Plan",
                    "Pro: Plan",
                    "[Free, Pro]: List<Plan>",
                    "plans: List<Plan>",
                    "[Free, Pro] != plans: boolean",
                ],
            ),
            (
                "boolean equal = plan == (maybe ?? Free)",
                &[
                    "plan: Plan",
                    "maybe: Plan?",
                    "Free: Plan",
                    "maybe ?? Free: Plan",
                    "plan == (maybe ?? Free): boolean",
                ],
            ),
        ],
        vec![
            (
                "boolean equal = plan == (if (a) Free else «Slow»)",
                vec![mismatch("Slow", "Plan")],
            ),
            (
                "boolean equal = [Free, «Slow»] == plans",
                vec![mismatch("Slow", "Plan")],
            ),
        ],
    );
}

/// An empty list can't name its type, so the error is at the call, where the type can be written. A bare case can:
/// "where nothing names a union, the case must be qualified" (The expected type, rule 4), and one of two names it for
/// both.
#[test]
fn a_call_with_only_a_bare_case_or_an_empty_list_has_an_error_where_nothing_expects_a_type() {
    let left_open = || {
        vec![
            T013::UninferredTypeParam {
                callee: "same",
                param: "T",
            }
            .into(),
        ]
    };
    let whose_free = || vec![T010::UnreadableBareCase { case: "Free" }.into()];
    assert_rows(
        IN_SHOW,
        &[
            (
                "log.info(\"a\", v: same<Plan>(Free))",
                &[
                    "log: no type",
                    "\"a\": string",
                    "Free: Plan",
                    "same<Plan>(Free): Plan",
                    "log.info(\"a\", v: same<Plan>(Free)): void",
                ],
            ),
            (
                "log.info(\"a\", v: same(if (a) Plan.Free else Pro))",
                &[
                    "log: no type",
                    "\"a\": string",
                    "a: boolean",
                    "Plan: no type",
                    "Plan.Free: Plan",
                    "Pro: Plan",
                    "if (a) Plan.Free else Pro: Plan",
                    "same(if (a) Plan.Free else Pro): Plan",
                    "log.info(\"a\", v: same(if (a) Plan.Free else Pro)): void",
                ],
            ),
        ],
        vec![
            ("log.info(\"a\", v: same(«Free»))", whose_free()),
            ("log.info(\"a\", v: «same([])»)", left_open()),
            (
                "log.info(\"a\", v: same(if (a) «Free» else Pro))",
                whose_free(),
            ),
        ],
    );
}
