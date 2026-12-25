//! `new Todo() { Title = "a" }`, as C# makes an object and sets its fields: "`Todo { title: "a" }`. Each
//! `=` in it is an error of its own, whose fix is a `:`" (Language specification → Lexical structure →
//! Operators and punctuation). The `()` is part of the one mistake at the `new`, and the braces are
//! fields wherever they aren't a block that something else has.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use super::{Advice, Call, Write, assert_the_first_new_on_one_line, no_new, no_new_at};
use crate::around::{assert_none, differs};
use crate::expressions::missing;
use crate::expressions::names_that_stand_for_their_fields::no_colon;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// An object as C# writes it behind its `new`, and as Laros writes it.
const OBJECTS: [(&str, &str); 13] = [
    ("Todo() { title: \"b\" }", "Todo { title: \"b\" }"),
    (
        "Todo() { title: \"b\", n: 1 }",
        "Todo { title: \"b\", n: 1 }",
    ),
    ("Todo(){ title: \"b\" }", "Todo { title: \"b\" }"),
    ("Todo( ) { title: \"b\" }", "Todo { title: \"b\" }"),
    ("Todo() {}", "Todo {}"),
    ("Todo() { }", "Todo {}"),
    ("ui.Todo() { title: \"b\" }", "ui.Todo { title: \"b\" }"),
    // With what goes on after it.
    (
        "Todo() { title: \"b\" }.title",
        "Todo { title: \"b\" }.title",
    ),
    (
        "Todo() { title: \"b\" }.f(1)[0].g",
        "Todo { title: \"b\" }.f(1)[0].g",
    ),
    ("Todo() { title: \"b\" }?.x", "Todo { title: \"b\" }?.x"),
    ("Todo() {}.f()", "Todo {}.f()"),
    (
        "Todo() { sizes: { \"a\": 1 } }",
        "Todo { sizes: { \"a\": 1 } }",
    ),
    ("Todo() { body: <p>@{a}</p> }", "Todo { body: <p>@{a}</p> }"),
];

const PLACES: [(Entry, &str); 19] = [
    (Entry::Body, "x = §\nz = 1\n"),
    (Entry::Body, "Todo x = §\nz = 1\n"),
    (Entry::Body, "x = §?\nz = 1\n"),
    (Entry::Body, "x = § ?? c\nz = 1\n"),
    (Entry::Body, "x = c ?? §\nz = 1\n"),
    (Entry::Body, "x = c == §\nz = 1\n"),
    (Entry::Body, "x = await §\nz = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "g(§, 1)\nz = 1\n"),
    (Entry::Body, "if (g(§, b)) { h() }\nz = 1\n"),
    (Entry::Body, "if (g(§) == b) { h() }\nz = 1\n"),
    (Entry::Body, "g(a: §)\nz = 1\n"),
    (Entry::Body, "x = [§, c]\nz = 1\n"),
    (Entry::Body, "x = if (a) § else c\nz = 1\n"),
    (Entry::Body, "x = () => §\nz = 1\n"),
    (Entry::Body, "if (x == §) { c() }\nz = 1\n"),
    (Entry::Body, "match (a) {\n  A => §\n  B => c\n}\nz = 1\n"),
    (Entry::Content, "<A todo=@{§} />\n"),
    (Entry::File, "Todo a = §\nrecord Below { string s }\n"),
];

/// Asserts that each of `objects` behind a `new` is the one error, and that the tree around it is as
/// with Laros's record there.
#[track_caller]
fn assert_one_error(objects: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (object, record) in objects {
            let written = format!("new {object}");
            wrong.extend(differs(place, &written, record, |start| {
                no_new_at(start, Write(record))
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * objects.len());
}

#[test]
fn a_new_with_empty_parentheses_and_fields_writes_the_record() {
    assert_one_error(&OBJECTS);
}

/// The value of `field` in C#'s fields, one error at its `=`, whose fix writes `right`. The name of a
/// field starts uppercase there and lowercase in Laros, `Todo { title: "a" }`, so the fix writes that too.
fn no_equals(input: &str, (field, laros): (&str, &str), nth: usize, right: &str) -> Diag {
    let name = at(input, &format!("{field} = "), nth).start;
    let equals = name + field.len() + 1;
    let error = diag(
        Code::S173,
        equals..equals + 1,
        "=",
        "a field takes `:`, not `=`",
        &format!("Write {laros}: {right}."),
    );
    if laros == field {
        error.safe(":")
    } else {
        error.safe_over(name..equals + 1, &format!("{laros} :"))
    }
}

const TITLE: (&str, &str) = ("Title", "title");
const DONE: (&str, &str) = ("Done", "done");

/// The fields hold mistakes, so in the advice of the `new` they're a `…`, and each has its own, which
/// shows on a line below the `new`.
#[test]
fn each_equals_sign_in_the_fields_is_an_error_whose_edit_is_a_colon() {
    let input = concat!(
        "Todo t = new Todo() {\n  Title = \"b\",\n  Done = true }\n",
        "x = new Todo {\n  Title = \"c\", n: 1 }.n\n",
        "f(new ui.Todo() {\n  Tags = [1, 2] }, 1)\n",
        "z = 1\n",
    );
    let advice = [
        Write("Todo { … }"),
        Write("Todo { … }.n"),
        Write("ui.Todo { … }"),
    ];
    let checked = assert_parse(
        "new_with_fields_as_in_csharp",
        Entry::Body,
        input,
        &[
            no_new(input, 0, advice[0]),
            no_equals(input, TITLE, 0, "\"b\""),
            no_equals(input, DONE, 0, "true"),
            no_new(input, 1, advice[1]),
            no_equals(input, TITLE, 1, "\"c\""),
            no_new(input, 2, advice[2]),
            no_equals(input, ("Tags", "tags"), 0, "[1, 2]"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 3);
    assert_the_first_new_on_one_line(input, &advice);
}

/// "A name that starts with several capitals becomes camel case: `MAX_SIZE` is `maxSize`, and `URLBase` is
/// `urlBase`" (Language specification → Lexical structure → Names, rule 7).
#[test]
fn a_fields_name_as_in_csharp_is_written_in_camel_case_with_its_colon() {
    let fields = [
        TITLE,
        ("DueDate", "dueDate"),
        ("URLBase", "urlBase"),
        ("ID", "id"),
        ("MAX_SIZE", "maxSize"),
        ("title", "title"),
        ("dueDate", "dueDate"),
    ];
    for (field, laros) in fields {
        for text in [
            "x = new Todo() {\n  § = 1 }\n",
            "x = new Todo { a: 2,\n  § = 1 }.f()\n",
        ] {
            let input = text.replace('§', field);
            let behind = if text.contains(".f()") { ".f()" } else { "" };
            let advice = format!("Todo {{ … }}{behind}");
            assert_eq!(
                check(Entry::Body, &input).diags,
                [
                    no_new(&input, 0, Write(&advice)),
                    no_equals(&input, (field, laros), 0, "1"),
                ],
                "{input:?}"
            );
            assert_the_first_new_on_one_line(&input, &[Write(&advice)]);
        }
    }
}

/// "Two kinds of name keep the spelling they come with: a name from a package" is one (Lexical structure →
/// Names, rule 7), and with a `:` nothing tells that the capital is C#'s.
#[test]
fn a_fields_name_with_a_colon_stays_as_it_is() {
    let input = "x = new Todo() { Title: \"b\", MAX_SIZE: 1 }\n";
    let written = Write("Todo { Title: \"b\", MAX_SIZE: 1 }");
    assert_eq!(check(Entry::Body, input).diags, [no_new(input, 0, written)]);
}

/// C# puts the `{` on a line of its own. After a `new` it's still the object's.
#[test]
fn fields_on_the_lines_below_a_new_are_the_objects() {
    let input = concat!(
        "Todo t = new Todo()\n",
        "{\n",
        "  Title = \"b\",\n",
        "  done: true,\n",
        "}\n",
        "x = new Todo\n",
        "{\n",
        "  title: \"b\"\n",
        "};\n",
        "f(new Todo()\n",
        "{\n",
        "  title: \"b\"\n",
        "}, 2)\n",
        "return new Todo()\n",
        "{\n",
        "  Done = true\n",
        "}\n",
    );
    let checked = assert_parse(
        "new_with_fields_on_the_lines_below",
        Entry::Body,
        input,
        &[
            no_new(input, 0, Write("Todo { … }")),
            no_equals(input, TITLE, 0, "\"b\""),
            no_new(input, 1, Write("Todo { … }")),
            no_new(input, 2, Write("Todo { … }")),
            no_new(input, 3, Write("Todo { … }")),
            no_equals(input, DONE, 0, "true"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 4);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 0);
}

/// "A record literal names the type and sets fields by name" (Types → Records), so what the `( … )` gives
/// has to go into the braces too.
#[test]
fn arguments_before_the_fields_are_told_to_go_into_them_by_name() {
    let rows = [
        ("Todo(\"a\") { done: true }", "Todo { done: true }", "\"a\""),
        (
            "Todo(1, b.c) { done: true }.x",
            "Todo { done: true }.x",
            "1, b.c",
        ),
        ("Todo(f(1)) {}", "Todo {}", "f(1)"),
        ("Todo( 1 ) { n: 2 }", "Todo { n: 2 }", "1"),
    ];
    let mut wrong = Vec::new();
    for place in PLACES {
        for (object, record, args) in rows {
            let written = format!("new {object}");
            wrong.extend(differs(place, &written, record, |start| {
                diag(
                    Code::S149,
                    start..start + 3,
                    "new",
                    "Laros has no `new`",
                    &format!(
                        "Write `{record}` instead, with the fields for `{args}` in it too, by their names."
                    ),
                )
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * rows.len());
}

/// "A record is built by its name alone" (Types → Generics, rule 5), so they're part of what's wrong there.
#[test]
fn type_arguments_before_the_fields_are_part_of_the_one_mistake_at_the_new() {
    let input = "x = new Pair<number>() { left: 1 }\ny = 1\n";
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, [no_new(input, 0, Write("Pair { left: 1 }"))]);
}

/// What stands behind the `new …()` here is the block, the arms or the value that a header has, or a
/// statement of its own: so the class is called.
#[test]
fn braces_that_belong_to_something_else_are_no_fields() {
    let headers = [
        ("if (x == §) { a = 1 }\nz = 1\n", "Todo()"),
        ("if (§)\n{\n  a = 1\n}\nz = 1\n", "Todo()"),
        ("while (§) { a = 1 }\nz = 1\n", "Todo()"),
        ("for (Todo t of §) { a = 1 }\nz = 1\n", "Todos()"),
        ("for (Todo t of §)\n{\n  a = 1\n}\nz = 1\n", "Todos()"),
        ("x = match (§) { a => 1 }\nz = 1\n", "Todo()"),
        ("x = match (§)\n{\n  a => 1\n}\nz = 1\n", "Todo()"),
        ("x = if (§) { a: 1 } else { a: 2 }\nz = 1\n", "Todo()"),
        ("x = [§]\n[1].f()\nz = 1\n", "Todo(1)"),
        ("x = §\n{}\n", "Todo()"),
    ];
    let mut wrong = Vec::new();
    for (text, class) in headers {
        let written = format!("new {class}");
        wrong.extend(differs((Entry::Body, text), &written, class, |start| {
            no_new_at(start, Call(class))
        }));
    }
    assert_none(&wrong, headers.len());
}

/// Python's loop lacks its parentheses, and its block stays a block.
#[test]
fn the_block_of_a_loop_without_parentheses_is_no_fields() {
    let input = "for t in new Todos() { a = 1 }\nz = 1\n";
    let header = "for t in new Todos()";
    let expected = diag(
        Code::S159,
        at(input, header, 0),
        header,
        &format!("Laros has no `{header}`"),
        "Write `for (string t of …) { … }` instead.",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, [expected]);
    assert_eq!(checked.count(SyntaxKind::FOR_STMT), 1);
    assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 0);
}

/// A field's name that's a keyword, and JavaScript's names that stand for their fields, are errors that
/// a record has without the `new` too. They're fields all the same.
#[test]
fn fields_with_a_mistake_of_their_own_are_the_objects() {
    let input = "x = new Todo() {\n  if: 1, a: 2 }\ny = new Todo() {\n  title, done }\n";
    let keyword = diag(
        Code::S095,
        at(input, "if", 0),
        "if",
        "`if` is a keyword of the language, so it can't be a name",
        "Choose another name.",
    );
    let title = at(input, "title", 0).start;
    let names = no_colon(title, "title", ",", "{ title: title, done: done }");
    let advice = [Write("Todo { … }"); 2];
    let checked = check(Entry::Body, input);
    assert_eq!(
        checked.diags,
        [
            no_new(input, 0, advice[0]),
            keyword,
            no_new(input, 1, advice[1]),
            names,
        ]
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 2);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 0);
    assert_the_first_new_on_one_line(input, &advice);
}

/// The `)` that lacks is the header's error, and its block stays a block. It shows where the `new` stands
/// on another line than the object's own `)`.
#[test]
fn the_block_of_a_header_left_open_behind_a_new_is_no_fields() {
    let on_one_line = "if (x == new Todo() { a = 1 }\nz = 1\n";
    let over_lines = "if (x == new Todo(\n  1) { a = 1 }\nz = 1\n";
    let no_paren = missing(at(over_lines, "1)", 0).end, "`)`", "`{`");
    for (input, expected) in [
        (on_one_line, vec![no_new(on_one_line, 0, Call("Todo()"))]),
        (
            over_lines,
            vec![no_new(over_lines, 0, Call("Todo( 1)")), no_paren],
        ),
    ] {
        let checked = check(Entry::Body, input);
        assert_eq!(checked.diags, expected, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::IF_STMT), 1, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::RECORD_EXPR), 0, "{input:?}");
    }
}

/// A record that the file itself declares is written out the same way, whatever C# has between its
/// name and its fields.
#[test]
fn a_record_of_the_file_is_written_with_the_fields_that_stand_there() {
    let input = concat!(
        "record Todo { string title, boolean done }\n",
        "function void g() {\n",
        "  x = new Todo() { title: \"b\" }.title\n",
        "  x = new Todo { title: \"b\" }\n",
        "  x = new Todo()\n",
        "}\n",
    );
    let fields: [Advice<'_>; 3] = [
        Write("Todo { title: \"b\" }.title"),
        Write("Todo { title: \"b\" }"),
        Write("Todo { … }"),
    ];
    let expected: Vec<Diag> = (0..)
        .zip(fields)
        .map(|(n, fix)| no_new(input, n, fix))
        .collect();
    assert_eq!(check(Entry::File, input).diags, expected);
}
