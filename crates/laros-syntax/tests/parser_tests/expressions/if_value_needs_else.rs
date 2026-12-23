//! An `if` used as a value takes its `else` (`IfExpr = "if" "(" Expression ")" Branch "else"
//! Branch`, Language specification → Expressions → Grammar): one written without it is one
//! error, at the branch the `else` should follow, the last of an `else if` chain. Its fix is
//! the `else` the spec prints for an arm (Patterns → Arms, rule 3's error), and, for a lambda's
//! body, the statement `if` in braces besides. An `if` that is a `match` arm is the arm's
//! business, checked where the `match` is known to be a value, and an `if` statement needs no
//! `else`.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

const LIKE_AN_EMPTY_ELSE: &str = "Add the `else`, like: else \"\".";

fn needs_an_else(input: &str, branch: &str, nth: usize, fix: &str) -> Diag {
    diag(
        Code::S094,
        at(input, branch, nth),
        branch,
        "this `if` is a value, so it needs an `else`",
        fix,
    )
}

fn in_braces(written: &str) -> String {
    format!("Add the `else`, or put the `if` in braces: {written}.")
}

macro_rules! value_if_without_else {
    ($($name:ident: $entry:ident, $input:expr, at $branch:literal # $nth:literal, $fix:expr;)*) => {$(
        #[test]
        fn $name() {
            let input: &str = $input;
            let fix: &str = &$fix;
            let checked = assert_parse(
                stringify!($name),
                Entry::$entry,
                input,
                &[needs_an_else(input, $branch, $nth, fix)],
            );
            assert_eq!(checked.count(SyntaxKind::ERROR), 0);
        }
    )*};
}

value_if_without_else! {
    an_if_value_with_no_else: Body, "x = if (a) 1\ny = 2\n", at "1" # 0, LIKE_AN_EMPTY_ELSE;
    an_if_value_whose_branch_is_a_block: Body, "x = if (a) { 1 }\n", at "{ 1 }" # 0, LIKE_AN_EMPTY_ELSE;
    // The chain's last link is the one with no `else`, and the error is at its branch.
    an_else_if_chain_with_no_last_else: Body, "x = if (a) 1 else if (b) 2\n", at "2" # 0, LIKE_AN_EMPTY_ELSE;
    a_returned_if_with_no_else:
        File, "function number f(boolean a) {\n  return if (a) 1\n}\n", at "1" # 0,
        LIKE_AN_EMPTY_ELSE;
    an_insertions_if_with_no_else: Content, "<p>@{ if (a) \"x\" }</p>\n", at "\"x\"" # 0, LIKE_AN_EMPTY_ELSE;
    // The inner `if` in parentheses is a value too; the outer one has its `else`.
    an_if_in_parentheses_with_no_else:
        Body, "x = if (a) (if (b) 1) else 2\n", at "1" # 0, LIKE_AN_EMPTY_ELSE;
    // A lambda's body: the `if` written as a statement in braces needs no `else`.
    a_lambdas_if_with_a_block_and_no_else:
        Body, "f = () => if (a) { g() }\n", at "{ g() }" # 0, in_braces("() => { if (a) { g() } }");
    a_lambdas_if_with_a_value_and_no_else:
        Body, "f = () => if (a) g()\n", at "g()" # 0, in_braces("() => { if (a) { g() } }");
    a_lambdas_else_if_chain_of_blocks_with_no_last_else:
        Body, "f = () => if (a) { g() } else if (b) { h() }\n", at "{ h() }" # 0,
        in_braces("() => { if (a) { g() } else if (b) { h() } }");
    a_lambda_with_a_parameter_keeps_it_in_the_fix:
        Body, "f = (number n) => if (n > 0) { g(n) }\n", at "{ g(n) }" # 0,
        in_braces("(number n) => { if (n > 0) { g(n) } }");
    a_handlers_if_with_no_else:
        Content, "<button on:click=@{() => if (a) save()}>x</button>\n", at "save()" # 0,
        in_braces("() => { if (a) { save() } }");
    // A chain with a value branch is more than a line to rewrite as a statement: the `else` only.
    a_lambdas_else_if_chain_with_values_gets_the_else_only:
        Body, "f = () => if (a) 1 else if (b) 2\n", at "2" # 0, LIKE_AN_EMPTY_ELSE;
}

#[test]
fn an_if_value_with_its_else_and_an_if_statement_without_one_are_accepted() {
    let input = concat!(
        "x = if (a) 1 else if (b) 2 else 3\n",
        "f = () => if (a) { g() } else { h() }\n",
        "if (a) { g() }\n",
        "f = () => { if (a) { g() } }\n",
    );
    let checked = assert_parse(
        "if_values_with_else_and_if_statements",
        Entry::Body,
        input,
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::IF_EXPR), 3);
    assert_eq!(checked.count(SyntaxKind::IF_STMT), 2);
}

/// An `if` arm of a `match` is checked with the `match`, where it's known whether the `match`
/// is a value; the syntax gives it no error of its own when its branch has its braces.
#[test]
fn an_if_arm_with_no_else_is_no_syntax_error() {
    let input = "x = match (n) {\n  0 => if (a) { 1 }\n  _ => 2\n}\n";
    let checked = assert_parse("if_arm_without_else", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::IF_STMT), 1);
}

/// An `else` with no value after it is the missing value's one error, not a missing `else`.
#[test]
fn an_else_with_nothing_after_it_is_only_a_missing_value() {
    let input = "x = if (a) 1 else";
    assert_parse(
        "if_value_else_with_no_value",
        Entry::Body,
        input,
        &[diag(
            Code::S065,
            input.len()..input.len(),
            "",
            "a value is missing after `else`",
            "Write the value, or remove the `else`.",
        )],
    );
}
