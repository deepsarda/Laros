//! Long chains that nest no brackets parse with no error and no stack overflow (Compiler → 10.
//! The front end → The parser → Recovery, "That limit bounds nesting, not the tree's depth"):
//! the tree under each is as deep as the chain is long, one node per link, each holding the one
//! before, so each test walks the chain's spine from its outermost node and counts it. Which
//! child the spine runs through pins how the chain associates: a sum and a chain of calls and
//! members nest to the left, a run of prefix operators, a lambda's body and an `if`'s branch
//! inside their own node.

use laros_syntax::{SyntaxKind, SyntaxNode};

use super::on_small_stack;
use crate::{Checked, Entry, check};

/// The length of the chain that starts at the outermost node of `kind` (the first in preorder)
/// and goes on through `next` while it finds a node, walked with a loop.
fn spine(
    checked: &Checked,
    kind: SyntaxKind,
    next: impl Fn(&SyntaxNode) -> Option<SyntaxNode>,
) -> usize {
    let mut node = checked
        .root()
        .descendants()
        .find(|node| node.kind() == kind)
        .unwrap_or_else(|| panic!("no {kind:?}"));
    let mut length = 1;
    while let Some(inner) = next(&node) {
        node = inner;
        length += 1;
    }
    length
}

/// The node's first child, when it's one of `kinds`: the spine of a chain nested to the left.
fn first_of(node: &SyntaxNode, kinds: &[SyntaxKind]) -> Option<SyntaxNode> {
    node.first_child()
        .filter(|child| kinds.contains(&child.kind()))
}

/// The node's last child, when it's one of `kinds`: the spine through an `else`.
fn last_of(node: &SyntaxNode, kinds: &[SyntaxKind]) -> Option<SyntaxNode> {
    node.last_child()
        .filter(|child| kinds.contains(&child.kind()))
}

const N: usize = 100_000;

#[test]
fn a_sum_of_100000_terms() {
    on_small_stack(|| {
        let input = format!("number s = 1{}\n", " + 1".repeat(N - 1));
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::BIN_EXPR), N - 1);
        assert_eq!(checked.count(SyntaxKind::LITERAL_EXPR), N);
        // `((1 + 1) + 1) + …`: every sum is the left side of the next, and the outermost's
        // right side is the last `1`.
        assert_eq!(
            spine(&checked, SyntaxKind::BIN_EXPR, |n| first_of(
                n,
                &[SyntaxKind::BIN_EXPR]
            )),
            N - 1
        );
        let outermost = checked
            .root()
            .descendants()
            .find(|n| n.kind() == SyntaxKind::BIN_EXPR)
            .unwrap();
        assert_eq!(
            outermost.last_child().map(|c| c.kind()),
            Some(SyntaxKind::LITERAL_EXPR)
        );
    });
}

#[test]
fn a_100000_fold_negation() {
    on_small_stack(|| {
        let input = format!("boolean b = {}true\n", "!".repeat(N));
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::PREFIX_EXPR), N);
        assert_eq!(
            spine(&checked, SyntaxKind::PREFIX_EXPR, |n| first_of(
                n,
                &[SyntaxKind::PREFIX_EXPR]
            )),
            N
        );
    });
}

#[test]
fn a_chain_of_100000_method_calls() {
    on_small_stack(|| {
        let input = format!("x = y{}\n", ".f()".repeat(N));
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::CALL_EXPR), N);
        assert_eq!(checked.count(SyntaxKind::FIELD_EXPR), N);
        // The last call holds its callee, `….f`, which holds the call before it, down to `y`.
        let links = [SyntaxKind::CALL_EXPR, SyntaxKind::FIELD_EXPR];
        assert_eq!(
            spine(&checked, SyntaxKind::CALL_EXPR, |n| first_of(n, &links)),
            2 * N
        );
    });
}

#[test]
fn a_chain_of_100000_field_reads() {
    on_small_stack(|| {
        let input = format!("x = y{}\n", ".a".repeat(N));
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::FIELD_EXPR), N);
        assert_eq!(
            spine(&checked, SyntaxKind::FIELD_EXPR, |n| first_of(
                n,
                &[SyntaxKind::FIELD_EXPR]
            )),
            N
        );
    });
}

#[test]
fn an_if_with_100000_else_ifs() {
    on_small_stack(|| {
        let input = format!(
            "function void f(boolean a) {{\n  if (a) {{}}{} else {{}}\n}}\n",
            " else if (a) {}".repeat(N)
        );
        let checked = check(Entry::File, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::IF_STMT), N + 1);
        assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), N + 1);
        // Each `if` holds its `else` last, and each `else` the next `if`, down to the last
        // `else {}`.
        let links = [SyntaxKind::IF_STMT, SyntaxKind::ELSE_BRANCH];
        assert_eq!(
            spine(&checked, SyntaxKind::IF_STMT, |n| last_of(n, &links)),
            2 * (N + 1)
        );
    });
}

/// The two chains the parser reads by recursion, through `parse_expr` and its growable stack
/// (Compiler → 10. The front end → The parser → Recovery, the table of trees deep with no
/// counted opening, and rule 1 below it): a lambda that returns a lambda, and an `if` used as
/// a value whose branch is another `if` with no braces.
#[test]
fn a_lambda_returning_a_lambda_100000_deep() {
    on_small_stack(|| {
        let input = format!("f = {}1\n", "() => ".repeat(N));
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), N);
        assert_eq!(checked.count(SyntaxKind::PARAM_LIST), N);
        assert_eq!(checked.count(SyntaxKind::LITERAL_EXPR), 1);
        assert_eq!(
            spine(&checked, SyntaxKind::LAMBDA_EXPR, |n| last_of(
                n,
                &[SyntaxKind::LAMBDA_EXPR]
            )),
            N
        );
    });
}

#[test]
fn an_if_value_whose_else_is_another_if_100000_deep() {
    on_small_stack(|| {
        let input = format!("x = if (a) 1{} else 0\n", " else if (a) 1".repeat(N - 1));
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::IF_EXPR), N);
        assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), N);
        assert_eq!(checked.count(SyntaxKind::IF_STMT), 0);
        let links = [SyntaxKind::IF_EXPR, SyntaxKind::ELSE_BRANCH];
        assert_eq!(
            spine(&checked, SyntaxKind::IF_EXPR, |n| last_of(n, &links)),
            2 * N
        );
    });
}

#[test]
fn an_if_value_whose_then_branch_is_another_if_100000_deep() {
    on_small_stack(|| {
        let input = format!("x = {}1{}\n", "if (a) ".repeat(N), " else 2".repeat(N));
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::IF_EXPR), N);
        assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), N);
        assert_eq!(checked.count(SyntaxKind::LITERAL_EXPR), N + 1);
        // Each `if`'s then-branch is the next `if`, a child of its own, not of its `else`.
        assert_eq!(
            spine(&checked, SyntaxKind::IF_EXPR, |n| n
                .children()
                .find(|c| c.kind() == SyntaxKind::IF_EXPR)),
            N
        );
    });
}

/// A run of prefix operators is counted in a loop and wrapped one node per operator, from the
/// inside out (the same rule 1).
#[test]
fn a_100000_fold_await() {
    on_small_stack(|| {
        let input = format!("x = {}f()\n", "await ".repeat(N));
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::PREFIX_EXPR), N);
        assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1);
        assert_eq!(
            spine(&checked, SyntaxKind::PREFIX_EXPR, |n| first_of(
                n,
                &[SyntaxKind::PREFIX_EXPR]
            )),
            N
        );
    });
}

#[test]
fn a_100000_fold_negation_with_spaces_between_the_minuses() {
    on_small_stack(|| {
        // Two `-` that touch are `--`, refused, so each stands apart.
        let input = format!("x = {}1\n", "- ".repeat(N));
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, []);
        assert_eq!(checked.count(SyntaxKind::PREFIX_EXPR), N);
        assert_eq!(checked.count(SyntaxKind::LITERAL_EXPR), 1);
        assert_eq!(
            spine(&checked, SyntaxKind::PREFIX_EXPR, |n| first_of(
                n,
                &[SyntaxKind::PREFIX_EXPR]
            )),
            N
        );
    });
}
