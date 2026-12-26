//! `let a: string` with no value is about the `let`: its row says how a variable is made. In a component's or a
//! page's body, where a line of words is text for the page, a line with a type behind the name isn't any
//! (Compiler → 10. The front end → The parser → Where the grammar alone can't choose).

use laros_diagnostics::words;

use crate::around::{assert_none, differs};
use crate::recovery::text_in_code;
use crate::{Entry, check, of_word};

const TYPES: [&str; 5] = [
    "string",
    "Array<Todo[]>",
    "Todo | undefined",
    "HTMLElement | null",
    "Page<Todo>",
];

/// Where a value is declared.
const PLACES: [(Entry, &str); 8] = [
    (Entry::File, "§\nrecord R { string s }\n"),
    (Entry::File, "store S {\n  §\n  mut number n = 1\n}\n"),
    (Entry::File, "component A() {\n  §\n  <p>@{a}</p>\n}\n"),
    (Entry::File, "component A() {\n  §;\n  <p>@{a}</p>\n}\n"),
    (
        Entry::File,
        "page Home() {\n  <p>a</p>\n  §\n  <p>b</p>\n}\n",
    ),
    (
        Entry::File,
        "component A(boolean z) {\n  if (z) {\n    §\n    <p>a</p>\n  }\n}\n",
    ),
    (Entry::Body, "§\ny = 2\n"),
    (Entry::Body, "f(() => {\n  g()\n  §\n})\n"),
];

#[test]
fn a_declaration_with_a_type_and_no_value_is_one_error_at_its_word() {
    let mut wrong = Vec::new();
    let words = ["let", "const", "var"];
    for place in PLACES {
        for word in words {
            for ty in TYPES {
                let written = format!("{word} a: {ty}");
                wrong.extend(differs(place, &written, "number a = 1", |start| {
                    of_word(word, words::Place::Statement, start..start + word.len())
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * words.len() * TYPES.len());
}

/// In a component's body a line of words is text, whatever its first word is.
#[test]
fn words_after_let_with_no_type_are_text_in_the_wrong_place() {
    for line in [
        "let us begin",
        "let it be",
        "let us: begin",
        "let a: string and b",
    ] {
        let input = format!("component A() {{\n  {line}\n  <p>a</p>\n}}\n");
        assert_eq!(
            check(Entry::File, &input).diags,
            [text_in_code(&input, line)]
        );
    }
}
