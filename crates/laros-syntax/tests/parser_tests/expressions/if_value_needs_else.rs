//! An `if` used as a value takes its `else` (`IfExpr = "if" "(" Expression ")" Branch "else"
//! Branch`, Language specification → Expressions → Grammar): one written without it is one
//! error, at its `if`, the last one of an `else if` chain. In a lambda's body most people want a
//! statement, so there the message starts with the braces, which the quick fix writes where the branches
//! have theirs. In page text it starts with `@if`. An `if` that is a `match` arm is the arm's business, checked where the `match` is
//! known to be a value, and an `if` statement needs no `else`.

use laros_diagnostics::{
    Message, NoteId,
    messages::{S065, S094},
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, diag};

/// The error of the `nth` `if` of `input`. Its quick fix, if it has one, writes the second of `braces`
/// over the first.
fn needs_an_else(
    input: &str,
    nth: usize,
    says: impl Into<Message>,
    braces: Option<(&str, &str)>,
) -> Diag {
    let error = diag(says, at(input, "if", nth), "if");
    match braces {
        Some((whole, in_braces)) => error.not_safe_over(at(input, whole, 0), in_braces),
        None => error,
    }
}

macro_rules! value_if_without_else {
    ($($name:ident: $entry:ident, $input:expr, if # $nth:literal, $says:expr, $braces:expr;)*) => {$(
        #[test]
        fn $name() {
            let input: &str = $input;
            let checked = assert_errors(
                Entry::$entry,
                input,
                &[needs_an_else(input, $nth, $says, $braces)],
            );
            assert_eq!(checked.count(SyntaxKind::ERROR), 0);
        }
    )*};
}

value_if_without_else! {
    an_if_value_with_no_else: Body, "x = if (a) 1\ny = 2\n", if # 0, S094::If {}, None;
    an_if_value_whose_branch_is_a_block: Body, "x = if (a) { 1 }\n", if # 0, S094::If {}, None;
    // The chain's last link is the one with no `else`, and the error is at its `if`.
    an_else_if_chain_with_no_last_else: Body, "x = if (a) 1 else if (b) 2\n", if # 1, S094::If {}, None;
    a_returned_if_with_no_else:
        File, "function number f(boolean a) {\n  return if (a) 1\n}\n", if # 0, S094::If {}, None;
    an_insertions_if_with_no_else:
        Content, "<p>@{ if (a) \"x\" }</p>\n", if # 0, S094::IfInPageText {}, None;
    // The inner `if` in parentheses is a value too; the outer one has its `else`.
    an_if_in_parentheses_with_no_else:
        Body, "x = if (a) (if (b) 1) else 2\n", if # 1, S094::If {}, None;
    // A lambda's body: the `if` written as a statement in braces needs no `else`.
    a_lambdas_if_with_a_block_and_no_else:
        Body, "f = () => if (a) { g() }\n", if # 0, S094::IfInALambda {},
        Some(("if (a) { g() }", "{ if (a) { g() } }"));
    a_lambdas_if_with_a_value_and_no_else:
        Body, "f = () => if (a) g()\n", if # 0, S094::IfInALambda {}, None;
    a_lambdas_else_if_chain_of_blocks_with_no_last_else:
        Body, "f = () => if (a) { g() } else if (b) { h() }\n", if # 1, S094::IfInALambda {},
        Some(("if (a) { g() } else if (b) { h() }", "{ if (a) { g() } else if (b) { h() } }"));
    a_lambda_with_a_parameter_keeps_it_in_the_fix:
        Body, "f = (number n) => if (n > 0) { g(n) }\n", if # 0, S094::IfInALambda {},
        Some(("if (n > 0) { g(n) }", "{ if (n > 0) { g(n) } }"));
    a_handlers_if_with_no_else:
        Content, "<button on:click=@{() => if (a) save()}>x</button>\n", if # 0, S094::IfInALambda {}, None;
    a_lambdas_else_if_chain_with_values_and_no_last_else:
        Body, "f = () => if (a) 1 else if (b) 2\n", if # 1, S094::IfInALambda {}, None;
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
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S065::Value {
                sign: "else",
                what: NoteId::MissingValue,
            },
            input.len()..input.len(),
            "",
        )],
    );
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_if_value_needs_else() {
    for (name, entry, input) in [
        (
            "an_if_value_whose_branch_is_a_block",
            Entry::Body,
            "x = if (a) { 1 }\n",
        ),
        (
            "a_lambdas_else_if_chain_with_values_and_no_last_else",
            Entry::Body,
            "f = () => if (a) 1 else if (b) 2\n",
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
