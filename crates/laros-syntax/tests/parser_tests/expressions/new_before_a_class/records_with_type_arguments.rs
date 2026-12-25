//! `new Page<int> { Value = 1 }`, as C# makes an object of a generic class: "`Page { value: 1 }`, since a
//! record is built by its name alone" (Language specification → Lexical structure → Operators and
//! punctuation). The type arguments go with the `new`'s one mistake, whatever language they're written in.

use laros_diagnostics::{Arg, NoteId, messages::S173};
use laros_syntax::SyntaxKind;

use super::{Write, assert_the_first_new_on_one_line, no_new, no_new_at};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// A class with its type arguments, and its name alone.
const CLASSES: [(&str, &str); 11] = [
    ("Page<number>", "Page"),
    ("Page<int>", "Page"),
    ("Page<bool>", "Page"),
    ("Page<int?>", "Page"),
    ("Page<int[]>", "Page"),
    ("Page<List<int>>", "Page"),
    ("Page<List<Todo>>", "Page"),
    ("Page<Dictionary<string, List<int>>>", "Page"),
    ("Pair<int, string>", "Pair"),
    ("Pair<Todo, Page<int>>", "Pair"),
    ("ui.Page<int>", "ui.Page"),
];

/// What stands behind them, and behind the name in Laros.
const FIELDS: [(&str, &str); 8] = [
    (" { value: 1 }", " { value: 1 }"),
    ("{ value: 1 }", " { value: 1 }"),
    ("() { value: 1 }", " { value: 1 }"),
    ("() { value: 1, n: a }", " { value: 1, n: a }"),
    (" {}", " {}"),
    ("() { }", " {}"),
    (" { value: 1 }.value", " { value: 1 }.value"),
    ("() { value: 1 }.f(1)[0]?.g", " { value: 1 }.f(1)[0]?.g"),
];

const PLACES: [(Entry, &str); 14] = [
    (Entry::Body, "x = §\nz = 1\n"),
    (Entry::Body, "x = §; z = 1\n"),
    (Entry::Body, "Page<number> x = §\nz = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "x = c ?? §\nz = 1\n"),
    (Entry::Body, "x = c == §\nz = 1\n"),
    (Entry::Body, "g(§, 1)\nz = 1\n"),
    (Entry::Body, "g(a: §)\nz = 1\n"),
    (Entry::Body, "x = [§, c]\nz = 1\n"),
    (Entry::Body, "x = if (a) § else c\nz = 1\n"),
    (Entry::Body, "if (g(§)) { h() }\nz = 1\n"),
    (Entry::Body, "x = () => §\nz = 1\n"),
    (Entry::Content, "<A page=@{§} b=\"c\">d</A>\n"),
    (
        Entry::File,
        "Page<number> a = §\nrecord Below { string s }\n",
    ),
];

#[test]
fn a_new_with_type_arguments_and_fields_is_one_error_that_writes_the_record_without_them() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (class, name) in CLASSES {
            for (written, fields) in FIELDS {
                let laros = format!("{name}{fields}");
                wrong.extend(differs(
                    place,
                    &format!("new {class}{written}"),
                    &laros,
                    |start| no_new_at(start, Write(&laros)),
                ));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * CLASSES.len() * FIELDS.len());
}

/// "Each `=` in it is an error of its own, whose fix is a `:`. The same with type arguments and without the
/// parentheses."
#[test]
fn the_trees_of_records_with_type_arguments_and_fields_as_in_csharp() {
    let pages = concat!(
        "x = new Page<int> {\n  Value = 1 }\n",
        "x = new Page<List<int>>() {\n  Value = [1] }.value\n",
    );
    let pair = concat!(
        "Pair<number, string> p = new Pair<int, string>\n",
        "{\n",
        "  First = 2,\n",
        "  Second = \"a\",\n",
        "};\n",
    );
    let input = &format!("{pages}{pair}");
    let advice = [Write("Page { … }"), Write("Page { … }.value")];
    let no_equals = |field: &str, laros: &str, value: &str, nth: usize| -> Diag {
        let written = at(input, &format!("{field} ="), nth);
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
        "new_records_with_type_arguments",
        Entry::Body,
        input,
        &[
            no_new(input, 0, advice[0]),
            no_equals("Value", "value", "1", 0),
            no_new(input, 1, advice[1]),
            no_equals("Value", "value", "[1]", 1),
            no_new(input, 2, Write("Pair { … }")),
            no_equals("First", "first", "2", 0),
            no_equals("Second", "second", "\"a\"", 0),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 3);
    assert_the_first_new_on_one_line(pages, &advice);
}

/// The record as the advice writes it, with its type arguments where the value is declared, and a
/// comparison of a capitalized name before a block.
#[test]
fn records_by_their_name_alone_and_comparisons_before_a_block_have_no_error() {
    let input = concat!(
        "Page<number> a = Page { value: 1 }\n",
        "Page<List<number>> b = Page { value: [1] }\n",
        "Pair<number, string> c = Pair { first: 1, second: \"a\" }\n",
        "x = f<number>(Page { value: 1 })\n",
        "if (Page < d) { value = 1 }\n",
        "if (Page < d && e > (f)) { value = 1 }\n",
        "x = if (new < d) { value: 1 } else { value: 2 }\n",
        "x = new < d\n",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 4);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 2);
}
