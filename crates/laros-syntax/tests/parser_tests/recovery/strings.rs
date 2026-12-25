//! Recovery skips a string as one token: a `//`, a `'` or a brace inside a string is never
//! read as code, so it gives no S003, S006 or bracket error of its own.

use laros_diagnostics::{
    NoteId,
    messages::{S006, S020, S072},
};

use crate::{Entry, assert_parse, at, diag};

#[test]
fn a_url_in_a_string_in_a_stray_top_level_block_is_not_a_comment() {
    let input = "{ \"see http://example.com\" }\n";
    assert_parse(
        "stray_block_with_url_string",
        Entry::File,
        input,
        &[diag(
            S072 {
                found: "{",
                fix: NoteId::MoveIntoWhatUsesIt,
            },
            0..1,
            "{",
        )],
    );
}

#[test]
fn an_apostrophe_in_a_string_in_a_stray_top_level_block_is_not_a_quote() {
    let input = "{ \"it's\" }\n";
    assert_parse(
        "stray_block_with_apostrophe_string",
        Entry::File,
        input,
        &[diag(
            S072 {
                found: "{",
                fix: NoteId::MoveIntoWhatUsesIt,
            },
            0..1,
            "{",
        )],
    );
}

#[test]
fn a_string_where_a_field_belongs_is_one_error_and_its_slashes_are_text() {
    let input = "record R {\n  number a\n  \"oops // here\"\n}\n";
    assert_parse(
        "string_in_record_fields",
        Entry::File,
        input,
        &[diag(
            S020 {
                expected: NoteId::AField,
                found: NoteId::Quoted.with(["\""]),
                fix: NoteId::AddHere.with([NoteId::AField]),
            },
            at(input, "\"", 0),
            "\"",
        )],
    );
}

#[test]
fn closed_single_quoted_and_backtick_strings_get_a_safe_double_quoted_rewrite() {
    let input = "function void f() {\n  x = 'a'\n  y = `b`\n}\n";
    assert_parse(
        "single_quote_and_backtick_strings",
        Entry::File,
        input,
        &[
            diag(
                S006 {
                    found: "'a'",
                    words: NoteId::SingleQuotes,
                    right: "\"a\"",
                },
                at(input, "'a'", 0),
                "'a'",
            )
            .safe("\"a\""),
            diag(
                S006 {
                    found: "`b`",
                    words: NoteId::Backticks,
                    right: "\"b\"",
                },
                at(input, "`b`", 0),
                "`b`",
            )
            .safe("\"b\""),
        ],
    );
}
