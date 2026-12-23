//! "A `let`, `const` or `var` with no value gets one in its advice, since what the advice writes has
//! to compile: `let a: string` is `mut string a = ""`, `let a: string[]` is `mut List<string> a =
//! []`, and `const a: number` is `number a = 0`. It's the empty value above, and `…` where the type
//! has none: `let user: User` is `mut User user = …`" (Language specification → Declarations →
//! Scope).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, at, check, diag};

/// The type that's written, and the declaration of `a` in Laros.
const TYPES: [(&str, &str); 14] = [
    ("string", "string a = \"\""),
    ("number", "number a = 0"),
    ("boolean", "boolean a = false"),
    ("string[]", "List<string> a = []"),
    ("Array<Todo>", "List<Todo> a = []"),
    ("Array<Todo[]>", "List<List<Todo>> a = []"),
    ("(string | null)[]", "List<string?> a = []"),
    ("string | null", "string? a = null"),
    ("Todo | undefined", "Todo? a = null"),
    ("HTMLElement | null", "dom.HTMLElement? a = null"),
    ("int", "number a = 0"),
    ("String", "string a = \"\""),
    ("User", "User a = …"),
    ("Page<Todo>", "Page<Todo> a = …"),
];

/// Where a value is declared, and whether one that changes is a `mut` there. The bodies of a
/// component and a page read text too, and a line with a type isn't any.
const PLACES: [(Entry, &str, bool); 8] = [
    (Entry::File, "§\nrecord R { string s }\n", false),
    (Entry::File, "store S {\n  §\n  mut number n = 1\n}\n", true),
    (
        Entry::File,
        "component A() {\n  §\n  <p>@{a}</p>\n}\n",
        true,
    ),
    (
        Entry::File,
        "component A() {\n  §;\n  <p>@{a}</p>\n}\n",
        true,
    ),
    (
        Entry::File,
        "page Home() {\n  <p>a</p>\n  §\n  <p>b</p>\n}\n",
        true,
    ),
    (
        Entry::File,
        "component A(boolean z) {\n  if (z) {\n    §\n    <p>a</p>\n  }\n}\n",
        true,
    ),
    (Entry::Body, "§\ny = 2\n", true),
    (Entry::Body, "f(() => {\n  g()\n  §\n})\n", true),
];

fn no_word(start: usize, word: &str, like: &str) -> Diag {
    diag(
        Code::S156,
        start..start + word.len(),
        word,
        &format!("Laros has no `{word}`"),
        &format!("Write a type, like {like}."),
    )
}

#[test]
fn a_declaration_with_a_type_and_no_value_is_one_error_that_writes_an_empty_value() {
    let mut wrong = Vec::new();
    let words = ["let", "const", "var"];
    for (entry, text, may_change) in PLACES {
        for word in words {
            let kept = if may_change && word != "const" {
                "mut "
            } else {
                ""
            };
            for (ty, laros) in TYPES {
                let written = format!("{word} a: {ty}");
                wrong.extend(differs((entry, text), &written, "number a = 1", |start| {
                    no_word(start, word, &format!("{kept}{laros}"))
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
            [diag(
                Code::S024,
                at(&input, line, 0),
                line,
                &format!("`{line}` is text in the wrong place: a body's top level is code"),
                &format!(
                    "Put it inside a tag, like <p>{line}</p>, or write it as a string: \"{line}\"."
                ),
            )]
        );
    }
}
