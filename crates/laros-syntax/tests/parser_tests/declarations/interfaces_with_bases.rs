//! `interface Props extends Base { title: string }`, as TypeScript writes one interface over another.
//! "A field in one is one error over the declaration, whose advice is `record User { string name }`"
//! (Language specification → Declarations → Scope), and "nothing inherits" (Types → No classes). So
//! it's that one error, whose advice has the interface's own fields and says whose belong in too.

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, at, check, diag};

/// The one error over `written`, which starts at `start`. `first` is its first field, `record` the
/// record with its own fields, and `bases` what it extends.
fn has_bases(start: usize, written: &str, first: &str, record: &str, bases: &[&str]) -> Diag {
    let bases = listed(bases);
    diag(
        Code::S175,
        start..start + written.len(),
        written,
        &format!("an interface holds only functions, and `{first}` is a field"),
        &format!("Write `{record}`, with the fields of {bases} in it."),
    )
}

/// The names in backticks, with commas and an `and` before the last.
fn listed(names: &[&str]) -> String {
    let quoted = names
        .iter()
        .map(|name| format!("`{name}`"))
        .collect::<Vec<_>>();
    match quoted.split_last() {
        Some((last, others)) if !others.is_empty() => format!("{} and {last}", others.join(", ")),
        _ => quoted.concat(),
    }
}

/// Where an interface is declared.
const PLACES: [&str; 5] = [
    "§\nrecord R { string s }\n",
    "export §\nnumber a = 1\n",
    "number n = 1\n\n§\n\nfunction void f() { g() }\n",
    "component C() { <p>a</p> }\n§\ncomponent D() { <C /> }\n",
    "record R { string s }\n§",
];

/// An interface up to its fields, the record's name and type parameters, and the bases.
type Header = (&'static str, &'static str, &'static [&'static str]);

/// Fields, the first of them, and the same in a record.
const FIELDS: [(&str, &str, &str); 4] = [
    ("{ title: string }", "title: string", "string title"),
    (
        "{ title: string; age?: number }",
        "title: string",
        "string title; number? age",
    ),
    (
        "{\n  title: string\n  tags: string[]\n}",
        "title: string",
        "string title; List<string> tags",
    ),
    ("{ title: string, }", "title: string", "string title"),
];

/// Asserts that an interface with each of `headers` and each of [`FIELDS`] is one error in every
/// place, and that everything around it reads as it does around the record.
#[track_caller]
fn assert_one_error(headers: &[Header]) {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (header, name, bases) in headers {
            for (fields, first, own) in FIELDS {
                let written = format!("{header} {fields}");
                let right = format!("record {name} {{ {own} }}");
                let advice = format!("record {name} {{ {own}; … }}");
                wrong.extend(differs((Entry::File, place), &written, &right, |start| {
                    has_bases(start, &written, first, &advice, bases)
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * headers.len() * FIELDS.len());
}

#[test]
fn an_interface_of_fields_that_extends_another_is_one_error_that_names_it() {
    assert_one_error(&[
        ("interface Props extends Base", "Props", &["Base"]),
        ("interface Props extends A, B", "Props", &["A", "B"]),
        ("interface Props extends A, B, C", "Props", &["A", "B", "C"]),
    ]);
}

#[test]
fn an_interface_with_type_parameters_that_extends_another_keeps_them_in_the_record() {
    assert_one_error(&[
        ("interface Props<T> extends Base", "Props<T>", &["Base"]),
        (
            "interface Props<T> extends Base<T>",
            "Props<T>",
            &["Base<T>"],
        ),
        (
            "interface Props<K, V = string> extends Base<K>, Row",
            "Props<K, V>",
            &["Base<K>", "Row"],
        ),
        (
            "interface Props<T extends Row> extends Base<T>",
            "Props<T>",
            &["Base<T>"],
        ),
    ]);
}

/// A long header is broken before its `extends`, and after a comma.
#[test]
fn an_interface_whose_bases_are_on_lines_of_their_own_is_the_same_error() {
    assert_one_error(&[
        ("interface Props\n  extends Base", "Props", &["Base"]),
        ("interface Props\n  extends A,\n    B", "Props", &["A", "B"]),
        ("interface Props extends\n  A,\n  B", "Props", &["A", "B"]),
        (
            "interface Props<T>\n  extends Base<T>",
            "Props<T>",
            &["Base<T>"],
        ),
        (
            "interface Props<\n  T extends { id: string },\n>\n  extends Base<T>",
            "Props<T>",
            &["Base<T>"],
        ),
    ]);
}

/// The braces in a type's arguments or in a bound are no body: `a` is a field of what's extended, or
/// of what `T` may be, and never one that `Props` declares.
#[test]
fn the_braces_before_an_interfaces_body_give_the_record_no_field() {
    assert_one_error(&[
        (
            "interface Props extends R<{ a: string }>",
            "Props",
            &["R<{ a: string }>"],
        ),
        (
            "interface Props extends R<{ a: string }>, Base",
            "Props",
            &["R<{ a: string }>", "Base"],
        ),
        (
            "interface Props<T extends { id: string }> extends Base",
            "Props<T>",
            &["Base"],
        ),
        (
            "interface Props<T extends { id: string }> extends R<{ a: string }>",
            "Props<T>",
            &["R<{ a: string }>"],
        ),
    ]);
}

/// With nothing in its braces, only the base tells what it is. So the advice has both: a record, with
/// the base's fields, and an interface, with its functions.
#[test]
fn an_empty_interface_that_extends_another_is_told_a_record_and_an_interface() {
    let mut wrong = Vec::new();
    let headers: [(&str, &str, &str, &str); 5] = [
        ("interface Props ", "extends Base", "Props", "`Base`"),
        ("interface Props\n  ", "extends Base", "Props", "`Base`"),
        ("interface Props ", "extends A, B", "Props", "`A` and `B`"),
        (
            "interface Props<T> ",
            "extends Base<T>",
            "Props<T>",
            "`Base<T>`",
        ),
        (
            "interface Props ",
            "extends R<{ a: string }>",
            "Props",
            "`R<{ a: string }>`",
        ),
    ];
    for place in PLACES {
        for (before, bases, record, named) in headers {
            for block in [" { }", " {\n}"] {
                let written = format!("{before}{bases}{block}");
                let right = "record Props { string title }";
                wrong.extend(differs((Entry::File, place), &written, right, |start| {
                    in_place_of_the_brace(
                        start + before.len(),
                        bases,
                        &format!(
                            "Write `record {record} {{ … }}` with the fields of {named}, or \
                             `interface Props {{ … }}` with the functions of {named}."
                        ),
                    )
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * headers.len() * 2);
}

/// The error over the bases, where the interface's `{` goes.
fn in_place_of_the_brace(start: usize, bases: &str, fix: &str) -> Diag {
    diag(
        Code::S020,
        start..start + bases.len(),
        bases,
        &format!("expected `{{`, found `{bases}`"),
        fix,
    )
}

/// One with functions and fields is two things in Laros. Its field has its own error, as it has with
/// no base (`interfaces_with_fields.rs`), and the record of both advices has the same name.
#[test]
fn an_interface_of_fields_and_functions_that_extends_another_has_an_error_for_each() {
    let bases = "extends Base";
    let field = "title: string";
    for members in [
        "title: string; function number area()",
        "function number area(); title: string",
    ] {
        for place in PLACES {
            let input = place.replace('§', &format!("interface Props {bases} {{ {members} }}"));
            let expected = [
                in_place_of_the_brace(
                    at(&input, bases, 0).start,
                    bases,
                    "Write `record PropsData { … }` with the fields of `Base`, or `interface Props { … }` with the functions of `Base`.",
                ),
                diag(
                    Code::S175,
                    at(&input, field, 0),
                    field,
                    "an interface holds only functions, and `title: string` is a field",
                    "Move its fields into a record, like `record PropsData { string title }`.",
                ),
            ];
            assert_eq!(check(Entry::File, &input).diags, expected, "{input:?}");
        }
    }
}
