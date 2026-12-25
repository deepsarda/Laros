//! `interface Props extends Base { title: string }`, as TypeScript writes one interface over another.
//! "Nothing inherits" (Language specification → Types → No classes), but what it extends is no error beside
//! its fields': "a field in one is one error over the declaration" (Declarations → Scope).

use laros_diagnostics::{Arg, Message, NoteId, messages::S020};

use super::field_among_functions;
use super::interfaces_with_fields::is_no_record;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, at, check, diag};

/// Where an interface is declared.
const PLACES: [&str; 5] = [
    "§\nrecord R { string s }\n",
    "export §\nnumber a = 1\n",
    "number n = 1\n\n§\n\nfunction void f() { g() }\n",
    "component C() { <p>a</p> }\n§\ncomponent D() { <C /> }\n",
    "record R { string s }\n§",
];

/// Interfaces up to their fields: with several bases, with type parameters, and over lines, broken before
/// `extends` and after a comma. The braces in a type's arguments or in a bound are no body: `a` is a field
/// of what's extended, or `id` of what `T` may be, and never one that `Props` declares.
const HEADERS: [&str; 16] = [
    "interface Props extends Base",
    "interface Props extends A, B",
    "interface Props extends A, B, C",
    "interface Props<T> extends Base",
    "interface Props<T> extends Base<T>",
    "interface Props<K, V = string> extends Base<K>, Row",
    "interface Props<T extends Row> extends Base<T>",
    "interface Props\n  extends Base",
    "interface Props\n  extends A,\n    B",
    "interface Props extends\n  A,\n  B",
    "interface Props<T>\n  extends Base<T>",
    "interface Props<\n  T extends { id: string },\n>\n  extends Base<T>",
    "interface Props extends R<{ a: string }>",
    "interface Props extends R<{ a: string }>, Base",
    "interface Props<T extends { id: string }> extends Base",
    "interface Props<T extends { id: string }> extends R<{ a: string }>",
];

/// Fields, and their names.
const FIELDS: [(&str, &[&str]); 4] = [
    ("{ title: string }", &["title"]),
    ("{ title: string; age?: number }", &["title", "age"]),
    (
        "{\n  title: string\n  tags: string[]\n}",
        &["title", "tags"],
    ),
    ("{ title: string, }", &["title"]),
];

#[test]
fn an_interface_of_fields_that_extends_others_is_one_error_over_it_and_declares_its_own_fields() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for header in HEADERS {
            for (fields, names) in FIELDS {
                wrong.extend(is_no_record(place, &format!("{header} {fields}"), names));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * HEADERS.len() * FIELDS.len());
}

/// With nothing in its braces, only the base tells what it is. So the advice has both: a record, with
/// the base's fields, and an interface, with its functions.
#[test]
fn an_empty_interface_that_extends_another_is_told_a_record_and_an_interface() {
    let mut wrong = Vec::new();
    let headers = [
        (
            "interface Props ",
            "extends Base",
            "Props",
            NoteId::Quoted.with(["Base"]),
        ),
        (
            "interface Props\n  ",
            "extends Base",
            "Props",
            NoteId::Quoted.with(["Base"]),
        ),
        (
            "interface Props ",
            "extends A, B",
            "Props",
            NoteId::QuotedAnd.with(["A", "B"]),
        ),
        (
            "interface Props<T> ",
            "extends Base<T>",
            "Props<T>",
            NoteId::Quoted.with(["Base<T>"]),
        ),
        (
            "interface Props ",
            "extends R<{ a: string }>",
            "Props",
            NoteId::Quoted.with(["R<{ a: string }>"]),
        ),
    ];
    for place in PLACES {
        for (before, bases, record, named) in headers.clone() {
            for block in [" { }", " {\n}"] {
                let written = format!("{before}{bases}{block}");
                let right = "record Props { string title }";
                wrong.extend(differs((Entry::File, place), &written, right, |start| {
                    in_place_of_the_brace(
                        S020 {
                            expected: NoteId::Quoted.with(["{"]),
                            found: NoteId::Quoted.with([bases]),
                            fix: NoteId::WithTheFieldsOrTheFunctionsOf.with([
                                Arg::from(format!("record {record} {{ … }}")),
                                named.clone(),
                                Arg::from("interface Props { … }"),
                            ]),
                        },
                        start + before.len(),
                        bases,
                    )
                }));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * headers.len() * 2);
}

/// The error over the bases, where the interface's `{` goes.
fn in_place_of_the_brace(message: impl Into<Message>, start: usize, bases: &str) -> Diag {
    diag(message, start..start + bases.len(), bases)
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
            let input = place.replace('§', &format!("interface Props {bases} {{\n  {members} }}"));
            let expected = [
                in_place_of_the_brace(
                    S020 {
                        expected: NoteId::Quoted.with(["{"]),
                        found: NoteId::Quoted.with([bases]),
                        fix: NoteId::WithTheFieldsOrTheFunctionsOf.with([
                            Arg::from("record PropsData { … }"),
                            NoteId::Quoted.with(["Base"]),
                            Arg::from("interface Props { … }"),
                        ]),
                    },
                    at(&input, bases, 0).start,
                    bases,
                ),
                field_among_functions(&input, field, "record PropsData { string title }"),
            ];
            assert_eq!(check(Entry::File, &input).diags, expected, "{input:?}");
        }
    }
}
