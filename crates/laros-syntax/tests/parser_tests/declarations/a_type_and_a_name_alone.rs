//! "A declaration that stops after its name gets this message from the parser": it has no starting
//! value, and "the value it shows is the type's empty one: `""`, `0`, `false`, `[]` for a list,
//! `Set()` for a set, `{}` for a map, and `null` for a nullable type. No other type has one"
//! (Language specification → Declarations → Values). A line of a component's, a page's or a
//! layout's body that is a type and a name is one too, while words like `Hello there` are "text in
//! the wrong place" (Language specification → Markup → Text, rule 2).

use laros_diagnostics::Code;

use super::several_declarations_in_one::names_declared;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// Bodies that show markup, with `§` for a line of their own, and a function's, which reads the
/// line the same.
const BODIES: [&str; 11] = [
    "component A() {\n  §\n  <p>@{a}</p>\n}\n",
    "component A() {\n  §;\n  <p>@{a}</p>\n}\n",
    "component A() {\n  <p>x</p>\n  §\n}\n",
    "component A() { § }\n",
    "page Home() {\n  <p>x</p>\n  §\n  <p>@{a}</p>\n}\n",
    "layout Main(Markup children) {\n  §\n  <main>@{children}</main>\n}\n",
    "component A(boolean z) {\n  if (z) {\n    §\n    <p>x</p>\n  } else {\n    <p>y</p>\n  }\n}\n",
    "component A(List<Row> l) {\n  for (Row r of l; key r.id) {\n    §\n    <p>x</p>\n  }\n}\n",
    "component A(Status s) {\n  match (s) {\n    Open => {\n      §\n      <p>x</p>\n    }\n    _ => <p>y</p>\n  }\n}\n",
    "component A(Status s) {\n  <div>@match (s) { Open => { §; <p>x</p> }; _ => <p>y</p> }</div>\n}\n",
    "function void f() {\n  §\n  g()\n}\n",
];

/// The error at `a`, which starts at `at`, in a declaration that `like` writes with a value.
fn no_value_like(at: usize, like: &str) -> Diag {
    let fix = format!("Give it one, like {like}.");
    diag(
        Code::S032,
        at..at + 1,
        "a",
        "`a` has no starting value",
        &fix,
    )
}

/// The same for a type that has no empty value.
fn no_value(at: usize) -> Diag {
    diag(
        Code::S085,
        at..at + 1,
        "a",
        "`a` has no starting value",
        "Give it one: write `= value` after `a`.",
    )
}

/// The error over the whole of `line`.
fn text(input: &str, line: &str) -> Diag {
    diag(
        Code::S024,
        at(input, line, 0),
        line,
        &format!("`{line}` is text in the wrong place: a body's top level is code"),
        &format!("Put it inside a tag, like <p>{line}</p>, or write it as a string: \"{line}\"."),
    )
}

#[test]
fn a_type_and_a_name_alone_is_one_error_that_writes_the_types_empty_value() {
    let types = [
        ("number", "number a = 0"),
        ("string", "string a = \"\""),
        ("boolean", "boolean a = false"),
        ("number?", "number? a = null"),
        ("string?", "string? a = null"),
        ("boolean?", "boolean? a = null"),
        ("List<string>", "List<string> a = []"),
        ("Set<string>", "Set<string> a = Set()"),
        ("Map<string, number>", "Map<string, number> a = {}"),
        // The advice has the type's name in Laros already, so that's no error of its own.
        ("int", "number a = 0"),
        ("float", "number a = 0"),
        ("bool", "boolean a = false"),
        ("int?", "number? a = null"),
        ("bool?", "boolean? a = null"),
    ];
    let mut wrong = Vec::new();
    for body in BODIES {
        for kept in ["", "mut "] {
            for (ty, like) in types {
                let written = format!("{kept}{ty} a");
                let place = (Entry::File, body);
                let right = format!("{kept}number a = 1");
                wrong.extend(differs(place, &written, &right, |start| {
                    no_value_like(start + written.len() - 1, &format!("{kept}{like}"))
                }));
                assert_eq!(names_declared(place, &written), ["a"], "{body:?}");
            }
        }
    }
    assert_none(&wrong, 2 * BODIES.len() * types.len());
}

/// What the advice writes is a declaration, whatever stands around it.
#[test]
fn a_declaration_with_its_types_empty_value_is_valid_in_every_body() {
    for body in BODIES {
        for right in [
            "number a = 0",
            "string a = \"\"",
            "boolean a = false",
            "number? a = null",
            "List<string> a = []",
            "Set<string> a = Set()",
            "Map<string, number> a = {}",
        ] {
            let input = body.replace('§', right);
            assert_eq!(check(Entry::File, &input).diags, [], "{input:?}");
        }
    }
}

/// A name that the file declares or imports as a type is one, wherever in the file that is.
#[test]
fn a_type_of_yours_and_a_name_alone_is_the_error_it_is_in_a_function() {
    let types = [
        ("", "record Todo { string s }\n"),
        ("record Todo { string s }\n", ""),
        ("", "union Todo = Open | Done\n"),
        ("import { Todo } from \"./todos\"\n", ""),
    ];
    let mut wrong = Vec::new();
    for body in BODIES {
        for (above, below) in types {
            let file = format!("{above}{body}{below}");
            let place = (Entry::File, file.as_str());
            wrong.extend(differs(place, "Todo a", "Todo a = v()", |start| {
                no_value(start + "Todo ".len())
            }));
            wrong.extend(differs(place, "Todo? a", "Todo? a = v()", |start| {
                no_value_like(start + "Todo? ".len(), "Todo? a = null")
            }));
            assert_eq!(names_declared(place, "Todo a"), ["a"], "{file:?}");
        }
    }
    assert_none(&wrong, 2 * BODIES.len() * types.len());
}

/// "Words typed there … are reported as text in the wrong place, once for the whole line." A word
/// that is no type of the file starts a sentence, and so does a type with more than a name after it.
/// A `<p>` can't stand in another, so a line that has one goes in a `<div>`.
#[test]
fn a_line_that_is_more_or_less_than_a_type_and_a_name_is_text_in_the_wrong_place() {
    let bodies = [
        "component A() {\n  §\n  <p>x</p>\n}\nrecord Todo { string s }\n",
        "page Home() {\n  <p>x</p>\n  §\n}\nrecord Todo { string s }\n",
        "component A(boolean z) {\n  if (z) {\n    §\n    <p>x</p>\n  }\n}\nrecord Todo { string s }\n",
        "component A(Status s) {\n  match (s) {\n    Open => {\n      §\n      <p>x</p>\n    }\n    _ => <p>y</p>\n  }\n}\nrecord Todo { string s }\n",
    ];
    for body in bodies {
        for line in [
            "Hello there",
            "any time",
            "local news",
            "Other a",
            "int a b",
            "int a.",
        ] {
            let input = body.replace('§', line);
            let expected = [text(&input, line)];
            assert_eq!(check(Entry::File, &input).diags, expected, "{input:?}");
        }
        let line = "int c <p>x</p>";
        let input = body.replace('§', line);
        let in_a_tag = Diag {
            fix: format!("Put it inside a tag, like <div>{line}</div>."),
            ..text(&input, line)
        };
        assert_eq!(check(Entry::File, &input).diags, [in_a_tag], "{input:?}");
    }
}

#[test]
fn the_tree_of_types_and_names_alone_beside_text_and_markup() {
    let input = concat!(
        "component A(boolean z) {\n",
        "  int a\n",
        "  Todo? b;\n",
        "  Hello there\n",
        "  if (z) {\n",
        "    Todo c\n",
        "    <p>@{a}</p>\n",
        "  }\n",
        "}\n",
        "record Todo { string s }\n",
    );
    let named = |written: &str, code, fix: &str| {
        let end = at(input, written, 0).end;
        let name = &written[written.len() - 1..];
        let message = format!("`{name}` has no starting value");
        diag(code, end - 1..end, name, &message, fix)
    };
    assert_parse(
        "types_and_names_alone_in_a_body",
        Entry::File,
        input,
        &[
            named("int a", Code::S032, "Give it one, like number a = 0."),
            named("Todo? b", Code::S032, "Give it one, like Todo? b = null."),
            text(input, "Hello there"),
            named(
                "Todo c",
                Code::S085,
                "Give it one: write `= value` after `c`.",
            ),
        ],
    );
}
