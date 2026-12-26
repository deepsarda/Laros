//! `record Point(number x, number y)`, a record with its fields in parentheses, as in Java, C# and
//! Kotlin. "`RecordDecl = "record" type_identifier [ TypeParams ] "{" Fields(FieldDecl) "}"`", and a
//! `FieldDecl` is a type and a name (Language specification → Types → Records). So it's one error
//! over the parentheses, however each field in them is written. The fields and the declarations around the
//! record stay in the tree.

use laros_diagnostics::messages::S194;
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_errors, at, check, diag};

/// Texts with `§` for the declaration.
const PLACES: [&str; 6] = [
    "§\nnumber n = 1\n",
    "number n = 1\n§\nrecord Below { string s }\n",
    "import { a } from \"./a\"\n\n§\n\nfunction void f() { g() }\n",
    "export §\nnumber n = 1\n",
    "§\n<!-- a note -->\nunion Below = A | B\n",
    "record Above { string s }\n§",
];

/// A record's name, its fields in parentheses, and what Laros has for those.
#[rustfmt::skip]
const RECORDS: [(&str, &str, &str); 20] = [
    ("Point", "(number x, number y)", "{ number x; number y }"),
    ("Point", "(x: number, y: number)", "{ number x; number y }"),
    ("Point", "(x: number)", "{ number x }"),
    ("Point", "(number x)", "{ number x }"),
    ("Point", "(number x, y: number)", "{ number x; number y }"),
    ("Point", "(number x, number y,)", "{ number x; number y }"),
    ("Point", "(\n  number x,\n  number y\n)", "{ number x; number y }"),
    ("Point", "(\n  x: number,\n  y: number,\n)", "{ number x; number y }"),
    ("Point", "(int x, int y)", "{ number x; number y }"),
    ("Point", "(val x: Int, val y: Int)", "{ number x; number y }"),
    ("User", "(String name, int age)", "{ string name; number age }"),
    ("User", "(string name, string? email, List<Todo> todos)", "{ string name; string? email; List<Todo> todos }"),
    ("User", "(name: string | null, tags: string[])", "{ string? name; List<string> tags }"),
    ("User", "(Map<string, number> ages, db.Row row)", "{ Map<string, number> ages; db.Row row }"),
    ("User", "(string name, number age = 0)", "{ string name; number age = 0 }"),
    ("User", "(string name = \"a, b\", number age = 18)", "{ string name = \"a, b\"; number age = 18 }"),
    ("User", "(name: string = \"a\", age = 0)", "{ string name = \"a\"; number age = 0 }"),
    ("Box<T>", "(T value)", "{ T value }"),
    ("Pair<A, B>", "(A first, B second)", "{ A first; B second }"),
    ("Empty", "()", "{ }"),
];

/// The error over `fields`, the parentheses, which start at `start`.
fn no_parameters(start: usize, fields: &str) -> Diag {
    let at = start..start + fields.len();
    diag(S194::BracesAroundFields {}, at, fields)
}

/// The names of the fields of every record in the tree.
fn field_names(root: &SyntaxNode) -> Vec<String> {
    root.descendants()
        .filter(|node| node.kind() == SyntaxKind::FIELD_DECL)
        .flat_map(|field| field.children())
        .filter(|child| child.kind() == SyntaxKind::NAME_DEF)
        .map(|name| name.text().to_string())
        .collect()
}

#[test]
fn a_record_with_its_fields_in_parentheses_is_one_error_over_them() {
    let mut wrong = Vec::new();
    for text in PLACES {
        for (name, fields, braces) in RECORDS {
            let written = format!("record {name}{fields}");
            let right = format!("record {name} {braces}");
            wrong.extend(differs((Entry::File, text), &written, &right, |start| {
                no_parameters(start + "record ".len() + name.len(), fields)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * RECORDS.len());
}

/// So that nothing else is said of `point.x` than of any other field.
#[test]
fn the_fields_in_parentheses_are_the_records_fields_in_the_tree() {
    for (name, fields, braces) in RECORDS {
        let names = |record: String| field_names(&check(Entry::File, &record).root());
        assert_eq!(
            names(format!("record {name}{fields}\n")),
            names(format!("record {name} {braces}\n")),
            "{name}{fields}"
        );
    }
}

/// What a record is made from in those languages is part of the same mistake.
#[test]
fn a_type_that_a_record_with_parameters_extends_is_part_of_its_one_error() {
    let mut wrong = Vec::new();
    let behind = [" : Base(x)", " extends Base(x)", " implements Shape"];
    for text in PLACES {
        for (name, fields, braces) in &RECORDS[..4] {
            for types in behind {
                let written = format!("record {name}{fields}{types}");
                let right = format!("record {name} {braces}");
                wrong.extend(differs((Entry::File, text), &written, &right, |start| {
                    no_parameters(start + "record ".len() + name.len(), fields)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * 4 * behind.len());
}

#[test]
fn records_with_parameters_keep_the_declarations_around_them() {
    let input = concat!(
        "record Point(number x, number y)\n",
        "record Size(width: number) : Base(width)\n",
        "export record Pair<A, B>(A first, B second)\n",
        "record Fine { string s }\n",
        "function void f() { g() }\n",
    );
    let error = |fields: &str| no_parameters(at(input, fields, 0).start, fields);
    let checked = assert_errors(
        Entry::File,
        input,
        &[
            error("(number x, number y)"),
            error("(width: number)"),
            error("(A first, B second)"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 4);
    assert_eq!(checked.count(SyntaxKind::FIELD_DECL), 6);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1);
}
