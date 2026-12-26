//! Words at a component's, a page's or a layout's top level, declarations that stop after
//! their name, and the other errors a page body's own rules give.

use laros_diagnostics::messages::{S029, S075};

use super::no_value;
use crate::recovery::text_in_code;
use crate::{Diag, Entry, assert_errors, assert_parse, at, diag};

/// The error of the variable `declared` of `input`, which stops after its name. `value` is the empty one of its
/// type.
fn without(input: &str, declared: &str, value: Option<&str>) -> Diag {
    no_value(at(input, declared, 0).end, declared, value)
}

#[test]
fn a_declaration_that_stops_after_its_name_has_no_starting_value() {
    let input = "function void f() {\n  mut number count\n}\n";
    assert_errors(
        Entry::File,
        input,
        &[without(input, "mut number count", Some("0"))],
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
            without(input, "number count", Some("0")),
            without(input, "Hello there", None),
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
            text_in_code(input, "Hello there"),
            diag(S075::WithAnAtSign {}, at(input, "@else", 0), "@else"),
        ],
    );
}

#[test]
fn only_a_nullable_url_field_may_stop_after_its_name() {
    // Declarations → Values: the one declaration with no initializer is a `url` field with a
    // nullable type.
    let input = "page P() {\n  url mut number? from\n  url mut number page\n  <p>x</p>\n}\n";
    assert_errors(
        Entry::File,
        input,
        &[without(input, "url mut number page", Some("0"))],
    );
}

/// Each declaration that stops after its name is one S085. Its quick fix writes the empty value of its type, and
/// a type that has none gets no quick fix (Declarations → Values).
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
    assert_errors(
        Entry::File,
        input,
        &[
            without(input, "mut string title", Some("\"\"")),
            without(input, "mut boolean done", Some("false")),
            without(input, "mut List<number> ids", Some("[]")),
            without(input, "mut Money price", None),
            without(input, "mut string? note", Some("null")),
        ],
    );
}

#[test]
fn a_url_field_with_a_type_that_isnt_nullable_needs_a_starting_value() {
    let input = "page P() {\n  url mut string? q\n  url mut boolean flag\n  <p>x</p>\n}\n";
    assert_errors(
        Entry::File,
        input,
        &[without(input, "url mut boolean flag", Some("false"))],
    );
}
