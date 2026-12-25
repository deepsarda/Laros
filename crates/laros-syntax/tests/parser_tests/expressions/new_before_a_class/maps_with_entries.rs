//! `new Dictionary<string, int> { ["a"] = 1 }`, as C# makes a map with its entries: "`{ "a": 1 }`. A
//! `["a"] = 1` in it is no error of its own" (Language specification → Lexical structure → Operators and
//! punctuation). C#'s older form has each entry in braces, `{ { "a", 1 } }`. It's one error at the `new`,
//! and the keys and the values stay in the tree, with the errors of their own.

use laros_diagnostics::{NoteId, messages::S006};
use laros_syntax::SyntaxKind;

use super::{Write, no_new, no_new_at};
use crate::around::{assert_none, differs};
use crate::{Entry, assert_parse, at, check, diag};

/// The entries in their braces, and the map in Laros. In a map, a name before a `:` is the value of a
/// variable ("`MapEntry = Expression ":" Expression`", Expressions → Literals), as it is in C#'s `[ ]`.
const ENTRIES: [(&str, &str); 15] = [
    ("{ [\"a\"] = 1 }", "{ \"a\": 1 }"),
    ("{ [\"a\"] = 1, }", "{ \"a\": 1 }"),
    ("{ [\"a\"] = 1, [\"b\"] = 2 }", "{ \"a\": 1, \"b\": 2 }"),
    ("{[\"a\"]=1,[\"b\"]=2}", "{ \"a\": 1,\"b\": 2 }"),
    ("{ [a] = 1, [b.c] = d }", "{ a: 1, b.c: d }"),
    ("{ [1] = \"a\" }", "{ 1: \"a\" }"),
    ("{ [f(a, b)] = g(c, d) }", "{ f(a, b): g(c, d) }"),
    ("{ [\"a\"] = [1, 2] }", "{ \"a\": [1, 2] }"),
    ("{ [\"a\"] = Todo { n: 1 } }", "{ \"a\": Todo { n: 1 } }"),
    ("{ { \"a\", 1 } }", "{ \"a\": 1 }"),
    ("{ { \"a\", 1 }, { \"b\", 2 } }", "{ \"a\": 1, \"b\": 2 }"),
    ("{ { \"a\", 1 }, { \"b\", 2 }, }", "{ \"a\": 1, \"b\": 2 }"),
    ("{ { a, f(b, c) } }", "{ a: f(b, c) }"),
    ("{ [\"a\"] = 1 }.length", "{ \"a\": 1 }.length"),
    ("{ { \"a\", 1 } }[\"a\"]", "{ \"a\": 1 }[\"a\"]"),
];

/// The maps of C# and Java, and Laros's own, with and without the `()`.
const CLASSES: [&str; 8] = [
    " Dictionary<string, int> ",
    " Dictionary<string, int>() ",
    " Dictionary<string, List<int>>(10) ",
    " Dictionary<string, int>",
    " Map<string, number> ",
    " Map<string, number>() ",
    " HashMap<String, Integer>() ",
    " SortedDictionary<string, int>() ",
];

const PLACES: [(Entry, &str); 18] = [
    (Entry::Body, "x = §\nz = 1\n"),
    (Entry::Body, "x = §; z = 1\n"),
    (Entry::Body, "Map<string, number> x = §\nz = 1\n"),
    (Entry::Body, "a.b = §\nz = 1\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "x = c ?? §\nz = 1\n"),
    (Entry::Body, "x = c == §\nz = 1\n"),
    (Entry::Body, "g(§, 1)\nz = 1\n"),
    (Entry::Body, "g(a: §)\nz = 1\n"),
    (Entry::Body, "x = [§, c]\nz = 1\n"),
    (Entry::Body, "x = Todo { sizes: §, n: 1 }\nz = 1\n"),
    (Entry::Body, "x = if (a) § else c\nz = 1\n"),
    // The block behind the `)` stays the header's.
    (Entry::Body, "for (string s of g(§)) { h(s) }\nz = 1\n"),
    (Entry::Body, "if (g(§)) { h() }\nz = 1\n"),
    (Entry::Body, "while (c == §) { h() }\nz = 1\n"),
    (Entry::Body, "match (a) {\n  A => §\n  B => c\n}\nz = 1\n"),
    (Entry::Content, "<A sizes=@{§} b=\"c\">d</A>\n"),
    (
        Entry::File,
        "Map<string, number> a = §\nrecord Below { string s }\n",
    ),
];

#[test]
fn a_map_with_its_entries_as_in_csharp_is_one_error_that_writes_it_out() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for class in CLASSES {
            for (entries, laros) in ENTRIES {
                wrong.extend(differs(
                    place,
                    &format!("new{class}{entries}"),
                    laros,
                    |start| no_new_at(start, Write(laros)),
                ));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * CLASSES.len() * ENTRIES.len());
}

/// `new() { ["a"] = 1 }` tells by its entries that it makes a map, whatever stands before it.
#[test]
fn a_new_with_no_class_and_such_entries_makes_a_map() {
    let mut wrong = Vec::new();
    let places = [
        "Map<string, number> m = §\nz = 1\n",
        "mut Map<string, number> m = §\nz = 1\n",
        "Map<string, number>? m = §\nz = 1\n",
        "x = §\nz = 1\n",
        "return §\n",
        "g(§, 1)\nz = 1\n",
    ];
    for text in places {
        for (entries, laros) in ENTRIES {
            for call in ["new() ", "new()"] {
                wrong.extend(differs(
                    (Entry::Body, text),
                    &format!("{call}{entries}"),
                    laros,
                    |start| no_new_at(start, Write(laros)),
                ));
            }
        }
    }
    assert_none(&wrong, places.len() * ENTRIES.len() * 2);
}

/// Where a map is declared, the entries may be written as Laros does. A name is the key's variable there,
/// and no field.
#[test]
fn a_new_with_no_class_and_a_maps_own_entries_makes_the_map_that_is_declared() {
    let mut wrong = Vec::new();
    let declared = [
        "Map<string, number> m",
        "mut Map<string, number> m",
        "Map<string, number>? m",
        "Dictionary<string, number> m",
    ];
    let entries = [
        "{ a: 1 }",
        "{ \"a\": 1 }",
        "{ a: 1, \"b\": c }",
        "{ a.b: 1 }",
    ];
    for declared in declared {
        for entries in entries {
            wrong.extend(differs(
                (Entry::Body, &format!("{declared} = §\nz = 1\n")),
                &format!("new() {entries}"),
                entries,
                |start| no_new_at(start, Write(entries)),
            ));
        }
    }
    assert_none(&wrong, declared.len() * entries.len());
}

/// The entries over lines, and one with a mistake of its own, are a `…` in the advice.
#[test]
fn the_trees_of_maps_with_their_entries() {
    let input = concat!(
        "Map<string, number> m = new Dictionary<string, int>\n",
        "{\n",
        "  [\"a\"] = 1,\n",
        "  [\"b\"] = 2,\n",
        "}\n",
        "x = new Dictionary<string, int>()\n",
        "{\n",
        "  { \"a\", 1 },\n",
        "  { \"b\", 2 },\n",
        "};\n",
        "x = new Dictionary<string, string> { ['a'] = \"b\" }\n",
        "x = new Dictionary<string, string> {\n",
        "  ['a'] = \"b\" }\n",
        "x = new Dictionary<string, Todo> { [\"a\"] = new Todo(\"b\") }\n",
        "x = new Dictionary<string, Todo> {\n",
        "  [\"a\"] = new Todo(\"b\") }\n",
        "x = new Dictionary<string, List<int>> { { \"a\", new List<int> { 1 } } }\n",
        "x = new Dictionary<string, List<int>> {\n",
        "  { \"a\", new List<int> { 1 } } }\n",
    );
    let quotes = diag(
        S006 {
            found: "'a'",
            words: NoteId::SingleQuotes,
            right: "\"a\"",
        },
        at(input, "'a'", 1),
        "'a'",
    )
    .safe("\"a\"");
    let checked = assert_parse(
        "new_maps_with_their_entries",
        Entry::Body,
        input,
        &[
            no_new(input, 0, Write("{ … }")),
            no_new(input, 1, Write("{ … }")),
            no_new(input, 2, Write("{ \"a\": \"b\" }")),
            no_new(input, 3, Write("{ \"a\": \"b\" }")),
            quotes,
            no_new(input, 4, Write("{ … }")),
            no_new(input, 6, Write("{ … }")),
            no_new(input, 7, super::Call("Todo(\"b\")")),
            no_new(input, 8, Write("{ … }")),
            no_new(input, 10, Write("{ … }")),
            no_new(input, 11, Write("[1]")),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::MAP_ENTRY), 10);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 0);
}

/// What the advice writes, and what looks most like C#'s entries: a map of maps, a list as a key, and a
/// comparison or a call of `new` before the braces of a block.
#[test]
fn maps_as_laros_writes_them_and_comparisons_before_a_block_have_no_error() {
    let input = concat!(
        "Map<string, number> m = { \"a\": 1, \"b\": 2 }\n",
        "Map<string, Map<string, number>> n = { \"a\": { \"b\": 1 }, c: m }\n",
        "Map<string, List<number>> l = { \"a\": [1, 2] }\n",
        "x = [[\"a\"], [\"b\"]]\n",
        "m[\"a\"] = 1\n",
        "if (a < b) { m[\"a\"] = 1 }\n",
        "while (new < b) { m[\"a\"] = 1 }\n",
        "if (Total < b && c > d) { m[\"a\"] = 1 }\n",
        "if (new(a) < b) { m[\"a\"] = 1 }\n",
        "for (string s of new()) { m[s] = 1 }\n",
        "x = new()\n",
        "[a, b].f()\n",
    );
    let checked = check(Entry::Body, input);
    assert_eq!(checked.diags, []);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 5);
    assert_eq!(checked.count(SyntaxKind::MAP_ENTRY), 6);
}
