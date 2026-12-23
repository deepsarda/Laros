//! An `if` directly after an arm's `=>`: "An `IfStmt`, the arm's `ArmStatement`, when every branch
//! is a block, an empty `{}` included; an `IfExpr` when any branch is a value, a map's entries in
//! braces included, so `if (b) { "x" } else ""` is one. With no `else`, it's an `IfStmt`, so its
//! branch needs its braces. The choice never depends on how long the condition is" (Compiler →
//! The front end → The parser → Where the grammar alone can't choose).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Checked, Entry, assert_parse, at, check, diag};

/// How many `if` statements, `if` values and blocks `checked` holds.
fn statements_values_blocks(checked: &Checked) -> (usize, usize, usize) {
    (
        checked.count(SyntaxKind::IF_STMT),
        checked.count(SyntaxKind::IF_EXPR),
        checked.count(SyntaxKind::BLOCK),
    )
}

/// The spec's own two arms.
#[test]
fn an_if_with_blocks_is_a_statement_and_one_with_values_a_value() {
    let checked = assert_parse(
        "if_of_blocks_and_if_of_values_after_an_arms_arrow",
        Entry::MatchArms,
        concat!(
            "Done(p) => if (p.ok) { \"yes\" } else { \"no\" }\n",
            "Done(p) => if (p.ok) \"yes\" else \"no\"\n",
        ),
        &[],
    );
    assert_eq!(statements_values_blocks(&checked), (1, 1, 2));
}

/// Braces that hold a map's entries are no block, after an `if`'s condition and after `else`
/// alike (Language specification → Expressions → Literals), so this `if` is a value.
#[test]
fn an_if_whose_branches_are_maps_is_a_value() {
    let checked = assert_parse(
        "maps_of_an_if_after_an_arms_arrow",
        Entry::Body,
        "x = match (k) { _ => if (j) { \"a\": 1 } else { \"b\": 2 } }\n",
        &[],
    );
    assert_eq!(statements_values_blocks(&checked), (0, 1, 0));
}

/// The empty braces are a value's too then, and which it is waits for the types.
#[test]
fn an_if_with_empty_braces_and_a_map_is_a_value_whichever_comes_first() {
    let checked = assert_parse(
        "empty_braces_and_a_map_of_an_if_after_an_arms_arrow",
        Entry::Body,
        concat!(
            "x = match (k) { _ => if (j) {} else { \"a\": 1 } }\n",
            "x = match (k) { _ => if (j) { \"a\": 1 } else {} }\n",
            "x = match (k) { _ => if (j) {} else if (h) {} else { \"a\": 1 } }\n",
        ),
        &[],
    );
    assert_eq!(statements_values_blocks(&checked), (0, 4, 0));
    assert_eq!(checked.count(SyntaxKind::EMPTY_BRACES_EXPR), 4);
}

/// One branch that is a value makes the whole `if` one, a block before or after it included.
#[test]
fn an_if_with_a_block_and_a_value_is_a_value_whichever_comes_first() {
    let checked = assert_parse(
        "a_block_and_a_value_of_an_if_after_an_arms_arrow",
        Entry::Body,
        concat!(
            "x = match (k) { _ => if (b) { \"x\" } else \"\" }\n",
            "x = match (k) { _ => if (b) \"x\" else { \"y\" } }\n",
            "x = match (k) { _ => if (b) {} else \"y\" }\n",
        ),
        &[],
    );
    assert_eq!(statements_values_blocks(&checked), (0, 3, 2));
    assert_eq!(checked.count(SyntaxKind::EMPTY_BRACES_EXPR), 1);
}

/// It's a statement, so its value lacks the block's braces: one error at the value, which stays
/// where it stands, and the next arm is intact.
#[test]
fn an_if_with_no_else_whose_branch_has_no_braces_is_one_error() {
    let input = "x = match (k) {\n  0 => if (a) 1\n  _ => 2\n}\n";
    let checked = assert_parse(
        "if_of_a_value_with_no_else_after_an_arms_arrow",
        Entry::Body,
        input,
        &[diag(
            Code::S020,
            at(input, "1", 0),
            "1",
            "expected `{`, found `1`",
            "Add `{` here.",
        )],
    );
    assert_eq!(statements_values_blocks(&checked), (1, 0, 0));
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2);
}

/// The same for a call, a tag and the last branch of an `else if`: each is the `{` its branch
/// lacks. A map is a value with braces of its own, so what that `if` lacks is its `else`.
#[test]
fn an_if_with_a_branch_that_is_no_block_and_no_else_is_one_error_at_the_branch() {
    let arms = |arm: &str| format!("x = match (k) {{\n  1 => {arm}\n  _ => 1\n}}\n");
    for (name, arm, branch, found) in [
        (
            "if_arm_of_a_call_with_no_else",
            "if (b) log.info(\"y\")",
            "log.info",
            "log",
        ),
        (
            "if_arm_of_a_tag_with_no_else",
            "if (b) <p>a</p>",
            "<p>",
            "<",
        ),
        (
            "else_if_arm_of_a_call_with_no_else",
            "if (b) { g() } else if (c) h()",
            "h()",
            "h",
        ),
    ] {
        let input = arms(arm);
        let start = at(&input, branch, 0).start;
        let checked = assert_parse(
            name,
            Entry::Body,
            &input,
            &[diag(
                Code::S020,
                start..start + found.len(),
                found,
                &format!("expected `{{`, found `{found}`"),
                "Add `{` here.",
            )],
        );
        assert_eq!(checked.count(SyntaxKind::IF_EXPR), 0, "{arm}");
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2, "{arm}");
    }
    let input = arms("if (b) { \"a\": 1 }");
    let map = "{ \"a\": 1 }";
    let checked = assert_parse(
        "if_arm_of_a_map_with_no_else",
        Entry::Body,
        &input,
        &[diag(
            Code::S094,
            at(&input, map, 0),
            map,
            "this `if` is a value, so it needs an `else`",
            "Add the `else`, like: else \"\".",
        )],
    );
    assert_eq!(statements_values_blocks(&checked), (1, 0, 0));
}

/// The arm's other statement, a `for`, which has no value to take it for.
#[test]
fn a_for_after_an_arms_arrow_is_a_statement() {
    let checked = assert_parse(
        "for_after_an_arms_arrow",
        Entry::MatchArms,
        concat!(
            "1 => for (number x of xs) { log.info(x) }\n",
            "2 => for (number x of xs; key x) { <p>@{x}</p> }\n",
            "_ => 1\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::FOR_STMT), 2);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 3);
}

#[test]
fn an_if_with_every_branch_empty_or_a_block_is_a_statement() {
    let checked = assert_parse(
        "empty_braces_and_a_block_of_an_if_after_an_arms_arrow",
        Entry::Body,
        concat!(
            "x = match (k) { _ => if (j) {} else {} }\n",
            "x = match (k) { _ => if (j) {} else if (h) {} else {} }\n",
            "match (k) { _ => if (j) {} else { g() } }\n",
            "match (k) { _ => if (j) {} }\n",
        ),
        &[],
    );
    assert_eq!(statements_values_blocks(&checked), (5, 0, 8));
    assert_eq!(checked.count(SyntaxKind::EMPTY_BRACES_EXPR), 0);
}

/// Which of the two it is never depends on how long the condition is.
#[test]
fn an_if_with_a_block_is_a_statement_however_long_its_condition_is() {
    for operands in [1, 10, 100, 1_000] {
        let condition = vec!["a"; operands].join(" || ");
        let input = format!("match (k) {{ _ => if ({condition}) {{ g() }} }}\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [], "{operands} operands");
        assert_eq!(
            statements_values_blocks(&checked),
            (1, 0, 1),
            "{operands} operands"
        );
    }
}
