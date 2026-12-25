//! Words before what isn't Laros's either, whose own error is about the words too, and before a
//! declaration that can't stand where it does, whose place is the one error.

use laros_diagnostics::{
    Arg, Message, NoteId,
    messages::{S020, S024, S118, S150, S156, S157, S179},
};

use super::WORDS;
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The one error over `written`.
fn error(message: impl Into<Message>, input: &str, written: &str) -> Diag {
    diag(message, at(input, written, 0), written)
}

/// "One error over the words", whose advice writes what they stand before in Laros too.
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
                S156 {
                    word: "private const",
                    fix: NoteId::WriteOneLike.with([
                        Arg::from(NoteId::AFunction),
                        Arg::from("function number f() { … }"),
                    ]),
                },
                input,
                "private const",
            ),
            {
                let start = at(input, "private const {", 0).start;
                diag(
                    S156 {
                        word: "private const",
                        fix: NoteId::ReadEachFieldOnItsOwn.with(["string a = c.a"]),
                    },
                    start..start + "private const".len(),
                    "private const",
                )
            },
            error(
                S179 {
                    name: "Card",
                    kind: NoteId::AComponent,
                    right: "component Card(string title)",
                    moved: "",
                    rest: "",
                },
                input,
                "private function Card({ title })",
            ),
            diag(
                S150 {
                    found: "private",
                    example: "number n",
                },
                n..n + "private".len(),
                "private",
            ),
            error(
                S156 {
                    word: "public",
                    fix: NoteId::WriteOneLike.with([
                        Arg::from(NoteId::ARecord),
                        Arg::from("record Point { number x; number y }"),
                    ]),
                },
                input,
                "public",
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
        let in_a_body = (Message::from(S157 { word: "component" }), "component");
        let in_a_store = (
            Message::from(S118 {
                found: &line,
                fix: NoteId::MoveOutOfTheStore,
            }),
            line.as_str(),
        );
        let in_an_impl = (
            Message::from(S020 {
                expected: NoteId::AFunction,
                found: NoteId::Quoted.with([first]),
                fix: NoteId::AddHere.with([NoteId::AFunction]),
            }),
            first,
        );
        let in_an_interface = (
            Message::from(S020 {
                expected: NoteId::AFunctionSignature,
                found: NoteId::Quoted.with([first]),
                fix: NoteId::AddHere.with([NoteId::AFunctionSignature]),
            }),
            first,
        );
        for (text, (message, written)) in [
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
            if found != [error(message.clone(), &input, written)] {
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
            error(S157 { word: "component" }, input, "component"),
            error(
                S118 {
                    found: "public static tag InAStore(string a)",
                    fix: NoteId::MoveOutOfTheStore,
                },
                input,
                "public static tag InAStore(string a)",
            ),
            error(
                S020 {
                    expected: NoteId::AFunction,
                    found: NoteId::Quoted.with(["internal"]),
                    fix: NoteId::AddHere.with([NoteId::AFunction]),
                },
                input,
                "internal",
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
            S024 {
                text: line,
                fix: NoteId::PutInATagOrAString.with([line, line]),
            },
            &input,
            line,
        );
        assert_eq!(check(Entry::File, &input).diags, [expected], "{input:?}");
    }
}
