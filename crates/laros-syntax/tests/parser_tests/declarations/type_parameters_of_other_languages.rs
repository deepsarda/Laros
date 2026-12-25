//! Type parameters as TypeScript, Java and C# write them, in a declaration of theirs: with a bound,
//! whose braces are no body, `<T extends { id: string }>`, and with a default, `<T = {}>`. Laros has
//! neither there: `TypeParams = "<" List1(type_identifier) ">"` (Language specification → Types →
//! Generics). So each declaration is the one error that it is without them, and its advice has the
//! type parameters' names. "What the advice already writes is no error of its own" (Declarations →
//! The order of parts).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S114, S156},
};

use super::holds_only_fields;
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, diag};

/// Type parameters, and the same in Laros.
const TYPES: [(&str, &str); 15] = [
    ("<T>", "<T>"),
    ("<T = string>", "<T>"),
    ("<T = {}>", "<T>"),
    ("<T extends Row>", "<T>"),
    ("<T extends { id: string }>", "<T>"),
    ("<T extends { id: string } = { id: string }>", "<T>"),
    // Over several lines.
    ("<\n  K,\n  V,\n>", "<K, V>"),
    ("<K,\n  V>", "<K, V>"),
    ("<\n  T extends Row,\n>", "<T>"),
    ("<\n  K extends Row,\n  V = string,\n>", "<K, V>"),
    ("<T extends {\n  id: string\n}>", "<T>"),
    ("<\n  T extends { id: string },\n>", "<T>"),
    ("<\n  T extends {\n    id: string\n  }\n>", "<T>"),
    ("<K, V = unknown>", "<K, V>"),
    ("<K extends string, V extends { id: K } = {}>", "<K, V>"),
];

/// Files with `§` for a declaration.
const FILES: [&str; 4] = [
    "§\nrecord R { string s }\n",
    "number n = 1\n\n§\n\nfunction void f() { g() }\n",
    "component C() { <p>a</p> }\n§\ncomponent D() { <C /> }\n",
    "record R { string s }\n§",
];

/// The one error, at the `word` that starts at `start`.
fn has_no(start: usize, word: &str, instead: impl Into<Arg>) -> Diag {
    diag(S156 { word, fix: instead }, start..start + word.len(), word)
}

/// Asserts that `declared`, with each of [`TYPES`] for its `¶`, is one error in every file, which is
/// `error` of where it starts, the text and the type parameters in Laros, and that everything around
/// it reads as it does around `right`.
#[track_caller]
fn assert_one_error(declared: &str, right: &str, error: impl Fn(usize, &str, &str) -> Diag) {
    let mut wrong = Vec::new();
    for file in FILES {
        for (written, types) in TYPES {
            let text = declared.replace('¶', written);
            let right = right.replace('¶', types);
            wrong.extend(differs((Entry::File, file), &text, &right, |start| {
                error(start, &text, types)
            }));
        }
    }
    assert_none(&wrong, FILES.len() * TYPES.len());
}

/// A record for braces, for a tuple, and for a type made of another's fields. "A newtype has no type
/// parameters": `NewtypeDecl = "newtype" type_identifier "(" Type ")"` (Types → Newtypes). So any other
/// type with some is a record with one field.
#[test]
fn a_type_with_type_parameters_is_one_error_that_writes_a_record_with_them() {
    for (value, fields, valid) in [
        ("{ title: K }", "…", "string title"),
        ("Partial<K>", "…", "string title"),
        (
            "[K, string]",
            "K first; string second",
            "K first; string second",
        ),
        ("K", "K value", "K value"),
        ("K | null", "K? value", "K? value"),
        ("K | null | undefined;", "K? value", "K? value"),
        ("K[]", "List<K> value", "List<K> value"),
        (
            "Map<string, K>",
            "Map<string, K> value",
            "Map<string, K> value",
        ),
        (
            "Record<string, K>",
            "Map<string, K> value",
            "Map<string, K> value",
        ),
        ("(a: K) => void", "(K) => void value", "(K) => void value"),
        ("Row<K> | null", "Row<K>? value", "Row<K>? value"),
        // A list of a type with no name.
        ("{ a: K }[]", "…", "string title"),
    ] {
        let declared = format!("type A¶ = {value}");
        let right = format!("record A¶ {{ {valid} }}");
        assert_one_error(&declared, &right, |start, _, types| {
            let example = format!("record A{types} {{ {fields} }}");
            has_no(
                start,
                "type",
                NoteId::WriteOneLike.with([Arg::from(NoteId::ARecord), Arg::from(&example)]),
            )
        });
    }
}

/// The record has the fields that are written, and those of the type that's joined to them.
#[test]
fn a_type_with_type_parameters_joined_to_another_is_one_error_that_names_the_other() {
    let right = "record A¶ { K title }";
    for value in ["{ title: K } & Row", "Row & { title: K }"] {
        let declared = format!("type A¶ = {value}");
        assert_one_error(
            &declared,
            &right.replace('K', "string"),
            |start, _, types| {
                let record = format!("record A{types} {{ K title; … }}");
                has_no(
                    start,
                    "type",
                    NoteId::WithTheFieldsOf
                        .with([Arg::from(&record), NoteId::Quoted.with(["Row"])]),
                )
            },
        );
    }
}

/// The braces of a bound or a default are no body, so its error goes over the whole interface.
#[test]
fn an_interface_of_fields_with_type_parameters_is_one_error_over_it() {
    for fields in ["{ title: K }", "{\n  a: K\n  b?: string\n}"] {
        let declared = format!("interface A¶ {fields}");
        let right = "record A¶ { K title }";
        assert_one_error(&declared, right, |start, text, _| {
            holds_only_fields(start, text)
        });
    }
}

/// `class Box<T> { … }` is "`record Box<T> { … }` for its data, and a function for each of its
/// methods": "a record with type parameters has no `impl`" (Declarations → The order of parts).
#[test]
fn a_class_with_type_parameters_is_one_error_that_writes_a_record_and_functions() {
    for word in ["class", "struct"] {
        for body in ["{ title: K; f() { } }", "{\n  title: K\n  f() { }\n}"] {
            let declared = format!("{word} Box¶ {body}");
            assert_one_error(
                &declared,
                "record Box¶ { string title }",
                |start, _, types| {
                    let instead = NoteId::WriteOneLike.with([Arg::from(NoteId::ARecord), Arg::from(format!("record Box{types} {{ … }} for its data, and function … name{types}(Box{types} box) {{ … }} for each of its methods"))]);
                    has_no(start, word, instead)
                },
            );
        }
    }
}

#[test]
fn an_enum_with_type_parameters_is_one_error_that_writes_a_union_with_them() {
    let right = "union A¶ = X | Y";
    assert_one_error("enum A¶ { X, Y }", right, |start, _, types| {
        has_no(
            start,
            "enum",
            NoteId::WriteOneLike.with([
                Arg::from(NoteId::AUnion),
                Arg::from(format!("union A{types} = X | Y")),
            ]),
        )
    });
}

/// "An interface you declare takes no type parameters" (Types → Interfaces, rule 5), so the advice for
/// a `trait` has none, and an interface of functions is told to have none.
#[test]
fn a_trait_and_an_interface_of_functions_have_no_type_parameters() {
    let right = "interface A { function void g() }";
    for body in ["{ }", "{ fn g(&self); }"] {
        assert_one_error(&format!("trait A¶ {body}"), right, |start, _, _| {
            has_no(
                start,
                "trait",
                NoteId::WriteOneLike.with([
                    Arg::from(NoteId::AnInterface),
                    Arg::from("interface A { … }"),
                ]),
            )
        });
    }
    let mut wrong = Vec::new();
    for file in FILES {
        for (types, _) in TYPES {
            let written = format!("interface A{types} {{ function void g() }}");
            wrong.extend(differs((Entry::File, file), &written, right, |start| {
                let start = start + "interface A".len();
                // Line breaks and spaces are quoted as one space.
                let quoted = types.split_whitespace().collect::<Vec<_>>().join(" ");
                diag(
                    S114 {
                        kind: NoteId::AnInterface,
                        fix: NoteId::RemoveIt.with([&quoted]),
                    },
                    start..start + types.len(),
                    types,
                )
            }));
        }
    }
    assert_none(&wrong, FILES.len() * TYPES.len());
}
