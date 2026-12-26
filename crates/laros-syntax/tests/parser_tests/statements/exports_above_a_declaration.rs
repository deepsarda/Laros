//! `export`, `expose` and `import` stand at a file's top level alone, and "one inside a body is a
//! single error at its first word" (Language specification → Statements → Grammar). None of the
//! three can end a statement, so what each goes with may stand on a line below it. When that's a
//! declaration of another language, which "gets one error at its first word, which says what to
//! write here" (Language specification → Declarations → The order of parts),
//! that error is the one for both.

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S156, S157},
    words::Place,
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_tree, at, diag, of_word};

/// The error at the `import` or at the `expose` in `input`, which only a file's top level holds.
fn not_in_a_body(input: &str, word: &str) -> Diag {
    let message = match word {
        "import" => Message::from(S157::Import {}),
        _ => Message::from(S157::Export { word }),
    };
    diag(message, at(input, word, 0), word)
}

/// The error at `word`, another language's.
fn has_no(input: &str, word: &str, fix: impl Into<Arg>) -> Diag {
    diag(S156 { word, fix }, at(input, word, 0), word)
}

/// The error at `head`, the type and the name of a function written without its `function`.
fn has_no_function(input: &str, head: &str) -> Diag {
    diag(
        S156 {
            word: format!("{head}(…)"),
            fix: NoteId::WriteOneLike.with([
                Arg::from(NoteId::AFunction),
                Arg::from(format!("function {head}() {{ … }}")),
            ]),
        },
        at(input, head, 0),
        head,
    )
}

#[test]
fn an_export_above_a_function_without_its_word_is_the_functions_one_error() {
    for (input, head) in [
        (
            "function void f() {\n  expose\n  void g() {}\n}\n",
            "void g",
        ),
        (
            "function void f() {\n  export <!-- c -->\n  <!-- d -->\n\n  number g() { return 1 }\n}\n",
            "number g",
        ),
        (
            "function void f() {\n  @allow(longName)\n  expose\n  void g() {}\n}\n",
            "void g",
        ),
        (
            "store S {\n  @allow(longName) expose\n  void g() {}\n}\n",
            "void g",
        ),
    ] {
        let expected = [has_no_function(input, head)];
        let checked = assert_errors(Entry::File, input, &expected);
        assert_eq!(checked.count(SyntaxKind::NAME_DEF), 2, "{input}");
    }
}

#[test]
fn an_export_above_another_languages_word_is_that_words_one_error() {
    for (input, word, fix) in [
        (
            "function void f() {\n  expose\n  async function void g() {}\n}\n",
            "async",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::TheFunctionWithoutIt),
                Arg::from("function void g()"),
            ]),
        ),
        (
            "component C() {\n  export\n  class K { }\n  <p>a</p>\n}\n",
            "class",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::ARecord),
                Arg::from("record K { … } for its data, and impl K { … } for its methods"),
            ]),
        ),
    ] {
        let expected = [has_no(input, word, fix)];
        let checked = assert_errors(Entry::File, input, &expected);
        assert_eq!(checked.count(SyntaxKind::NAME_DEF), 2, "{input}");
    }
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

/// "A declaration below an unfinished one is kept whole" (Compiler → 10. The front end → The parser →
/// Recovery, item 3), with the error it has of its own.
#[test]
fn a_refused_word_above_a_refused_declaration_is_an_error_on_each_line() {
    for (input, word) in [
        (
            "function void f() {\n  import\n  void g() {}\n}\n",
            "import",
        ),
        (
            "function void f() {\n  expose\n  export void g() {}\n}\n",
            "expose",
        ),
    ] {
        let expected = [not_in_a_body(input, word), has_no_function(input, "void g")];
        let checked = assert_errors(Entry::File, input, &expected);
        assert_eq!(checked.count(SyntaxKind::NAME_DEF), 2, "{input}");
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

/// `async` is a name but before `function` on its line, and an attribute goes with what's below it.
#[test]
fn a_name_or_an_attribute_above_a_function_without_its_word_adds_no_error() {
    for input in [
        "function void f() {\n  async\n  void g() {}\n}\n",
        "function void f() {\n  @allow(longName)\n  void g() {}\n}\n",
    ] {
        let expected = [has_no_function(input, "void g")];
        let checked = assert_errors(Entry::File, input, &expected);
        assert_eq!(checked.count(SyntaxKind::NAME_DEF), 2, "{input}");
    }
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_exports_above_a_declaration() {
    assert_tree(
        "attribute_and_expose_on_a_line_in_a_store_above_a_function_without_its_word",
        Entry::File,
        "store S {\n  @allow(longName) expose\n  void g() {}\n}\n",
    );
}
