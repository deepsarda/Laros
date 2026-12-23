//! A `match` ends at its `}`, whatever the line below it looks like (Language specification →
//! Statements → match). In a test, `mock f => …`, and an `assert` or a `provide` of a lambda, have
//! the `=>` of an arm, and each is its own statement all the same.

use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse};

/// Both forms a `match` has: with its arms on its own line, and with a line for each.
const MATCHES: [&str; 2] = [
    "  match (x) { Circle => 1 }\n",
    "  match (x) {\n    Circle => 1\n    _ => { a() }\n  }\n",
];

#[test]
fn each_statement_of_a_test_below_a_match_leaves_the_match_whole() {
    for (name, statement) in [
        // The specification's own (Statements → Statements in a test).
        (
            "mock_of_a_state_below_a_match",
            "mock listTodos => Pending(why: Offline)",
        ),
        (
            "mock_of_a_database_function_below_a_match",
            "mock db.users.isAdmin => false",
        ),
        (
            "provided_record_below_a_match",
            "provide Viewer { userId: me, name: \"Asha\", sessionId: SessionId(\"s1\") }",
        ),
        (
            "assertion_below_a_match",
            "assert s.getByText(\"Milk\").isVisible()",
        ),
        ("mock_of_a_duration_below_a_match", "mock f => 10m"),
        // An expression may start with a lambda, though what `assert` takes is a `boolean`.
        (
            "assertion_that_starts_with_a_lambda_below_a_match",
            "assert (Todo a) => a",
        ),
        ("provided_lambda_below_a_match", "provide (Todo a) => b"),
    ] {
        let input = format!(
            "test \"t\" {{\n{}  {statement}\n{}  {statement}\n  b()\n}}\n",
            MATCHES[0], MATCHES[1]
        );
        let checked = assert_parse(name, Entry::File, &input, &[]);
        assert_eq!(checked.count(SyntaxKind::MATCH_EXPR), 2, "{input}");
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 3, "{input}");
    }
}

/// Outside a test the three words are names, and `mock f` there is no statement; what else may
/// stand below a `match` is any other one.
#[test]
fn a_statement_that_holds_a_lambda_below_a_match_leaves_the_match_whole() {
    let input = concat!(
        "match (x) { Circle => 1 }\n",
        "f((Todo a) => a)\n",
        "match (x) { Circle => 1 }\n",
        "((Todo) => string) g = (Todo a) => a.id\n",
        "match (x) { Circle => 1 }\n",
        "y = (Todo a) => a\n",
    );
    let checked = assert_parse("lambdas_below_a_match", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 3);
    assert_eq!(checked.count(SyntaxKind::LAMBDA_EXPR), 3);
}
