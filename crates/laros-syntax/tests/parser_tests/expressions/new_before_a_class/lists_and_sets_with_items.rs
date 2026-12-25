//! `new List<string> { "a", "b" }` and `new[] { 1, 2 }`, as C# and Java make a list or a set with its items.
//! `ArrayList<T>` is `List<T>` and `HashSet<T>` is `Set<T>` (Language specification → Declarations → Scope),
//! a list is written out, `["a", "b"]`, and a set made by its call, `Set("a", "b")` (Expressions →
//! Literals). It's one error at the `new`, and the items stay in the tree, with the errors of their own.

use laros_diagnostics::{NoteId, messages::S006};
use laros_syntax::SyntaxKind;

use super::{Call, Use, Write, no_new, no_new_at};
use crate::around::{assert_none, differs};
use crate::expressions::missing;
use crate::{Entry, assert_parse, at, check, diag};

/// What stands behind the `new`, and the same in Laros.
const LISTS: [(&str, &str); 24] = [
    ("List<string> { \"a\", \"b\" }", "[\"a\", \"b\"]"),
    ("List<string>() { \"a\", \"b\" }", "[\"a\", \"b\"]"),
    // How many items it has room for.
    ("List<string>(10) { \"a\" }", "[\"a\"]"),
    ("List<Todo>{ a, b }", "[a, b]"),
    ("List<Map<string, int>> { a }", "[a]"),
    ("ArrayList<String> { a }", "[a]"),
    ("ArrayList { a, b }", "[a, b]"),
    ("[] { 1, 2 }", "[1, 2]"),
    ("[]{ a }", "[a]"),
    (" [] { \"a\", b.c, f(1) }", "[\"a\", b.c, f(1)]"),
    ("string[] { \"a\" }", "[\"a\"]"),
    ("int[] { 1, 2 }", "[1, 2]"),
    ("Todo[] { a, b }", "[a, b]"),
    ("string?[] { \"a\", null }", "[\"a\", null]"),
    ("int[][] { { 1, 2 }, { 3 } }", "[[1, 2], [3]]"),
    ("[] { 1, 2, }", "[1, 2]"),
    ("HashSet<string> { \"a\", \"b\" }", "Set(\"a\", \"b\")"),
    ("HashSet<string>() { \"a\" }", "Set(\"a\")"),
    ("Set<string> { a, b.c }", "Set(a, b.c)"),
    // What goes on after it stays.
    ("[] { 1, 2 }.length", "[1, 2].length"),
    ("[] { 1, 2 }[0]", "[1, 2][0]"),
    (
        "List<int> { 1, 2 }.map((number n) => n + 1)",
        "[1, 2].map((number n) => n + 1)",
    ),
    ("HashSet<int> { 1 }.has(a)", "Set(1).has(a)"),
    (
        "[] { () => a, if (b) 1 else 2 }",
        "[() => a, if (b) 1 else 2]",
    ),
];

const PLACES: [(Entry, &str); 18] = [
    (Entry::Body, "x = §\nz = 1\n"),
    (Entry::Body, "x = §; z = 1\n"),
    (Entry::Body, "List<string> x = §\nz = 1\n"),
    (Entry::Body, "a.b = §\nz = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "x = c ?? §\nz = 1\n"),
    (Entry::Body, "x = c == §\nz = 1\n"),
    (Entry::Body, "g(§, 1)\nz = 1\n"),
    (Entry::Body, "g(a: §)\nz = 1\n"),
    (Entry::Body, "x = [§, c]\nz = 1\n"),
    (Entry::Body, "x = Todo { tags: §, n: 1 }\nz = 1\n"),
    (Entry::Body, "x = if (a) § else c\nz = 1\n"),
    // The block behind the `)` stays the header's.
    (Entry::Body, "for (string s of §) { g(s) }\nz = 1\n"),
    (Entry::Body, "if (g(§)) { h() }\nz = 1\n"),
    (Entry::Body, "while (c == §) { h() }\nz = 1\n"),
    (Entry::Body, "match (a) {\n  A => §\n  B => c\n}\nz = 1\n"),
    (Entry::Content, "<A tags=@{§} b=\"c\">d</A>\n"),
    (
        Entry::File,
        "List<string> a = §\nrecord Below { string s }\n",
    ),
];

#[test]
fn a_list_or_a_set_with_its_items_in_braces_is_one_error_that_writes_it_out() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (made, laros) in LISTS {
            wrong.extend(differs(
                place,
                &format!("new{}", behind_new(made)),
                laros,
                |start| no_new_at(start, Write(laros)),
            ));
        }
    }
    assert_none(&wrong, PLACES.len() * LISTS.len());
}

/// A class has a blank before it, and brackets may have none.
fn behind_new(made: &str) -> String {
    if made.starts_with(['[', ' ']) {
        made.to_owned()
    } else {
        format!(" {made}")
    }
}

/// `new() { "a" }` makes what's declared.
#[test]
fn a_new_with_no_class_and_items_makes_the_list_or_the_set_that_is_declared() {
    let mut wrong = Vec::new();
    let rows = [
        ("List<string> s", "[", "]"),
        ("mut List<string> s", "[", "]"),
        ("List<string>? s", "[", "]"),
        ("ArrayList<string> s", "[", "]"),
        ("Set<string> s", "Set(", ")"),
        ("HashSet<string> s", "Set(", ")"),
    ];
    for (declared, open, close) in rows {
        for items in ["\"a\", \"b\"", "a, b", "a", "f(1), 2"] {
            let laros = format!("{open}{items}{close}");
            let text = format!("{declared} = §\nz = 1\n");
            for braces in [format!("{{ {items} }}"), format!("\n{{\n  {items},\n}}")] {
                let written = format!(
                    "new(){}{braces}",
                    if braces.starts_with('\n') { "" } else { " " }
                );
                wrong.extend(differs((Entry::Body, &text), &written, &laros, |start| {
                    no_new_at(start, Write(&laros))
                }));
            }
        }
    }
    assert_none(&wrong, rows.len() * 8);
}

/// An empty list is `[]`, and a set with no items says what it holds.
#[test]
fn a_list_or_a_set_with_no_items_is_written_empty() {
    let rows = [
        ("List<string>()", "[]"),
        ("List<string>", "[]"),
        ("List<string>() { }", "[]"),
        ("List<string> {}", "[]"),
        ("ArrayList<>()", "[]"),
        ("ArrayList<String>(10)", "[]"),
        ("HashSet<string>()", "Set<string>()"),
        ("HashSet<int>()", "Set<number>()"),
        ("HashSet<string>(tags)", "Set.from(tags)"),
        ("HashSet<>(tags)", "Set.from(tags)"),
    ];
    let mut wrong = Vec::new();
    for text in [
        "List<string> x = §\nz = 1\n",
        "f(§, 1)\nz = 1\n",
        "while (g(§)) { h() }\n",
    ] {
        for (made, laros) in rows {
            wrong.extend(differs(
                (Entry::Body, text),
                &format!("new {made}"),
                laros,
                |start| no_new_at(start, Write(laros)),
            ));
        }
    }
    assert_none(&wrong, 3 * rows.len());
}

/// An array of a size has the words of `Array`'s row (API reference → 3.10 JavaScript globals and what
/// replaces them): there's nothing in it to write out. A call of a class that stands in a list is another
/// thing.
#[test]
fn an_array_of_a_size_gets_the_words_for_an_array() {
    let words = Use("`List.range` or `Set.from`, and `is` to test a type");
    for size in ["int[2]", "string[n]", "Todo[a.b + 1]"] {
        let input = format!("x = new {size}\ny = 1\n");
        assert_eq!(
            check(Entry::Body, &input).diags,
            [no_new(&input, 0, words)],
            "{input:?}"
        );
    }
    let input = "x = new handlers[0](1)\ny = 1\n";
    assert_eq!(
        check(Entry::Body, input).diags,
        [no_new(input, 0, Call("handlers[0](1)"))]
    );
}

/// An item with a mistake of its own is a `…` in the advice, and has its error where it stands.
#[test]
fn the_trees_of_lists_and_sets_with_their_items() {
    let input = concat!(
        "List<string> l = new List<string>\n",
        "{\n",
        "  \"a\",\n",
        "  'b',\n",
        "}\n",
        "x = new List<Todo>() { new Todo { title: \"a\" }, new Todo(\"b\") }\n",
        "x = new List<Todo>() {\n",
        "  new Todo { title: \"a\" },\n",
        "  new Todo(\"b\") }\n",
        "x = new int[][] { { 1, 2 }, { 3 } }\n",
        "for (string s of new HashSet<string> { \"a\" }) { g(s) }\n",
        "x = new List<string>(a) { \"b\" }\n",
    );
    let quotes = diag(
        S006 {
            found: "'b'",
            words: NoteId::SingleQuotes,
            right: "\"b\"",
        },
        at(input, "'b'", 0),
        "'b'",
    )
    .safe("\"b\"");
    let checked = assert_parse(
        "new_lists_and_sets_with_their_items",
        Entry::Body,
        input,
        &[
            no_new(input, 0, Write("[ … ]")),
            quotes,
            no_new(input, 1, Write("[ … ]")),
            no_new(input, 4, Write("[ … ]")),
            no_new(input, 5, Write("Todo { title: \"a\" }")),
            no_new(input, 6, Call("Todo(\"b\")")),
            no_new(input, 7, Write("[[1, 2], [3]]")),
            no_new(input, 8, Write("Set(\"a\")")),
            // The items of `a` come first.
            no_new(input, 9, Write("[ … ]")),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::LIST_EXPR), 7);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 1);
}

/// "One that your file declares or imports is yours."
#[test]
fn a_class_of_the_files_own_called_like_a_list_or_a_set_is_a_record() {
    let mut wrong = Vec::new();
    for class in ["List", "ArrayList", "Set", "HashSet"] {
        for own in [
            format!("record {class} {{ number a }}"),
            format!("import {{ {class} }} from \"./b\""),
            format!("import {{ B as {class} }} from \"./b\""),
        ] {
            let text = format!("{own}\nfunction void f() {{\n  x = §\n}}\n");
            for (written, fields) in [
                (" { a: 1 }", " { a: 1 }"),
                ("() { a: 1 }", " { a: 1 }"),
                (" {}", " {}"),
                ("() {}", " {}"),
            ] {
                let laros = format!("{class}{fields}");
                wrong.extend(differs(
                    (Entry::File, &text),
                    &format!("new {class}{written}"),
                    &laros,
                    |start| no_new_at(start, Write(&laros)),
                ));
            }
        }
    }
    assert_none(&wrong, 4 * 3 * 4);
}

/// The braces behind a list in a header with no `)` are the header's body. The missing `)` is told where the
/// list's own `)` stands on another line than the `new`.
#[test]
fn a_block_behind_a_list_in_a_header_left_open_holds_no_items() {
    for (header, laros) in [
        ("if (a == new List<string>()", "[]"),
        ("while (a == new List<string>()", "[]"),
        ("if (a == new HashSet<string>()", "Set<string>()"),
    ] {
        let over_lines = header.replace("()", "(\n)");
        for header in [header, &over_lines] {
            let input = format!("{header} {{ g() }}\nz = 1\n");
            let checked = check(Entry::Body, &input);
            let mut expected = vec![no_new(&input, 0, Write(laros))];
            if header.contains('\n') {
                expected.push(missing(header.len(), "`)`", "`{`"));
            }
            assert_eq!(checked.diags, expected, "{input:?}");
            assert_eq!(checked.count(SyntaxKind::BLOCK), 1, "{input:?}");
            assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 1, "{input:?}");
        }
    }
}

/// A list called `new` has items, and Laros's own lists and sets are written with no `new`.
#[test]
fn lists_and_sets_as_laros_writes_them_have_no_error() {
    let input = concat!(
        "x = new[0]\n",
        "x = new[a.b].f()\n",
        "if (new[0]) { a = 1 }\n",
        "for (string s of new[1]) { g(s) }\n",
        "List<string> l = [\"a\", \"b\"]\n",
        "Set<string> s = Set(\"a\", \"b\")\n",
        "x = Set<string>()\n",
        "x = Set.from(l)\n",
        "Map<string, List<number>> m = { \"a\": [1, 2], \"b\": [] }\n",
        "x = [[1, 2], [3]]\n",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::INDEX_EXPR), 4);
}
