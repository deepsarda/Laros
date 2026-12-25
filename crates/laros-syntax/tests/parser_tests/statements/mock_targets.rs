//! A test's `mock` statement (Language specification → Statements → Statements in a test):
//! `MockStmt = "mock" MockTarget "=>" Expression` with `MockTarget = identifier { "."
//! identifier }`. The target is read as the same names are anywhere a value goes, a path and a
//! field for each `.`; a target that is missing, or that stops at a `.`, is one error, and the
//! rest of the statement reads on.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, at, diag};

fn in_a_test(line: &str) -> String {
    format!("test \"t\" {{\n  {line}\n}}\n")
}

#[test]
fn a_mock_of_one_name_is_a_path_then_its_value() {
    let input = in_a_test("mock listTodos => 1");
    assert_parse("mock_of_one_name", Entry::File, &input, &[]);
}

#[test]
fn a_mock_of_a_database_function_is_a_field_for_each_dot() {
    let input = in_a_test("mock db.users.isAdmin => false");
    assert_parse("mock_of_a_database_function", Entry::File, &input, &[]);
}

/// A line that starts with `mock` starts a statement in a test, so the `=>` on it is the mock's,
/// and no arm of the `match` above.
#[test]
fn a_mock_right_below_a_match_leaves_the_match_whole() {
    let input = concat!(
        "test \"t\" {\n",
        "  match (a) {\n",
        "    1 => b()\n",
        "    _ => c()\n",
        "  }\n",
        "  mock d => 1\n",
        "  match (a) { 1 => b(); _ => c() }\n",
        "  mock e.f => 2\n",
        "  g()\n",
        "}\n",
    );
    let checked = assert_parse("mock_right_below_a_match", Entry::File, input, &[]);
    assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 4);
    assert_eq!(checked.count(SyntaxKind::MOCK_STMT), 2);
}

/// `db.` has no name after its `.`: the one error is right behind it, and the value after the `=>` is
/// still read.
#[test]
fn a_mock_target_ending_in_a_dot_is_one_error_behind_the_dot() {
    let input = in_a_test("mock db. => false");
    assert_parse(
        "mock_target_ending_in_a_dot",
        Entry::File,
        &input,
        &[diag(
            Code::S020,
            at(&input, " =>", 0).start..at(&input, " =>", 0).start,
            "",
            "expected a member name, found `=>`",
            "Add a member name here.",
        )],
    );
}

/// With no target, `mock` names nothing: one error, at what stands where the target goes.
#[test]
fn a_mock_with_no_target_is_one_error() {
    let input = in_a_test("mock => 1");
    assert_parse(
        "mock_with_no_target",
        Entry::File,
        &input,
        &[diag(
            Code::S076,
            at(&input, "=>", 0),
            "=>",
            "`mock` names the function it replaces, and there's none here",
            "Write the function after `mock`, like `mock api.fetch => value`.",
        )],
    );
}
