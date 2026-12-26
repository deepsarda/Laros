//! One slip between a declaration's word and its body: the `{` left out, words where it goes, or a
//! bracket too many. Each is one error where it stands, and "everything around it" is intact
//! (Compiler → 10. The front end → The parser → Recovery): the body's members are still read, and so
//! is the declaration below.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S072, S198},
};

use crate::reads_as::assert_reads_as;
use crate::{Entry, assert_errors, assert_parse, assert_tree, at, behind, diag, one_error_on};

/// The declaration below each slip.
const BELOW: &str = "record R { string s }\n";

#[test]
fn a_brace_left_out_before_a_body_is_one_error_and_its_members_stay() {
    for (broken, meant, line) in [
        (
            "store Cart\n  List<string> xs = []\n  function void f() { g(xs) }\n}\n",
            "store Cart {\n  List<string> xs = []\n  function void f() { g(xs) }\n}\n",
            1,
        ),
        (
            "store Cart List<string> xs = [] }\n",
            "store Cart { List<string> xs = [] }\n",
            1,
        ),
        (
            "store Cart mut number n = 0 }\n",
            "store Cart { mut number n = 0 }\n",
            1,
        ),
        (
            "record Q\n  string a\n}\n",
            "record Q {\n  string a\n}\n",
            1,
        ),
        ("record Q string a }\n", "record Q { string a }\n", 1),
        (
            "collection Posts from \"a\"\n  string title\n}\n",
            "collection Posts from \"a\" {\n  string title\n}\n",
            1,
        ),
        (
            "tokens\n  color { ink: \"#111\" }\n}\n",
            "tokens {\n  color { ink: \"#111\" }\n}\n",
            1,
        ),
        (
            "tokens {\n  color ink: \"#111\" }\n  space { small: 4px }\n}\n",
            "tokens {\n  color { ink: \"#111\" }\n  space { small: 4px }\n}\n",
            2,
        ),
        (
            "tokens {\n  color ink: \"#111\" }\n}\n",
            "tokens {\n  color { ink: \"#111\" }\n}\n",
            2,
        ),
        (
            "tokens {\n  color\n    ink: \"#111\"\n  }\n}\n",
            "tokens {\n  color {\n    ink: \"#111\"\n  }\n}\n",
            2,
        ),
        (
            "impl A for B\n  function void f() { }\n}\n",
            "impl A for B {\n  function void f() { }\n}\n",
            1,
        ),
        (
            "test \"adds\"\n  assert a\n}\n",
            "test \"adds\" {\n  assert a\n}\n",
            1,
        ),
    ] {
        let input = format!("{broken}{BELOW}");
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{meant}{BELOW}"),
            &[],
            &[one_error_on(line, Entry::File, &input)],
        );
    }
}

/// The `}` is the body's, so it has no error of its own.
#[test]
fn a_brace_left_out_before_a_break_is_one_error_whose_quick_fix_writes_it() {
    let input = "function void f() break }\n";
    let message = S020::Bracket {
        missing: "{",
        place: NoteId::Here,
    };
    let missing = diag(message, behind(input, ")", 0), "").safe(" {");
    let meant = "function void f() { break }\n";
    assert_reads_as(Entry::File, input, meant, &[], &[missing]);
}

#[test]
fn a_brace_left_out_after_env_is_one_error_and_its_variables_stay() {
    for (broken, meant) in [
        (
            "env public string appUrl = \"x\" }",
            "env { public string appUrl = \"x\" }",
        ),
        (
            "env\n  public string appUrl = \"x\"\n}",
            "env {\n  public string appUrl = \"x\"\n}",
        ),
    ] {
        let config = |env: &str| format!("target: Node()\n{env}\nauth: a\n");
        let input = config(broken);
        assert_reads_as(
            Entry::Config,
            &input,
            &config(meant),
            &[],
            &[diag(
                S020::Bracket {
                    missing: "{",
                    place: NoteId::AfterWord.with(["env"]),
                },
                behind(&input, "env", 0),
                "",
            )
            .with_its_edit(Entry::Config, &input)],
        );
    }
}

/// "Nothing inherits" (Types → No classes).
#[test]
fn a_record_that_extends_another_is_one_error_over_it_and_the_body_stays() {
    let input = format!("record Q extends P {{ string a }}\n{BELOW}");
    let error = diag(S198::Extends {}, at(&input, "extends P", 0), "extends P");
    let meant = format!("record Q {{ string a }}\n{BELOW}");
    assert_reads_as(Entry::File, &input, &meant, &["extends P"], &[error]);
}

/// "An extra one is skipped, and the text after it is read as if it weren't there."
#[test]
fn a_parenthesis_too_many_in_a_header_is_one_error_and_the_rest_stays() {
    for (broken, meant, line) in [
        (
            "record Q) {\n  string a\n}\n",
            "record Q {\n  string a\n}\n",
            1,
        ),
        (
            "component C()) requires Viewer { <p>a</p> }\n",
            "component C() requires Viewer { <p>a</p> }\n",
            1,
        ),
        ("page P()) { <p>a</p> }\n", "page P() { <p>a</p> }\n", 1),
        ("tag Todos(string id))\n", "tag Todos(string id)\n", 1),
        (
            "interface I { function void f() )}\n",
            "interface I { function void f() }\n",
            1,
        ),
        (
            "store Cart {\n  mut number n = 0\n  ) mut number m = 0\n}\n",
            "store Cart {\n  mut number n = 0\n  mut number m = 0\n}\n",
            3,
        ),
        (
            "store Cart {\n  mut number n = f(1))\n  mut number m = 0\n}\n",
            "store Cart {\n  mut number n = f(1)\n  mut number m = 0\n}\n",
            2,
        ),
    ] {
        let input = format!("{broken}{BELOW}");
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{meant}{BELOW}"),
            &[")"],
            &[one_error_on(line, Entry::File, &input)],
        );
    }
}

/// The `(` that isn't there is part of the same slip, so it has no error of its own.
#[test]
fn a_closing_parenthesis_alone_where_the_parameters_go_is_one_error_and_the_body_stays() {
    let input = concat!(
        "page P) { <p>a</p> }\n",
        "component C) { <p>a</p> }\n",
        "function void f) { g() }\n",
        "interface I { function string h) }\n",
        "record R { string s }\n",
    );
    assert_tree(
        "headers_with_a_closing_parenthesis_alone",
        Entry::File,
        input,
    );
}

#[test]
fn a_parenthesis_left_open_before_the_brace_is_one_error_and_the_body_stays() {
    for (broken, meant) in [
        ("page P( { <p>a</p> }\n", "page P() { <p>a</p> }\n"),
        ("page P ( { <p>a</p> }\n", "page P () { <p>a</p> }\n"),
        (
            "page P(string a { <p>a</p> }\n",
            "page P(string a) { <p>a</p> }\n",
        ),
        (
            "function void f(string a, {\n  g()\n}\n",
            "function void f(string a) {\n  g()\n}\n",
        ),
        (
            "function number f(number a,\n  number b { return a }\n",
            "function number f(number a,\n  number b) { return a }\n",
        ),
    ] {
        let input = format!("{broken}{BELOW}");
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{meant}{BELOW}"),
            &[],
            &[one_error_on(1, Entry::File, &input)],
        );
    }
}

/// `test`'s name is a string, so what stands in its place is the error, and the test keeps its
/// body.
#[test]
fn a_test_named_with_words_is_one_error_and_keeps_its_body() {
    let input = concat!(
        "test adds up {\n",
        "  assert a\n",
        "}\n",
        "test \"ok\" { assert b }\n",
    );
    assert_parse(
        "test_named_with_words",
        Entry::File,
        input,
        &[diag(
            S020::Name {
                kind: "test",
                example: "test \"adds two numbers\"",
            },
            behind(input, "test", 0),
            "",
        )],
    );
}

/// A name after `tokens` can only be a group's, so the `{` is missing before it.
#[test]
fn a_name_before_the_brace_of_tokens_is_one_error_there() {
    let input = concat!(
        "tokens dark {\n",
        "  color { ink: \"#111\" }\n",
        "}\n",
        "record R { string s }\n",
    );
    assert_errors(
        Entry::File,
        input,
        &[diag(
            S020::Bracket {
                missing: "{",
                place: NoteId::AfterWord.with(["tokens"]),
            },
            behind(input, "tokens", 0),
            "",
        )
        .with_its_edit(Entry::File, input)],
    );
}

/// `tokens()` is a call, and no block follows a call.
#[test]
fn tokens_with_parentheses_is_one_error_over_all_of_it() {
    let block = "tokens() {\n  color { ink: \"#111\" }\n}";
    let input = format!("{block}\n{BELOW}");
    assert_errors(
        Entry::File,
        &input,
        &[diag(S072::ToDo {}, 0..block.len(), block)],
    );
}
