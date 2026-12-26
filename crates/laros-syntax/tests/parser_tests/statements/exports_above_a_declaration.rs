//! `export`, `expose` and `import` stand at a file's top level alone, and "one inside a body is a
//! single error at its first word" (Language specification → Statements → Grammar). None of the
//! three can end a statement, so what each goes with may stand on a line below it. When that's a
//! declaration of another language, which "gets one error at its first word, which says what to
//! write here" (Language specification → Declarations → The order of parts),
//! that error is the one for both.

use laros_diagnostics::{Message, messages::S157, words::Place};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, at, diag, of_word};

/// The error at the `import` or at the `expose` in `input`, which only a file's top level holds.
fn not_in_a_body(input: &str, word: &str) -> Diag {
    let message = match word {
        "import" => Message::from(S157::Import {}),
        _ => Message::from(S157::Export { word }),
    };
    diag(message, at(input, word, 0), word)
}

#[test]
fn an_export_above_another_languages_word_is_that_words_one_error() {
    let input = "component C() {\n  export\n  class K { }\n  <p>a</p>\n}\n";
    let expected = [of_word("class", Place::Declaration, at(input, "class", 0))];
    let checked = assert_errors(Entry::File, input, &expected);
    assert_eq!(checked.count(SyntaxKind::NAME_DEF), 2);

    let input = "function void f() {\n  expose\n  let x = 1\n}\n";
    let expected = [of_word("let", Place::Statement, at(input, "let", 0))];
    let checked = assert_errors(Entry::File, input, &expected);
    assert_eq!(checked.count(SyntaxKind::NAME_DEF), 2);
}

/// With nothing of another language after it, the word itself has the error.
#[test]
fn an_expose_with_nothing_else_wrong_after_it_is_one_error_at_the_word() {
    for (input, functions) in [
        (
            "function void f() {\n  expose\n  function void g() {}\n}\n",
            2,
        ),
        ("function void f() {\n  expose\n}\n", 1),
        // `let` is a parameter's name here, and `let [a]` an item of its list.
        (
            "function void f(List<number> let, number a) {\n  expose let [a]\n}\n",
            1,
        ),
    ] {
        let expected = [not_in_a_body(input, "expose")];
        let checked = assert_errors(Entry::File, input, &expected);
        let found = checked.count(SyntaxKind::FUNCTION_DECL);
        assert_eq!(found, functions, "{input}");
    }
}

/// On one line it's one item, with one error at its first word.
#[test]
fn a_refused_word_before_a_refused_declaration_on_its_line_is_one_error_at_the_word() {
    for (input, word) in [
        (
            "function void f() {\n  import void g() {}\n  a()\n}\n",
            "import",
        ),
        (
            "function void f() {\n  expose export void g() {}\n  a()\n}\n",
            "expose",
        ),
    ] {
        let expected = [not_in_a_body(input, word)];
        let checked = assert_errors(Entry::File, input, &expected);
        assert_eq!(checked.count(SyntaxKind::CALL_EXPR), 1, "{input}");
    }
}
