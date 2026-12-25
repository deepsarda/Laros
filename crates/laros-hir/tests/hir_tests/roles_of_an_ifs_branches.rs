//! A branch of an `if … else` gives the `if`'s own value, so its block has the role of the place
//! the `if` stands in (Compiler → 10. The front end → Bodies, "A block's role, by where it sits"):
//! `Lambda` for "a lambda's body, a block or an expression's place", `Markup` for "a branch, arm
//! or `for` body inside" a block that produces markup, `Value` where something uses it, and
//! `Unused` where nothing does. Only a `Value` asks each arm of a `match` in it for a value.

use laros_hir::BlockRole;

use crate::body_block_roles::{in_code, in_component};
use crate::body_value_match::{lowered, needs_else, no_value};
use BlockRole::{Lambda, Markup, Unused, Value};

/// An `if … else` with `MATCH` in one of its branches, and how many blocks it has beside those of
/// the `match`.
const IFS: [(&str, usize); 6] = [
    ("if (ok) { MATCH } else { \"x\" }", 2),
    ("if (ok) { \"x\" } else { MATCH }", 2),
    ("if (ok) { MATCH } else if (ok) { \"y\" } else { \"x\" }", 3),
    ("if (ok) { \"x\" } else if (ok) { MATCH } else { \"y\" }", 3),
    ("if (ok) MATCH else \"x\"", 0),
    ("if (ok) \"x\" else MATCH", 0),
];

/// The blocks an arm holds that is an `if … else` with `count` blocks. "When every branch is a
/// block", the `if` is the arm's one statement, in a block of its own; "when any branch is a value"
/// it's an expression (Compiler → 10. The front end → The parser → Where the grammar alone can't
/// choose, the row "`if` after an arm's `=>`").
fn of_an_arm(count: usize) -> usize {
    if count == 0 { 0 } else { count + 1 }
}

/// `count` blocks of the role `role`, then the blocks `around` them.
fn blocks(role: BlockRole, count: usize, around: &[BlockRole]) -> Vec<BlockRole> {
    [vec![role; count], around.to_vec()].concat()
}

/// "Its value is used only when the lambda's type returns one, and only type checking knows that
/// type", so there's no error here for any of them.
#[test]
fn the_branches_of_an_if_that_is_a_lambdas_whole_body_are_the_lambdas() {
    for (the_if, count) in IFS {
        for (lambda, count) in [
            (format!("() => {the_if}"), count),
            (format!("() => ({the_if})"), count),
            (format!("() => {{ ({the_if}) }}"), count),
            (
                format!("() => match (n) {{\n    _ => {the_if}\n  }}"),
                of_an_arm(count),
            ),
        ] {
            let others = blocks(Lambda, count, &[Lambda]);
            in_code(&format!("g({lambda})"), Lambda, &others);
            in_component(&format!("<p on:click=@{{{lambda}}}></p>"), Lambda, &others);
            in_component(&format!("<p>@{{xs.map({lambda})}}</p>"), Lambda, &others);
        }
        // One in a branch of another. In parentheses it's a value and no statement, whose
        // branches would need their braces.
        in_code(
            &format!("g(() => if (ok) {{ ({the_if}) }} else {{ \"z\" }})"),
            Lambda,
            &blocks(Lambda, count + 2, &[Lambda]),
        );
    }
}

/// The same `if` where a lambda's code, or any other, uses its value.
#[test]
fn the_branches_of_an_if_whose_value_is_used_are_values() {
    for (the_if, count) in IFS {
        for (stmt, count) in [
            (format!("string s = {the_if}"), count),
            (
                format!("string s = match (n) {{\n    _ => {the_if}\n  }}"),
                of_an_arm(count),
            ),
            (format!("return {the_if}"), count),
            (format!("g({the_if})"), count),
        ] {
            in_code(&stmt, Value, &vec![Value; count]);
        }
        for lambda in [
            format!("() => {{ return {the_if} }}"),
            format!("() => {{\n    string s = {the_if}\n    s\n  }}"),
            format!("() => h({the_if})"),
            format!("() => s = {the_if}"),
        ] {
            in_code(
                &format!("g({lambda})"),
                Value,
                &blocks(Value, count, &[Lambda]),
            );
        }
        in_component(&format!("<p>@{{{the_if}}}</p>"), Value, &vec![Value; count]);
        in_component(
            &format!("<p title=@{{{the_if}}}></p>"),
            Value,
            &vec![Value; count],
        );
    }
    // What an `if` tests is a value, wherever the `if` stands.
    in_code(
        "g(() => if (MATCH) { \"x\" } else { \"y\" })",
        Value,
        &[Lambda, Lambda, Lambda],
    );
}

#[test]
fn the_branches_of_an_if_that_is_an_arm_showing_markup_show_markup() {
    for (the_if, count) in IFS {
        let shown = vec![Markup; of_an_arm(count)];
        in_component(
            &format!("match (n) {{\n    _ => {the_if}\n  }}"),
            Markup,
            &shown,
        );
        in_component(
            &format!("<p>@match (n) {{\n    _ => {the_if}\n  }}</p>"),
            Markup,
            &shown,
        );
        in_component(
            &format!(
                "<p>@for (string x of xs; key x) {{ match (n) {{\n    _ => {the_if}\n  }} }}</p>"
            ),
            Markup,
            &blocks(Markup, 1, &shown),
        );
    }
}

/// A `match` that is a statement of a function's code.
#[test]
fn the_branches_of_an_if_that_is_an_arm_nothing_uses_are_unused() {
    for (the_if, count) in IFS {
        in_code(
            &format!("match (n) {{\n    _ => {the_if}\n  }}"),
            Unused,
            &vec![Unused; of_an_arm(count)],
        );
    }
}

/// "A `for` can't be one", which is an error where the `match` is a value and nowhere else.
#[test]
fn a_for_arm_in_a_branch_of_a_lambdas_if_is_left_to_type_checking() {
    let src = |stmt: &str| {
        let stmt = stmt.replace(
            "THE_IF",
            concat!(
                "if (ok) {\n",
                "    match (n) {\n",
                "      1 => for (string x of xs) { log.info(x) }\n",
                "      2 => if (ok) { \"two\" }\n",
                "      _ => \"z\"\n",
                "    }\n",
                "  } else { \"y\" }",
            ),
        );
        format!("function void f(number n, boolean ok, List<string> xs) {{\n  {stmt}\n}}\n")
    };
    let roles = |stmt: &str| {
        let (body, errors) = lowered("lib/a.lr", &src(stmt));
        let roles = body.blocks.iter().map(|(_, block)| block.role);
        (roles.collect::<Vec<_>>(), errors)
    };
    // The `for`'s body and the arm that is that one statement, the `if`'s branch and its arm, the
    // two branches, the lambda's body and the function's.
    assert_eq!(
        roles("g(() => THE_IF)"),
        (
            vec![
                Unused, Lambda, Unused, Lambda, Lambda, Lambda, Lambda, Unused
            ],
            vec![]
        )
    );
    let errors = vec![
        no_value("1 => «for» (string x of xs) { log.info(x) }"),
        needs_else("2 => «if» (ok) { \"two\" }"),
    ];
    assert_eq!(
        roles("string s = THE_IF"),
        (
            vec![Unused, Value, Unused, Value, Value, Value, Unused],
            errors.clone()
        )
    );
    assert_eq!(
        roles("g(() => { return THE_IF })"),
        (
            vec![Unused, Value, Unused, Value, Value, Value, Lambda, Unused],
            errors
        )
    );
}
