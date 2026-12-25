//! Contextual keywords are ordinary names outside their position (Language
//! specification → Lexical structure → Keywords → Contextual keywords).

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::{ast, ast::AstNode};

use crate::{Entry, assert_parse, diag};

#[test]
fn contextual_keywords_are_names_outside_their_position() {
    let input = concat!(
        "function void f() {\n",
        "  ((string, number) => boolean)? cb = null\n",
        "  number a = source + 1\n",
        "  derived += 1\n",
        "  boolean b = ref == null\n",
        "  mount()\n",
        "  assert()\n",
        "  if (b) { provide }\n",
        "  Box<number> c = Box { value: 1 }\n",
        "  ns.Box<number> d = ns.Box { value: 2 }\n",
        "  fn1 = () => { \"a\\\"b\": 1 }\n",
        "  Done\n",
        "  bar()\n",
        "  Done\n",
        "  <p>hi</p>\n",
        "}\n",
    );
    let checked = assert_parse(
        "expressions_contextual_and_records",
        Entry::File,
        input,
        &[],
    );

    // A function type's return type is its last type, not its second parameter.
    let fn_ty = checked
        .root()
        .descendants()
        .find_map(ast::FunctionType::cast)
        .expect("a FunctionType node");
    assert_eq!(
        fn_ty.return_type().expect("return type").syntax().text(),
        "boolean"
    );
    assert_eq!(fn_ty.types().count(), 3);
}

#[test]
fn test_statement_words_are_names_outside_a_test() {
    // `assert`, `mock` and `provide` are keywords only at the start of a statement in a test
    // (Lexical structure → Keywords → Contextual keywords); in a function, as names, they give no error.
    let input = concat!(
        "function void f(boolean b) {\n",
        "  if (b) { provide }\n",
        "  assert()\n",
        "  mock()\n",
        "  number provide = 1\n",
        "  log.info(assert, mock)\n",
        "}\n",
    );
    assert_parse("test_words_as_names", Entry::File, input, &[]);
}

#[test]
fn test_statement_words_start_statements_in_a_test() {
    let input = concat!(
        "test \"t\" {\n",
        "  mock db.todos.list => []\n",
        "  provide viewer\n",
        "  assert 1 + 1 == 2\n",
        "  if (ready) { assert done }\n",
        "}\n",
    );
    assert_parse("test_words_as_statements", Entry::File, input, &[]);
}

#[test]
fn test_statement_words_start_statements_anywhere_inside_a_test() {
    // Inside a `test`, a lambda's block, a nested function, a timer's block and a markup
    // block are statement lists of the test too.
    let input = concat!(
        "test \"t\" {\n",
        "  List<number> xs = [1].map((number x) => { assert x > 0; return x })\n",
        "  function void h() { mock db.todos.list => [] }\n",
        "  after(1s) { provide viewer }\n",
        "  <div>@if (ready) { assert done }</div>\n",
        "}\n",
    );
    let checked = assert_parse("test_words_in_nested_blocks", Entry::File, input, &[]);
    assert_eq!(
        [
            checked.count(laros_syntax::SyntaxKind::ASSERT_STMT),
            checked.count(laros_syntax::SyntaxKind::MOCK_STMT),
            checked.count(laros_syntax::SyntaxKind::PROVIDE_STMT),
        ],
        [2, 1, 1]
    );
}

/// Each of these words starts a declaration or a timer, and none does here: no type and no name
/// follows it on its line, or no `(` and block.
#[test]
fn a_word_that_starts_a_timer_or_a_declaration_is_a_name_before_a_value() {
    let statements = [
        "after = Todo { a: 1 }",
        "every = Todo { a: 1 }",
        "everyFrame = Todo { a: 1 }",
        "mount(Pro)",
        "ref(Pro)",
        "derived(Pro)",
        "source(Pro)",
    ];
    for statement in statements {
        let word: String = statement
            .chars()
            .take_while(char::is_ascii_alphabetic)
            .collect();
        // The lines below aren't part of the statement, though they start with a name and a type.
        let input = format!("{statement}\ntotal = 0\nnumber y = 1\n{statement}\n");
        let checked = assert_parse(&format!("{word}_as_a_name"), Entry::Body, &input, &[]);
        let own: Vec<_> = checked
            .root()
            .children()
            .map(|node| node.text().to_string())
            .collect();
        assert_eq!(own, [statement, "total = 0", "number y = 1", statement]);
    }
    let component = format!(
        "component C() {{\n  function void f() {{\n    {}\n  }}\n  <p>a</p>\n}}\n",
        statements.join("\n    ")
    );
    assert_parse("declaring_words_as_names", Entry::File, &component, &[]);
}

/// The line break after the `)` ends the call, so the `x = 1` below isn't the declaration's name
/// and value.
#[test]
fn a_call_of_mount_above_an_assignment_is_a_call_and_an_assignment() {
    for word in ["mount", "ref", "derived", "source"] {
        let input = format!("{word}(Pro)\nx = 1\n{word}(Pro) \nnumber y = 2\n");
        let checked = assert_parse(
            &format!("call_of_{word}_above_an_assignment"),
            Entry::Body,
            &input,
            &[],
        );
        assert_eq!(checked.root().children().count(), 4, "{input}");
    }
}

/// With a type after it the word starts a declaration, whose name is missing at the line's end.
#[test]
fn a_mount_without_its_name_is_one_error_and_the_line_below_is_a_statement() {
    let no_name = |start: usize| {
        diag(
            S020 {
                expected: NoteId::AName,
                found: NoteId::ALineBreak,
                fix: NoteId::AddHere.with([NoteId::AName]),
            },
            start..start,
            "",
        )
    };
    for word in ["mount", "ref"] {
        let input = format!("{word} Pro\nx = 1\n{word} Pro\n");
        let line = word.len() + " Pro".len();
        let checked = assert_parse(
            &format!("{word}_without_its_name"),
            Entry::Body,
            &input,
            &[no_name(line), no_name(input.len() - 1)],
        );
        assert_eq!(checked.root().children().count(), 3, "{input}");
    }
}
