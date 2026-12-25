//! One slip between a declaration's word and its body: the `{` left out, words where it goes, or a
//! bracket too many. Each is one error where it stands, and "everything around it" is intact
//! (Compiler → 10. The front end → The parser → Recovery): the body's members are still read, and so
//! is the declaration below.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S022, S072},
};

use super::{missing, missing_before};
use crate::reads_as::assert_reads_as;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The declaration below each slip.
const BELOW: &str = "record R { string s }\n";

/// The error over `words`, which stand where `item` goes.
fn in_place_of(input: &str, item: Arg, words: &str) -> Diag {
    let fix = NoteId::RemoveOrWriteInItsPlace.with([NoteId::Quoted.with([words]), item.clone()]);
    told_in_place_of(input, item, words, fix)
}

/// The same with the advice `fix`.
fn told_in_place_of(input: &str, item: Arg, words: &str, fix: Arg) -> Diag {
    diag(
        S020 {
            expected: item,
            found: NoteId::Quoted.with([words]),
            fix,
        },
        at(input, words, 0),
        words,
    )
}

/// The error at the first `closer` that `slip` has more than the text as it was meant.
fn closes_nothing(input: &str, closer: &str, nth: usize) -> Diag {
    let opener = if closer == ")" { "(" } else { "{" };
    diag(
        S022 {
            close: closer,
            open: opener,
        },
        at(input, closer, nth),
        closer,
    )
}

#[test]
fn a_brace_left_out_before_a_body_is_one_error_and_its_members_stay() {
    for (broken, meant, found) in [
        (
            "store Cart\n  List<string> xs = []\n  function void f() { g(xs) }\n}\n",
            "store Cart {\n  List<string> xs = []\n  function void f() { g(xs) }\n}\n",
            "List",
        ),
        (
            "store Cart List<string> xs = [] }\n",
            "store Cart { List<string> xs = [] }\n",
            "List",
        ),
        (
            "store Cart mut number n = 0 }\n",
            "store Cart { mut number n = 0 }\n",
            "mut",
        ),
        (
            "record Q\n  string a\n}\n",
            "record Q {\n  string a\n}\n",
            "string",
        ),
        ("record Q string a }\n", "record Q { string a }\n", "string"),
        (
            "collection Posts from \"a\"\n  string title\n}\n",
            "collection Posts from \"a\" {\n  string title\n}\n",
            "string",
        ),
        (
            "tokens\n  color { ink: \"#111\" }\n}\n",
            "tokens {\n  color { ink: \"#111\" }\n}\n",
            "color",
        ),
        (
            "tokens {\n  color ink: \"#111\" }\n  space { small: 4px }\n}\n",
            "tokens {\n  color { ink: \"#111\" }\n  space { small: 4px }\n}\n",
            "ink",
        ),
        (
            "tokens {\n  color ink: \"#111\" }\n}\n",
            "tokens {\n  color { ink: \"#111\" }\n}\n",
            "ink",
        ),
        (
            "tokens {\n  color\n    ink: \"#111\"\n  }\n}\n",
            "tokens {\n  color {\n    ink: \"#111\"\n  }\n}\n",
            "ink",
        ),
        (
            "impl A for B\n  function void f() { }\n}\n",
            "impl A for B {\n  function void f() { }\n}\n",
            "function",
        ),
        (
            "test \"adds\"\n  assert a\n}\n",
            "test \"adds\" {\n  assert a\n}\n",
            "assert",
        ),
    ] {
        let input = format!("{broken}{BELOW}");
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{meant}{BELOW}"),
            &[],
            &[missing_before(&input, "`{`", found, 0)],
        );
    }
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
            &[missing_before(&input, "`{`", "public", 0)],
        );
    }
}

/// Habits from other languages: a record with an `=`, a set of tokens with a name. "One word left over on a line is part of that line's one error." A record with its
/// fields in parentheses is in `records_with_parameters.rs`.
#[test]
fn words_where_the_brace_goes_are_one_error_over_them_and_the_body_stays() {
    for (broken, meant, words) in [
        ("record Q = { string a }\n", "record Q { string a }\n", "="),
        (
            "impl Shape Circle { function number area() { return 1 } }\n",
            "impl Shape { function number area() { return 1 } }\n",
            "Circle",
        ),
        (
            "tokens \"dark\" {\n  color { ink: \"#111\" }\n}\n",
            "tokens {\n  color { ink: \"#111\" }\n}\n",
            "\"dark\"",
        ),
    ] {
        let input = format!("{broken}{BELOW}");
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{meant}{BELOW}"),
            &[words],
            &[in_place_of(&input, NoteId::Quoted.with(["{"]), words)],
        );
    }
}

/// "Nothing inherits" (Types → No classes), so the other record's fields go in this one.
#[test]
fn a_record_that_extends_another_is_one_error_that_names_it() {
    let input = format!("record Q extends P {{ string a }}\n{BELOW}");
    let parent = NoteId::Quoted.with(["P"]);
    let fix = NoteId::WithTheFieldsOf.with([Arg::from("record Q { … }"), parent]);
    let error = told_in_place_of(&input, NoteId::Quoted.with(["{"]), "extends P", fix);
    let meant = format!("record Q {{ string a }}\n{BELOW}");
    assert_reads_as(Entry::File, &input, &meant, &["extends P"], &[error]);
}

/// "An extra one is skipped, and the text after it is read as if it weren't there."
#[test]
fn a_parenthesis_too_many_in_a_header_is_one_error_and_the_rest_stays() {
    for (broken, meant, nth) in [
        (
            "record Q) {\n  string a\n}\n",
            "record Q {\n  string a\n}\n",
            0,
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
            0,
        ),
        (
            "store Cart {\n  mut number n = f(1))\n  mut number m = 0\n}\n",
            "store Cart {\n  mut number n = f(1)\n  mut number m = 0\n}\n",
            1,
        ),
    ] {
        let input = format!("{broken}{BELOW}");
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{meant}{BELOW}"),
            &[")"],
            &[closes_nothing(&input, ")", nth)],
        );
    }
}

/// The `(` that isn't there is part of the same slip, so it has no error of its own.
#[test]
fn a_closing_parenthesis_alone_where_the_parameters_go_is_one_error_and_the_body_stays() {
    let input = concat!(
        "page P) { <p>a</p> }\n",
        "function void f) { g() }\n",
        "interface I { function string h) }\n",
        "record R { string s }\n",
    );
    assert_parse(
        "headers_with_a_closing_parenthesis_alone",
        Entry::File,
        input,
        &[0, 1, 3].map(|nth| closes_nothing(input, ")", nth)),
    );
}

/// The `}` is the one thing wrong, so the `{` that isn't there has no error of its own.
#[test]
fn a_closing_brace_with_no_opening_one_after_a_header_is_one_error() {
    for (broken, meant) in [
        ("config }\n", "config { }\n"),
        ("config\n}\n", "config {\n}\n"),
        ("impl A for B\n}\n", "impl A for B {\n}\n"),
        ("impl A for B\n  }\n", "impl A for B {\n  }\n"),
    ] {
        let input = format!("{broken}{BELOW}");
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{meant}{BELOW}"),
            &["}"],
            &[closes_nothing(&input, "}", 0)],
        );
    }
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
    ] {
        let input = format!("{broken}{BELOW}");
        assert_reads_as(
            Entry::File,
            &input,
            &format!("{meant}{BELOW}"),
            &[],
            &[missing_before(&input, "`)`", "{", 0)],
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
        &[missing(input, Arg::from(NoteId::ATestName), "adds", 0)],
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
    assert_parse(
        "tokens_with_a_name",
        Entry::File,
        input,
        &[missing_before(input, "`{`", "dark", 0)],
    );
}

/// `tokens()` is a call, and no block follows a call.
#[test]
fn tokens_with_parentheses_is_one_error_over_all_of_it() {
    let block = "tokens() {\n  color { ink: \"#111\" }\n}";
    let input = format!("{block}\n{BELOW}");
    assert_parse(
        "tokens_with_parentheses",
        Entry::File,
        &input,
        &[diag(
            S072 {
                found: "tokens() { color { ink: \"#111\" } }",
                fix: NoteId::MoveIntoWhatUsesIt,
            },
            0..block.len(),
            block,
        )],
    );
}
