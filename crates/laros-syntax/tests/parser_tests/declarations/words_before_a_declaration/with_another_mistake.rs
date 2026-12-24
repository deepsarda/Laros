//! Words before what isn't Laros's either, whose own error is about the words too, and before a
//! declaration that can't stand where it does, whose place is the one error.

use laros_diagnostics::Code;

use super::WORDS;
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The one error over `written`.
fn error(code: Code, input: &str, written: &str, message: &str, fix: &str) -> Diag {
    diag(code, at(input, written, 0), written, message, fix)
}

/// "One error over the words" and what they stand before, which writes all of it in Laros.
#[test]
fn a_word_before_another_languages_declaration_is_part_of_its_one_error() {
    let input = concat!(
        "private const f = () => 1\n",
        "private const { a, b } = c\n",
        "private function Card({ title }) { return <p>x</p> }\n",
        "private const n = 1\n",
        "public record Point(int x, int y)\n",
        "record R { string s }\n",
    );
    let n = at(input, "private const n", 0).start;
    assert_parse(
        "words_before_other_languages_declarations",
        Entry::File,
        input,
        &[
            error(
                Code::S156,
                input,
                "private const f = () =>",
                "Laros has no `private const`",
                "Write a function, like function number f() { … }.",
            ),
            {
                let start = at(input, "private const {", 0).start;
                diag(
                    Code::S156,
                    start..start + "private const".len(),
                    "private const",
                    "Laros has no `private const`",
                    "Read each field on its own, like `string a = c.a`.",
                )
            },
            error(
                Code::S179,
                input,
                "private function Card({ title })",
                "`Card` is a component, written as in React",
                "Write `component Card(string title) { … }`, with its markup in the body and no \
                 `return`.",
            ),
            diag(
                Code::S150,
                n..n + "private".len(),
                "private",
                "`private` isn't a type, and a declaration starts with its type",
                "Write it like `number n`.",
            ),
            error(
                Code::S156,
                input,
                "public",
                "Laros has no `public`",
                "Write a record, like record Point { number x; number y }.",
            ),
        ],
    );
}

const COMPONENT: &str = "component D() { <p>a</p> }";

/// Its place is the mistake, whatever stands before it: without the words it can't stand there
/// either.
#[test]
fn words_before_a_declaration_out_of_its_place_leave_that_the_one_error() {
    let mut wrong = Vec::new();
    for words in WORDS {
        let line = format!("{words} {COMPONENT}");
        let first = words.split(' ').next().unwrap_or(words);
        let in_a_body = (
            Code::S157,
            "component",
            "`component` can't stand in a body: only a file's top level holds it".to_owned(),
            "Move it out of the body, to the file's top level.",
        );
        let in_a_store = (
            Code::S118,
            line.as_str(),
            format!("a store holds values and functions, so `{line}` can't stand in it"),
            "Move it out of the store, to the top level of the file.",
        );
        let in_an_impl = (
            Code::S020,
            first,
            format!("expected a function, found `{first}`"),
            "Add a function here.",
        );
        let in_an_interface = (
            Code::S020,
            first,
            format!("expected a function signature, found `{first}`"),
            "Add a function signature here.",
        );
        for (text, (code, written, message, fix)) in [
            (
                "function void f() {\n  §\n  a()\n}\nnumber n = 1\n",
                &in_a_body,
            ),
            ("page P() {\n  §\n  <p>b</p>\n}\nnumber n = 1\n", &in_a_body),
            (
                "store S {\n  §\n  mut number n = 1\n}\nnumber m = 1\n",
                &in_a_store,
            ),
            (
                "impl R {\n  §\n  function void g() { a() }\n}\nnumber n = 1\n",
                &in_an_impl,
            ),
            (
                "interface N {\n  §\n  function void g()\n}\nnumber n = 1\n",
                &in_an_interface,
            ),
        ] {
            let input = text.replace('§', &line);
            let found = check(Entry::File, &input).diags;
            if found != [error(*code, &input, written, message, fix)] {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, WORDS.len() * 5);
}

#[test]
fn the_trees_around_words_before_a_declaration_out_of_its_place() {
    let input = concat!(
        "function void f() {\n",
        "  private component InABody() { <p>a</p> }\n",
        "  a()\n",
        "}\n",
        "store S {\n",
        "  public static tag InAStore(string a)\n",
        "  mut number n = 1\n",
        "}\n",
        "impl R {\n",
        "  internal union InAnImpl = A | B\n",
        "  function void g() { a() }\n",
        "}\n",
        "number m = 1\n",
    );
    assert_parse(
        "words_before_declarations_out_of_their_place",
        Entry::File,
        input,
        &[
            error(
                Code::S157,
                input,
                "component",
                "`component` can't stand in a body: only a file's top level holds it",
                "Move it out of the body, to the file's top level.",
            ),
            error(
                Code::S118,
                input,
                "public static tag InAStore(string a)",
                "a store holds values and functions, so `public static tag InAStore(string a)` can't \
                 stand in it",
                "Move it out of the store, to the top level of the file.",
            ),
            error(
                Code::S020,
                input,
                "internal",
                "expected a function, found `internal`",
                "Add a function here.",
            ),
        ],
    );
}

/// In a body that gives markup, a line of nothing but words is text, whatever its words are.
#[test]
fn a_line_of_words_in_markup_is_text_whatever_its_words() {
    for line in [
        "public page views are up",
        "private store hours, and more",
        "open page",
        "the final test of value",
    ] {
        let input = format!("component C() {{\n  {line}\n  <p>b</p>\n}}\nnumber n = 1\n");
        let expected = error(
            Code::S024,
            &input,
            line,
            &format!("`{line}` is text in the wrong place: a body's top level is code"),
            &format!(
                "Put it inside a tag, like <p>{line}</p>, or write it as a string: \"{line}\"."
            ),
        );
        assert_eq!(check(Entry::File, &input).diags, [expected], "{input:?}");
    }
}
