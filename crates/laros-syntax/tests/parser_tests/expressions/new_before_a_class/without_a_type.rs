//! C#'s `new() { Title = "a" }` makes an object of the type that stands before its name. "`Todo { title:
//! "a" }`" is what to write for the same with its class (Language specification → Lexical structure →
//! Operators and punctuation), so the record's name comes from there. Where no type stands before it, the
//! advice has a `…` for it, as wherever one isn't told.

use laros_diagnostics::{Arg, NoteId, messages::S173};
use laros_syntax::SyntaxKind;

use super::{Write, assert_the_first_new_on_one_line, no_new, no_new_at};
use crate::around::{assert_none, differs};
use crate::expressions::names_that_stand_for_their_fields::no_colon;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// What stands behind the `new`, and the advice for it behind the record's name, which has a `…` for
/// fields on several lines.
const FIELDS: [(&str, &str); 7] = [
    ("() { title: \"b\" }", " { title: \"b\" }"),
    ("(){ title: \"b\", n: 1 }", " { title: \"b\", n: 1 }"),
    ("() {}", " {}"),
    ("()\n{\n  title: \"b\",\n}", " { … }"),
    ("() {\n  title: \"b\"\n}", " { … }"),
    ("() { title: \"b\" }.title", " { title: \"b\" }.title"),
    ("() { n: 1 }.f(1)[0]?.g", " { n: 1 }.f(1)[0]?.g"),
];

/// Asserts that each object without its class in each of `places` is one error, whose advice names `class`,
/// and that the tree around it is as with Laros's record there.
#[track_caller]
fn assert_one_error(places: &[(Entry, &str)], class: &str) {
    let mut wrong = Vec::new();
    for place in places {
        for (object, fields) in FIELDS {
            let advice = format!("{class}{fields}");
            let record = format!("Todo {}", object.trim_start_matches("()").trim_start());
            wrong.extend(differs(*place, &format!("new{object}"), &record, |start| {
                no_new_at(start, Write(&advice))
            }));
        }
    }
    assert_none(&wrong, places.len() * FIELDS.len());
}

#[test]
fn an_object_without_its_class_is_of_the_type_before_its_name() {
    assert_one_error(
        &[
            (Entry::Body, "Todo t = §\nz = 1\n"),
            (Entry::Body, "mut Todo t = §\nz = 1\n"),
            (Entry::Body, "Todo? t = §\nz = 1\n"),
            (Entry::Body, "a = 1; Todo t = §; z = 1\n"),
            (Entry::File, "Todo t = §\nrecord Below { string s }\n"),
            (
                Entry::File,
                "component C() {\n  mut Todo t = §\n  <p>a</p>\n}\nrecord Below { string s }\n",
            ),
        ],
        "Todo",
    );
    assert_one_error(&[(Entry::Body, "ui.Todo t = §\nz = 1\n")], "ui.Todo");
    assert_one_error(&[(Entry::Body, "Page<Todo> t = §\nz = 1\n")], "Page");
}

#[test]
fn an_object_without_its_class_where_no_type_stands_before_it_leaves_the_class_open() {
    assert_one_error(
        &[
            (Entry::Body, "x = §\nz = 1\n"),
            (Entry::Body, "a.b = §\nz = 1\n"),
            (Entry::Body, "return §\n"),
            (Entry::Body, "f(§, 1)\nz = 1\n"),
            (Entry::Body, "f(a: §)\nz = 1\n"),
            (Entry::Body, "x = [§, a]\nz = 1\n"),
            (Entry::Body, "x = User { owner: § }\nz = 1\n"),
            (Entry::Body, "x = a ?? §\nz = 1\n"),
            // What the line above ends with is no type of it.
            (Entry::Body, "Todo a = b\nx = §\nz = 1\n"),
            (Entry::Body, "y = Free\nx = §\nz = 1\n"),
            (Entry::Content, "<A todo=@{§} />\n"),
        ],
        "…",
    );
}

/// "Each `=` in it is an error of its own, whose fix is a `:`", and the field's name starts lowercase.
#[test]
fn the_trees_of_objects_without_their_class() {
    let input = concat!(
        "Todo t = new() { Title = \"b\" }\n",
        "Todo t = new() {\n",
        "  Title = \"b\" }\n",
        "mut Todo u = new()\n",
        "{\n",
        "  Done = true,\n",
        "}\n",
        "return new() { title: \"c\" }.title\n",
    );
    let no_equals = |field: &str, laros: &str, value: &str| -> Diag {
        let written = at(input, &format!("\n  {field} ="), 0);
        let written = written.start + "\n  ".len()..written.end;
        diag(
            S173::Field {
                fix: NoteId::WriteAColon.with([Arg::from(laros), Arg::from(value)]),
            },
            written.end - 1..written.end,
            "=",
        )
        .safe_over(written, &format!("{laros} :"))
    };
    let checked = assert_parse(
        "new_with_no_class",
        Entry::Body,
        input,
        &[
            no_new(input, 0, Write("Todo { … }")),
            no_new(input, 1, Write("Todo { … }")),
            no_equals("Title", "title", "\"b\""),
            no_new(input, 2, Write("Todo { … }")),
            no_equals("Done", "done", "true"),
            no_new(input, 3, Write("… { title: \"c\" }.title")),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 4);
}

/// Names alone in the braces may be fields as in TypeScript, or C#'s items, and nothing tells which: so the
/// words that tell what the fields need are one error, beside the one for the `new`.
#[test]
fn names_alone_where_nothing_tells_the_class_are_fields() {
    for text in ["f(§)\nz = 1\n", "x = §\nz = 1\n", "return §\n"] {
        let input = text.replace('§', "new() {\n  title, done }");
        let title = at(&input, "title", 0).start;
        let names = no_colon(title, "title", ",", "{ title: title, done: done }");
        let advice = Write("… { … }");
        assert_eq!(
            check(Entry::Body, &input).diags,
            [no_new(&input, 0, advice), names],
            "{input:?}"
        );
        assert_the_first_new_on_one_line(&input, &[advice]);
    }
}

/// "None of the words is a keyword, so a value or a function of yours may have the name." So `new()` calls
/// a function called `new`, and the braces of a header or of a statement below aren't its fields.
#[test]
fn a_call_of_a_function_called_new_has_no_error() {
    for (entry, input) in [
        (
            Entry::File,
            "function Todo new() { return a }\nTodo b = new()\nfunction void f() { new() }\n",
        ),
        (
            Entry::Body,
            "Todo t = new()\nt.title = \"b\"\nx = new().title\nmut Todo u = new(a, 1)\n",
        ),
        (
            Entry::Body,
            "if (new()) { a = 1 }\nwhile (new()) { a = 1 }\nfor (Todo t of new()) { g(t) }\n",
        ),
        (
            Entry::Body,
            "x = if (new()) { a } else { new() }\nx = match (new()) { A => new(); b => c }\n",
        ),
        (
            Entry::Body,
            "if (a == new())\n{\n  a = 1\n}\nx = new(() => { a = 1 })\nx = [new(), a]\n",
        ),
        (Entry::Body, "x = new()\n{}\nList<string> l = new()\n{}\n"),
        (
            Entry::Body,
            "x = Todo { title: new(), n: new().n }\nx = new(Todo { title: \"a\" })\nreturn new()\n",
        ),
        (
            Entry::Content,
            "<p>@{new()} new() \\{ a \\}</p>\n@if (new()) { <b>x</b> }\n",
        ),
    ] {
        let checked = check(entry, input);
        assert_eq!(checked.diags, [], "{input:?}");
        assert_eq!(checked.count(SyntaxKind::ERROR), 0, "{input:?}");
    }
}
