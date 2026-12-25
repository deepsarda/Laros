//! `record Point(number x, number y)`, a record with its fields in parentheses, as in Java, C# and
//! Kotlin. "`RecordDecl = "record" type_identifier [ TypeParams ] "{" Fields(FieldDecl) "}"`", and a
//! `FieldDecl` is a type and a name (Language specification → Types → Records). So it's one error
//! over the parentheses, which writes the record with its fields in braces, each with its type first
//! and as Laros names it. The fields and the declarations around the record stay in the tree.

use laros_diagnostics::{NoteId, messages::S020};
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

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
const RECORDS: [(&str, &str, &str); 23] = [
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
    // Each part of the advice is another than what's written, so none is left out.
    ("Many", "(number a, number b, number c, number d, number e)", "{ number a; number b; number c; number d; number e }"),
    ("Many", "(number a, number b, number c, number d, number e, number f)", "{ number a; number b; number c; number d; number e; number f }"),
    ("Many", "(a: number, b: number, c: number, d: number, e: number, f: number)", "{ number a; number b; number c; number d; number e; number f }"),
];

/// The error over `fields`, the parentheses, which start at `start`, and whose first line it quotes.
/// The specification has no words for it.
fn no_parameters(start: usize, fields: &str, right: &str) -> Diag {
    let line = fields.lines().next().unwrap_or(fields);
    diag(
        S020 {
            expected: NoteId::Quoted.with(["{"]),
            found: NoteId::Quoted.with([line]),
            fix: NoteId::WriteType.with([right]),
        },
        start..start + fields.len(),
        fields,
    )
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
fn a_record_with_its_fields_in_parentheses_is_one_error_that_writes_them_in_braces() {
    let mut wrong = Vec::new();
    for text in PLACES {
        for (name, fields, braces) in RECORDS {
            let written = format!("record {name}{fields}");
            let right = format!("record {name} {braces}");
            let slip = Slip::whole(&written, &right);
            wrong.extend(misleads((Entry::File, text), slip, |start| {
                no_parameters(start + "record ".len() + name.len(), fields, &right)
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
                let slip = Slip::whole(&written, &right);
                wrong.extend(misleads((Entry::File, text), slip, |start| {
                    no_parameters(start + "record ".len() + name.len(), fields, &right)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * 4 * behind.len());
}

/// Nothing tells the type of `a`, so a `…` stands for that alone. And "a whole part that stays as
/// it was written may stand as `…`, like the value in 'Write `string a = …`'".
#[test]
fn a_type_that_nothing_tells_and_a_value_that_stays_are_all_that_the_advice_leaves_out() {
    let mut wrong = Vec::new();
    let rows = [
        (
            "(a, number b)",
            "record Many { … a; number b }",
            "record Many { string a; number b }",
        ),
        (
            "(number a, number b, number c, number d, number e, f)",
            "record Many { number a; number b; number c; number d; number e; … f }",
            "record Many { number a; number b; number c; number d; number e; string f }",
        ),
        (
            "(string a = \"a, b\", number b = f(1, 2), number c)",
            "record Many { string a = \"a, b\"; number b = …; number c }",
            "record Many { string a = \"a, b\"; number b = f(1, 2); number c }",
        ),
    ];
    for text in PLACES {
        for (fields, shown, followed) in rows {
            let written = format!("record Many{fields}");
            let slip = Slip {
                written: &written,
                shown,
                followed,
            };
            wrong.extend(misleads((Entry::File, text), slip, |start| {
                no_parameters(start + "record Many".len(), fields, shown)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * rows.len());
}

#[test]
fn the_tree_of_records_with_parameters_keeps_the_declarations_around_them() {
    let input = concat!(
        "record Point(number x, number y)\n",
        "record Size(width: number) : Base(width)\n",
        "export record Pair<A, B>(A first, B second)\n",
        "record Fine { string s }\n",
        "function void f() { g() }\n",
    );
    let error = |fields: &str, right| no_parameters(at(input, fields, 0).start, fields, right);
    let checked = assert_parse(
        "records_with_parameters",
        Entry::File,
        input,
        &[
            error(
                "(number x, number y)",
                "record Point { number x; number y }",
            ),
            error("(width: number)", "record Size { number width }"),
            error(
                "(A first, B second)",
                "record Pair<A, B> { A first; B second }",
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 4);
    assert_eq!(checked.count(SyntaxKind::FIELD_DECL), 6);
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1);
}
