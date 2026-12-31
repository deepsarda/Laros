//! "The value of a block is its last statement, when that statement is an expression, or an `if` with an `else`"
//! (Language specification → Statements → Blocks and their values, rule 2). So such an `if` is what a function, a
//! lambda, an arm or a branch gives, as a `match` is.

use laros_diagnostics::messages::T017;

use crate::programs::{Around, Says, assert_rows, does_not_fit};

/// Each row is a whole function `f`.
const FILE: Around = Around {
    path: "ui/a.component.lr",
    item: "f",
    before: "\
union Plan = Free | Pro
record Guest { string name }
record Admin { string name; number level }
union Account = type Guest | type Admin
",
    after: "",
};

/// Where nothing says the type, the branches have "the one type among their own types that every one fits", and "another
/// one that can't be read by itself, like a bare case or `[]`, is read against that type" (Types → The expected type,
/// rule 3). Here only `plan` says it.
#[test]
fn an_if_inside_a_branch_is_read_by_the_type_of_the_other_branch() {
    assert_rows(
        FILE,
        &[(
            "function number f(boolean open, boolean late, Plan plan) {\n  return [if (open) { if (late) { Free } else { Pro } } else { plan }].length\n}",
            &[
                "open: boolean",
                "late: boolean",
                "Free: Plan",
                "Pro: Plan",
                // A block gives what its last statement does.
                "{ if (late) { Free } else { Pro } }: Plan",
                "plan: Plan",
                "{ plan }: Plan",
                "if (open) { if (late) { Free } else { Pro } } else { plan }: Plan",
                "[if (open) { if (late) { Free } else { Pro } } else { plan }]: List<Plan>",
                "[if (open) { if (late) { Free } else { Pro } } else { plan }].length: number",
            ],
        )],
        vec![],
    );
}

#[test]
fn an_if_with_an_else_is_what_a_function_gives() {
    let rows: &[(&str, &[&str])] = &[
        (
            "function number f(boolean open) {\n  if (open) { 1 } else { 2 }\n}",
            &["open: boolean", "1: number", "2: number"],
        ),
        (
            "function number f(boolean open) {\n  if (open) { return 1 } else { 2 }\n}",
            &["open: boolean", "1: number", "2: number"],
        ),
        (
            "function string f(number count) {\n  if (count > 9) { \"many\" } else if (count > 1) { \"some\" } else { \"few\" }\n}",
            &[
                "count: number",
                "9: number",
                "count > 9: boolean",
                "\"many\": string",
                "count: number",
                "1: number",
                "count > 1: boolean",
                "\"some\": string",
                "\"few\": string",
            ],
        ),
        (
            "function Markup f(string name) {\n  if (name == \"\") { <p>Nobody</p> } else { <p>@{name}</p> }\n}",
            &[
                "name: string",
                "\"\": string",
                "name == \"\": boolean",
                "<p>Nobody</p>: Markup",
                "name: string",
                "<p>@{name}</p>: Markup",
            ],
        ),
        // Each branch has a member of what the function gives.
        (
            "function Account f(boolean open, Guest guest, Admin admin) {\n  if (open) { guest } else { admin }\n}",
            &["open: boolean", "guest: Guest", "admin: Admin"],
        ),
        // One branch alone doesn't say of what the list is, or what may be `null`.
        (
            "function List<string> f(boolean open, List<string> names) {\n  if (open) { [] } else { names }\n}",
            &["open: boolean", "[]: List<string>", "names: List<string>"],
        ),
        (
            "function string? f(boolean open, string name) {\n  if (open) { null } else { name }\n}",
            &["open: boolean", "null: string?", "name: string"],
        ),
    ];
    assert_rows(FILE, rows, vec![]);
}

#[test]
fn an_if_with_an_else_is_what_a_lambda_an_arm_and_a_branch_give() {
    let rows: &[(&str, &[&str])] = &[
        (
            "function List<number> f(List<number> all) {\n  all.map((number n) => { if (n > 1) { n } else { 0 } })\n}",
            &[
                "all: List<number>",
                "n: number",
                "1: number",
                "n > 1: boolean",
                "n: number",
                "0: number",
                "(number n) => { if (n > 1) { n } else { 0 } }: (number) => number",
                "all.map((number n) => { if (n > 1) { n } else { 0 } }): List<number>",
            ],
        ),
        (
            "function number f(boolean open, Plan plan) {\n  match (plan) {\n    Free => { if (open) { 1 } else { 2 } }\n    Pro => 3\n  }\n}",
            &[
                "plan: Plan",
                "open: boolean",
                "1: number",
                "2: number",
                "3: number",
                "match (plan) { Free => { if (open) { 1 } else { 2 } } Pro => 3 }: number",
            ],
        ),
        (
            "function number f(boolean open, boolean full) {\n  if (open) {\n    if (full) { 1 } else { 2 }\n  } else { 3 }\n}",
            &[
                "open: boolean",
                "full: boolean",
                "1: number",
                "2: number",
                "3: number",
            ],
        ),
        (
            "function number f(boolean open, Plan plan) {\n  if (open) {\n    match (plan) { Free => 1; Pro => 2 }\n  } else { 3 }\n}",
            &[
                "open: boolean",
                "plan: Plan",
                "1: number",
                "2: number",
                "match (plan) { Free => 1; Pro => 2 }: number",
                "3: number",
            ],
        ),
    ];
    assert_rows(FILE, rows, vec![]);
}

#[test]
fn a_branch_without_a_value_or_with_a_wrong_one_is_an_error() {
    let not_a_number = |found| -> Vec<Says> { vec![does_not_fit(found, "number").into()] };
    let gives_none = |expected| vec![T017::MissingReturn { expected }.into()];
    let wrong = vec![
        (
            "function number f(boolean open) {\n  if (open) { 1 } else { «\"two\"» }\n}",
            not_a_number("string"),
        ),
        (
            "function number f(boolean open) {\n  if (open) { return 1 } else { «log.info(\"two\")» }\n}",
            not_a_number("void"),
        ),
        // Without an `else`, or with a branch that ends in a line without a value.
        (
            "function number «f»(boolean open) {\n  if (open) { return 1 }\n}",
            gives_none("number"),
        ),
        (
            "function number «f»(boolean open) {\n  mut number n = 0\n  if (open) { return 1 } else { n = 2 }\n}",
            gives_none("number"),
        ),
        (
            "function List<number> f(List<number> all) {\n  return all.filter(«(number n) => { mut number m = n; m = 2 }»)\n}",
            gives_none("boolean"),
        ),
    ];
    assert_rows(FILE, &[], wrong);
}

/// Where nobody wants what a lambda gives, each branch is a line whose value nobody takes.
#[test]
fn a_lambda_that_gives_nothing_drops_no_result_in_a_branch() {
    let in_a_body = Around {
        path: "lib/a.lr",
        item: "f",
        before: "\
union Trouble = Broken
function Result<number, Trouble> check(number n) { return if (n > 9) Err(Broken) else Ok(n) }
function void save() {}
function number total() {
  log.debug(\"Asked\")
  return 1
}
function void run(void work()) { work() }
function void f(boolean open) {
  ",
        after: "\n}\n",
    };
    assert_rows(
        in_a_body,
        &[
            (
                "run(() => if (open) total() else save())",
                &[
                    "open: boolean",
                    "total(): number",
                    "save(): void",
                    "if (open) total() else save(): void",
                    "() => if (open) total() else save(): () => void",
                    "run(() => if (open) total() else save()): void",
                ],
            ),
            // One that gives a value fits, and the value is dropped.
            ("run(total)", &["total: () => number", "run(total): void"]),
        ],
        vec![
            (
                "run(() => { if (open) { «check(1)» } else { save() } })",
                vec![T017::DroppedWithoutCaller {}.into()],
            ),
            (
                "run(() => «open»)",
                vec![T017::UnusedValue { found: "boolean" }.into()],
            ),
        ],
    );
}
