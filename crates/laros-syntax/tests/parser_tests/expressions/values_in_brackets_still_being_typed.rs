//! Lists, maps, record literals and a call's arguments that aren't whole yet, or that are written as
//! in JavaScript. An opening bracket that nothing closes "closes there, with an error at the `(`"
//! where a bracket around it closes, or where the next line starts a statement (Compiler → 10. The
//! front end → The parser → Recovery, rules 2 and 3), and the rest of the line, and the next, stay.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S007, S020, S021, S022, S061, S090},
};
use laros_syntax::SyntaxKind;

use super::missing;
use super::names_that_stand_for_their_fields::no_colon;
use crate::{Diag, Entry, assert_parse, at, diag};

fn never_closed(input: &str, opener: &str, close: &str) -> Diag {
    diag(
        S021 {
            open: opener,
            close: NoteId::Quoted.with([close]),
        },
        at(input, opener, 0),
        opener,
    )
}

fn string_never_closed(input: &str) -> Diag {
    diag(S007 {}, at(input, "\"", 0), "\"")
}

/// The error at the first `found` of `input`, which stands where `expected` goes.
fn in_place_of(input: &str, expected: Arg, found: &str) -> Diag {
    diag(
        S020 {
            expected: expected.clone(),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::AddHere.with([expected]),
        },
        at(input, found, 0),
        found,
    )
}

#[test]
fn a_record_literal_left_open_after_a_field_is_one_error_at_its_brace() {
    for (name, input) in [
        ("record_open_after_a_value", "x = Todo { a: 1"),
        ("record_open_after_a_comma", "x = Todo { a: 1,"),
        ("record_open_after_a_semicolon", "x = Todo { a: 1;"),
        (
            "record_open_above_a_statement",
            "x = Todo { a: 1; b: 2\ny = 2\n",
        ),
    ] {
        let expected = [never_closed(input, "{", "}")];
        assert_parse(name, Entry::Body, input, &expected);
    }
}

/// "A string … ends at its line", and with it "each bracket opened on that line" (Recovery, rule
/// 3). A map opened above goes on.
#[test]
fn a_string_left_open_in_a_field_or_a_key_is_the_one_error() {
    for (name, input) in [
        ("record_open_in_a_string", "x = Todo { a: \""),
        ("map_open_in_its_first_key", "x = { \" : 1 }\ny = 2\n"),
        (
            "key_left_open_above_another_entry",
            "x = {\n  \": 1,\n  \"b\": 2\n}\ny = 2\n",
        ),
    ] {
        assert_parse(name, Entry::Body, input, &[string_never_closed(input)]);
    }
}

/// A record's field is a name and its value: a name alone, a quoted key and a computed one are
/// JavaScript's.
#[test]
fn a_field_as_javascript_writes_it_is_one_error_and_the_fields_around_it_stay() {
    let input = "x = Todo { a: 1; b }\ny = 2\n";
    let expected = [no_colon(
        at(input, "b }", 0).start,
        "b",
        "}",
        "{ a: 1; b: b }",
    )];
    assert_parse("field_with_no_value", Entry::Body, input, &expected);
    for (name, input, found) in [
        (
            "field_with_a_quoted_name",
            "x = Todo { a: 1; \"b\": 2, c: 3 }\ny = 2\n",
            "\"",
        ),
        (
            "field_with_a_computed_name",
            "x = Todo { a: 1; [b]: 2, c: 3 }\ny = 2\n",
            "[",
        ),
    ] {
        let expected = [in_place_of(input, Arg::from(NoteId::AName), found)];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 2, "{input:?}");
    }
}

/// With no `,` between two fields, "one error, then … until one fits again" (Recovery, rule 1).
#[test]
fn fields_with_no_comma_between_them_are_one_error_behind_the_first() {
    let input = "x = Todo { a: 1 b: 2, c: 3 }\ny = 2\n";
    let expected = [missing(at(input, "a: 1", 0).end, "`,` or `}`", "`b`")];
    assert_parse("fields_with_no_comma", Entry::Body, input, &expected);
}

/// A comma separates the entries of a map (Lexical structure → Statements and line breaks, rule
/// 3), so all that's left from the `;` on is one run, a lambda in it too.
#[test]
fn a_semicolon_between_a_maps_entries_is_one_error_and_the_map_closes() {
    let input = "x = { \"a\": 1; \"b\": () => 1 }\ny = 2\n";
    let expected = [missing(at(input, "1", 0).end, "`,` or `}`", "`;`")];
    assert_parse(
        "semicolon_between_a_maps_entries",
        Entry::Body,
        input,
        &expected,
    );
}

/// A map's key is a value of any kind, so an entry with no `:` is a key with nothing after it.
#[test]
fn a_maps_entry_with_no_value_is_one_error_where_its_colon_goes() {
    for (name, input, key) in [
        (
            "entry_of_a_field_alone",
            "x = { a: 1, b.c }\ny = 2\n",
            "b.c",
        ),
        (
            "entry_of_a_sum_alone",
            "x = { a: 1, b + 1 }\ny = 2\n",
            "b + 1",
        ),
    ] {
        let expected = [missing(at(input, key, 0).end, "`:`", "`}`")];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::MAP_ENTRY), 2, "{input:?}");
    }
}

#[test]
fn a_maps_entry_with_no_key_in_a_call_is_one_error_at_its_colon() {
    let input = "f({\n  : 1\n})\ny = 2\n";
    assert_parse(
        "entry_with_no_key_in_a_call",
        Entry::Body,
        input,
        &[diag(S090 {}, at(input, ":", 0), ":")],
    );
}

#[test]
fn a_list_or_a_record_left_open_in_a_call_ends_at_the_calls_paren() {
    for (name, input) in [
        ("list_open_after_a_comma_in_a_call", "x = f([1, )\ny = 2\n"),
        ("empty_list_open_in_a_call", "x = f([)\ny = 2\n"),
    ] {
        let expected = [never_closed(input, "[", "]")];
        assert_parse(name, Entry::Body, input, &expected);
    }
    for (name, input) in [
        ("record_open_in_a_call", "f(Todo { a: 1)\ny = 2\n"),
        (
            "record_open_after_a_comma_in_a_call",
            "f(Todo { a: 1, )\ny = 2\n",
        ),
        ("empty_record_open_in_a_call", "f(Todo { )\ny = 2\n"),
    ] {
        let expected = [never_closed(input, "{", "}")];
        assert_parse(name, Entry::Body, input, &expected);
    }
}

/// Two mistakes: the `}` isn't there yet, and the `)` is one too many.
#[test]
fn a_paren_too_many_in_a_map_left_open_is_an_error_of_its_own() {
    let input = "x = {\n  \"a\": f(1))\n";
    let paren = at(input, "))", 0).start + 1;
    assert_parse(
        "paren_too_many_in_an_open_map",
        Entry::Body,
        input,
        &[
            never_closed(input, "{", "}"),
            diag(
                S022 {
                    close: ")",
                    open: "(",
                },
                paren..paren + 1,
                ")",
            ),
        ],
    );
}

#[test]
fn a_closing_tag_cut_short_in_a_list_ends_at_the_lists_bracket() {
    let input = "x = [<p>a</p]\ny = 2\n";
    let end = at(input, "</p", 0).end;
    let expected = [diag(
        S020 {
            expected: NoteId::Quoted.with([">"]),
            found: NoteId::Quoted.with(["]"]),
            fix: NoteId::AddHere.with([NoteId::Quoted.with([">"])]),
        },
        end..end,
        "",
    )];
    assert_parse(
        "closing_tag_cut_short_in_a_list",
        Entry::Body,
        input,
        &expected,
    );
}

/// An operator that takes a value on its left can't start an argument.
#[test]
fn an_operator_alone_where_an_argument_goes_is_one_error() {
    let input = "x = f(+)\nx = f(1, *)\ny = 2\n";
    let expected = ["+", "*"].map(|operator| {
        diag(
            S020 {
                expected: NoteId::AnArgument,
                found: NoteId::Quoted.with([operator]),
                fix: NoteId::RemoveOrWriteInItsPlace.with([
                    NoteId::Quoted.with([operator]),
                    Arg::from(NoteId::AnArgument),
                ]),
            },
            at(input, operator, 0),
            operator,
        )
    });
    assert_parse(
        "operators_alone_as_arguments",
        Entry::Body,
        input,
        &expected,
    );
}

/// The declaration is the file's, not an argument.
#[test]
fn a_setup_call_left_open_above_a_declaration_is_one_error_at_its_paren() {
    for (name, input) in [
        (
            "setup_call_with_no_argument_above_a_function",
            "log.info(\nfunction void g() { }\n",
        ),
        (
            "setup_call_open_after_a_comma_above_a_function",
            "log.info(\"a\",\nfunction void g() { }\n",
        ),
    ] {
        let expected = [never_closed(input, "(", ")")];
        let checked = assert_parse(name, Entry::File, input, &expected);
        assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1, "{input:?}");
    }
}

#[test]
fn a_closing_tag_alone_as_a_value_is_one_error_and_the_next_line_stays() {
    let input = "x = </p>\ny = 2\n";
    assert_parse(
        "closing_tag_alone_as_a_value",
        Entry::Body,
        input,
        &[diag(S061 { name: "p" }, at(input, "</p>", 0), "</p>")],
    );
}
