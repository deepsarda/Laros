//! Words at a component's, a page's or a layout's top level, declarations that stop after
//! their name, and the other errors a page body's own rules give.

use laros_diagnostics::{
    NoteId,
    messages::{S024, S026, S029, S032, S085},
};

use crate::{Entry, assert_parse, at, diag};

#[test]
fn a_declaration_that_stops_after_its_name_has_no_starting_value() {
    // Language specification → Declarations → Values: message and fix as printed there.
    let input = "function void f() {\n  mut number count\n}\n";
    assert_parse(
        "declaration_without_starting_value",
        Entry::File,
        input,
        &[diag(
            S032 {
                declaration: "count",
                start: "mut number count",
                value: "0",
            },
            at(input, "count", 0),
            "count",
        )],
    );
}

#[test]
fn two_words_in_a_functions_body_are_a_declaration_without_a_starting_value() {
    // Compiler → 10. The front end → The parser → Where the grammar alone can't choose: where
    // markup can't go, `Hello there` reads as a declaration.
    let input = "function void f() {\n  number count\n  Hello there\n}\n";
    let checked = assert_parse(
        "two_words_in_a_function_body",
        Entry::File,
        input,
        &[
            diag(
                S032 {
                    declaration: "count",
                    start: "number count",
                    value: "0",
                },
                at(input, "count", 0),
                "count",
            ),
            diag(S085 { name: "there" }, at(input, "there", 0), "there"),
        ],
    );
    assert_eq!(checked.count(laros_syntax::SyntaxKind::VALUE_DECL), 2);
}

#[test]
fn words_at_a_pages_top_level_and_a_stray_else_and_a_second_head() {
    // `url mut string q` is the one declaration that may stop after its name.
    let input = concat!(
        "page P() {\n",
        "  head { title: \"A\" }\n",
        "  head { title: \"B\" }\n",
        "  url mut string? q\n",
        "  Hello there\n",
        "  <div>@else { <p>x</p> }</div>\n",
        "}\n",
    );
    assert_parse(
        "edge_ui_validation_errors",
        Entry::File,
        input,
        &[
            diag(S029 {}, at(input, "head", 1), "head"),
            diag(
                S024 {
                    text: "Hello there",
                    fix: NoteId::PutInATagOrAString.with(["Hello there", "Hello there"]),
                },
                at(input, "Hello there", 0),
                "Hello there",
            ),
            diag(S026 {}, at(input, "@else", 0), "@else"),
        ],
    );
}

#[test]
fn only_a_nullable_url_field_may_stop_after_its_name() {
    // Declarations → Values: the one declaration with no initializer is a `url` field with a
    // nullable type.
    let input = "page P() {\n  url mut number? from\n  url mut number page\n  <p>x</p>\n}\n";
    assert_parse(
        "url_fields_without_initializer",
        Entry::File,
        input,
        &[diag(
            S032 {
                declaration: "page",
                start: "url mut number page",
                value: "0",
            },
            at(input, "page", 1),
            "page",
        )],
    );
}

/// Each declaration that stops after its name is one S032 whose fix gives a starting value
/// that fits its type, and falls back to `= value` where none is plain (Declarations → Values).
/// A `ref` takes none.
#[test]
fn a_missing_starting_value_is_suggested_by_its_type() {
    let input = concat!(
        "component C() {\n",
        "  mut string title\n",
        "  mut boolean done\n",
        "  mut List<number> ids\n",
        "  mut Money price\n",
        "  mut string? note\n",
        "  ref Canvas canvas\n",
        "  <p>x</p>\n",
        "}\n",
    );
    assert_parse(
        "starting_values_by_type",
        Entry::File,
        input,
        &[
            diag(
                S032 {
                    declaration: "title",
                    start: "mut string title",
                    value: "\"\"",
                },
                at(input, "title", 0),
                "title",
            ),
            diag(
                S032 {
                    declaration: "done",
                    start: "mut boolean done",
                    value: "false",
                },
                at(input, "done", 0),
                "done",
            ),
            diag(
                S032 {
                    declaration: "ids",
                    start: "mut List<number> ids",
                    value: "[]",
                },
                at(input, "ids", 0),
                "ids",
            ),
            diag(S085 { name: "price" }, at(input, "price", 0), "price"),
            diag(
                S032 {
                    declaration: "note",
                    start: "mut string? note",
                    value: "null",
                },
                at(input, "note", 0),
                "note",
            ),
        ],
    );
}

#[test]
fn a_url_field_with_a_type_that_isnt_nullable_needs_a_starting_value() {
    let input = "page P() {\n  url mut string? q\n  url mut boolean flag\n  <p>x</p>\n}\n";
    assert_parse(
        "url_boolean_field_without_initializer",
        Entry::File,
        input,
        &[diag(
            S032 {
                declaration: "flag",
                start: "url mut boolean flag",
                value: "false",
            },
            at(input, "flag", 0),
            "flag",
        )],
    );
}
