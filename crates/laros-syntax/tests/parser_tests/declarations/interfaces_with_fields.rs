//! "`interface User { name: string }` is a record in Laros: an interface holds only functions. So a
//! field in one is one error over the declaration, whose advice is `record User { string name }`"
//! (Language specification → Declarations → Scope). It stands for all that's wrong in the interface, which
//! reads as a record, so its name and its fields are declared. Among an interface's functions a field is
//! one error at it, and the functions stay.

use laros_diagnostics::{Arg, NoteId, messages::S020};
use laros_syntax::SyntaxKind;

use super::{field_among_functions, holds_only_fields};
use crate::around::{assert_none, differs};
use crate::{Entry, assert_parse, at, check, diag, format_diags};

/// What's wrong with `interface` in the `§` of `place`, if anything: it isn't one error over it all, what
/// stands around it doesn't read as it does around a record, or it isn't a record with the fields `names`.
pub(super) fn is_no_record(place: &str, interface: &str, names: &[&str]) -> Option<String> {
    let right = "record User { string name }";
    let error = differs((Entry::File, place), interface, right, |start| {
        holds_only_fields(start, interface)
    });
    error.or_else(|| {
        let input = place.replace('§', interface);
        let start = at(&input, interface, 0).start;
        let declared: Vec<String> = check(Entry::File, &input)
            .root()
            .descendants()
            .filter(|node| node.kind() == SyntaxKind::RECORD_DECL)
            .find(|record| usize::from(record.text_range().end()) == start + interface.len())
            .into_iter()
            .flat_map(|record| record.children())
            .filter(|node| node.kind() == SyntaxKind::FIELD_DECL)
            .flat_map(|field| field.children())
            .filter(|node| node.kind() == SyntaxKind::NAME_DEF)
            .map(|name| name.text().to_string())
            .collect();
        (declared != names).then(|| format!("{input:?}\n  declares {declared:?}"))
    })
}

/// Where an interface is declared.
const PLACES: [&str; 4] = [
    "§\n",
    "§\nrecord R { string s }\nfunction void f() { }\n",
    "export §\nnumber a = 1\n",
    "@trace function void f() { }\n§ <!-- a note -->\ninterface I { function void g() }\n",
];

/// Each way to write fields, and their names: TypeScript's order and Laros's, its three separators, an
/// optional field and TypeScript's types.
#[test]
fn an_interface_of_fields_is_one_error_over_it_and_reads_as_a_record() {
    let mut wrong = Vec::new();
    let all: [(&str, &[&str]); 10] = [
        ("{ name: string }", &["name"]),
        ("{ string name }", &["name"]),
        ("{ name: string, age: number }", &["name", "age"]),
        ("{ name: string; age?: number; }", &["name", "age"]),
        ("{ age?: number }", &["age"]),
        ("{\n  name: string\n  tags: string[]\n}", &["name", "tags"]),
        (
            "{\n  name: string;\n  age: number | null;\n}",
            &["name", "age"],
        ),
        ("{ name: String, age: int }", &["name", "age"]),
        (
            "{ title: string; children: React.ReactNode }",
            &["title", "children"],
        ),
        (
            "{ children?: ReactNode; icon: JSX.Element }",
            &["children", "icon"],
        ),
    ];
    for (fields, names) in all {
        for place in PLACES {
            wrong.extend(is_no_record(
                place,
                &format!("interface User {fields}"),
                names,
            ));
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
        &[field_among_functions(
            input,
            "name: string",
            "record UserData { string name; number age }",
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
                Arg::from(NoteId::AFunctionSignature),
                "",
                "",
            ),
            (
                "impl R {\n  ",
                "\n  function void f() { }\n}\n",
                Arg::from(NoteId::AFunction),
                " { g() }",
                " { … }",
            ),
        ] {
            let input = format!("{start}{written}{body}{end}number a = 1\n");
            let checked = check(Entry::File, &input);
            let expected = [diag(
                S020::WithAdvice {
                    expected: what,
                    found: NoteId::Quoted.with(["greet"]),
                    fix: NoteId::WriteType.with([format!("{function}{shown}")]),
                },
                at(&input, "greet", 0),
                "greet",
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
