//! "`assert`, `mock` and `provide` are statements only inside" a test's body (Language specification
//! → Declarations, `test`). Anywhere else, one written as such a statement is one error at its word,
//! and what it holds is read, so the names in it stay known. The words are ordinary names there too,
//! so one that a name could stand for is that name.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

fn only_in_a_test(input: &str, word: &str, nth: usize) -> Diag {
    diag(
        Code::S158,
        at(input, word, nth),
        word,
        &format!("`{word}` works only in a `test`"),
        "Move it into a `test`, or remove it.",
    )
}

#[test]
fn a_tests_statement_in_a_function_is_one_error_at_its_word() {
    let input = concat!(
        "function void f() {\n",
        "  assert a == 1\n",
        "  assert !b\n",
        "  mock listTodos => Done([])\n",
        "  mock db.todos.all => { \"a\": 1 }\n",
        "  provide Viewer { id: 1 }\n",
        "  provide \"a\"\n",
        "  c()\n",
        "}\n",
    );
    let checked = assert_parse(
        "test_statements_in_a_function",
        Entry::File,
        input,
        &[
            only_in_a_test(input, "assert", 0),
            only_in_a_test(input, "assert", 1),
            only_in_a_test(input, "mock", 0),
            only_in_a_test(input, "mock", 1),
            only_in_a_test(input, "provide", 0),
            only_in_a_test(input, "provide", 1),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ASSERT_STMT), 2);
    assert_eq!(checked.count(SyntaxKind::MOCK_STMT), 2);
    assert_eq!(checked.count(SyntaxKind::PROVIDE_STMT), 2);
}

#[test]
fn a_tests_statement_in_a_component_is_the_same_error_and_the_markup_stays() {
    let input = concat!(
        "component C() {\n",
        "  assert a == 1\n",
        "  mock f => 1\n",
        "  <p>a</p>\n",
        "}\n",
    );
    let checked = assert_parse(
        "test_statements_in_a_component",
        Entry::File,
        input,
        &[
            only_in_a_test(input, "assert", 0),
            only_in_a_test(input, "mock", 0),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 1);
}

#[test]
fn the_three_words_are_names_where_a_name_can_stand() {
    let input = concat!(
        "assert(a)\n",
        "mock(f)\n",
        "provide = 1\n",
        "x = mock.count + assert[0]\n",
    );
    let checked = assert_parse("assert_mock_and_provide_as_names", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
}
