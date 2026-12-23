//! "`interface User { name: string }` is a record in Laros: an interface holds only functions. So a
//! field in one is one error over the declaration, whose advice is `record User { string name }`"
//! (Language specification → Declarations → Scope). A field among an interface's functions is an
//! error at the field, and the functions stay.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag, format_diags};

fn holds_a_field(start: usize, anchor: &str, field: &str, fix: &str) -> Diag {
    diag(
        Code::S175,
        start..start + anchor.len(),
        anchor,
        &format!("an interface holds only functions, and `{field}` is a field"),
        fix,
    )
}

/// Where an interface is declared.
const PLACES: [&str; 4] = [
    "§\n",
    "§\nrecord R { string s }\nfunction void f() { }\n",
    "export §\nnumber a = 1\n",
    "@trace function void f() { }\n§ <!-- a note -->\ninterface I { function void g() }\n",
];

/// Each way to write fields, the first of them, and the record they are: TypeScript's order and
/// Laros's, its three separators, an optional field and TypeScript's types.
#[test]
fn an_interface_of_fields_is_one_error_whose_advice_is_the_record() {
    let mut wrong = Vec::new();
    let all = [
        ("{ name: string }", "name: string", "{ string name }"),
        ("{ string name }", "string name", "{ string name }"),
        (
            "{ name: string, age: number }",
            "name: string",
            "{ string name; number age }",
        ),
        (
            "{ name: string; age?: number; }",
            "name: string",
            "{ string name; number? age }",
        ),
        ("{ age?: number }", "age?: number", "{ number? age }"),
        (
            "{\n  name: string\n  tags: string[]\n}",
            "name: string",
            "{ string name; List<string> tags }",
        ),
        (
            "{\n  name: string;\n  age: number | null;\n}",
            "name: string",
            "{ string name; number? age }",
        ),
        (
            "{ name: String, age: int }",
            "name: String",
            "{ string name; number age }",
        ),
        // What React calls a node is `Markup`, as in a component's own parameters.
        (
            "{ title: string; children: React.ReactNode }",
            "title: string",
            "{ string title; Markup children }",
        ),
        (
            "{ children?: ReactNode; icon: JSX.Element }",
            "children?: ReactNode",
            "{ Markup? children; Markup icon }",
        ),
    ];
    for (fields, first, record) in all {
        let interface = format!("interface User {fields}");
        let right = format!("record User {record}");
        for place in PLACES {
            wrong.extend(differs((Entry::File, place), &interface, &right, |start| {
                holds_a_field(start, &interface, first, &format!("Write `{right}`."))
            }));
        }
    }
    assert_none(&wrong, all.len() * PLACES.len());
}

#[test]
fn a_field_among_an_interfaces_functions_is_one_error_at_it_and_the_functions_stay() {
    let input = concat!(
        "interface User {\n",
        "  function string greet()\n",
        "  name: string\n",
        "  number age\n",
        "  function string bye(string to)\n",
        "}\n",
        "record R { string s }\n",
    );
    let checked = assert_parse(
        "field_among_an_interfaces_functions",
        Entry::File,
        input,
        &[holds_a_field(
            at(input, "name: string", 0).start,
            "name: string",
            "name: string",
            "Move its fields into a record, like `record UserData { string name; number age }`.",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
}

/// A function written as TypeScript declares one is a mistake of its own, in an interface and in an
/// `impl`. The functions around it stay.
#[test]
fn a_function_with_its_type_after_it_shows_the_function_to_write() {
    for (written, function) in [
        ("greet(): string", "function string greet()"),
        ("greet()", "function void greet()"),
        ("greet(): void", "function void greet()"),
    ] {
        for (start, end, what, body, shown) in [
            (
                "interface I {\n  ",
                "\n  function void f()\n}\n",
                "a function signature",
                "",
                "",
            ),
            (
                "impl R {\n  ",
                "\n  function void f() { }\n}\n",
                "a function",
                " { g() }",
                " { … }",
            ),
        ] {
            let input = format!("{start}{written}{body}{end}number a = 1\n");
            let checked = check(Entry::File, &input);
            let expected = [diag(
                Code::S020,
                at(&input, "greet", 0),
                "greet",
                &format!("expected {what}, found `greet`"),
                &format!("Write `{function}{shown}`."),
            )];
            assert_eq!(checked.diags, expected, "{input:?}");
            assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input:?}");
            assert!(
                checked.count(SyntaxKind::FUNCTION_DECL) >= 1,
                "`f` is lost in {input:?}"
            );
        }
    }
}

/// An interface with no field is one, an empty one included.
#[test]
fn an_interface_of_functions_only_is_none() {
    for body in [
        "{ }",
        "{ function string greet() }",
        "{ function string name(); function void f() }",
    ] {
        let input = format!("interface User {body}\n");
        let checked = check(Entry::File, &input);
        assert_eq!(format_diags(&checked.diags), [""; 0], "{input:?}");
    }
}
