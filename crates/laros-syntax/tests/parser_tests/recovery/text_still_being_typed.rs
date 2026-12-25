//! A file that ends in the middle of a statement, a header or a pattern, as every file does while
//! it's typed. The error is at the bracket that's never closed, or where the missing token goes
//! (Compiler → 10. The front end → The parser → Recovery, items 1 and 2), and what stands there
//! already is read.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S021, S046, S103, S159},
};

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the end of `input`, where `expected` is missing.
fn missing_at_the_end(input: &str, expected: Arg) -> Diag {
    diag(
        S020 {
            expected: expected.clone(),
            found: NoteId::EndOfFile,
            fix: NoteId::AddHere.with([expected]),
        },
        input.trim_end().len()..input.trim_end().len(),
        "",
    )
}

/// The error at the `nth` `opener` of `input`.
fn never_closed(input: &str, opener: &str, nth: usize, fix: impl Into<Arg>) -> Diag {
    diag(
        S021 {
            open: opener,
            close: fix,
        },
        at(input, opener, nth),
        opener,
    )
}

#[test]
fn a_statement_that_ends_with_the_file_is_one_error_or_none() {
    for (name, input) in [("typed_match", "match (s)"), ("typed_if", "a()\nif (ok)")] {
        assert_parse(
            name,
            Entry::Body,
            input,
            &[missing_at_the_end(input, NoteId::Quoted.with(["{"]))],
        );
    }
    assert_parse("typed_return", Entry::Body, "a()\nreturn ", &[]);
    let input = "a()\neveryFrame(number ";
    assert_parse(
        "typed_every_frame",
        Entry::Body,
        input,
        &[never_closed(input, "(", 1, NoteId::Quoted.with([")"]))],
    );
    let input = "try { g() } catch ";
    assert_parse(
        "typed_catch",
        Entry::Body,
        input,
        &[diag(
            S159 {
                word: "try",
                fix: NoteId::WriteInstead.with(["match (…) { Ok(value) => …; Err(error) => … }"]),
            },
            at(input, "try", 0),
            "try",
        )],
    );
}

#[test]
fn a_pattern_that_ends_with_the_file_is_one_error_at_its_paren() {
    for (name, input) in [
        ("typed_case", "Done("),
        ("typed_case_below_an_arm", "Open => 1\nDone("),
        ("typed_cases_field", "Open => 1\nDone(string s"),
    ] {
        assert_parse(
            name,
            Entry::MatchArms,
            input,
            &[never_closed(input, "(", 0, NoteId::CloseCaseFields)],
        );
    }
}

#[test]
fn a_setting_that_ends_with_the_file_lacks_its_value() {
    let input = "name: \"a\"\ntarget";
    assert_parse(
        "typed_setting",
        Entry::Config,
        input,
        &[missing_at_the_end(
            input,
            NoteId::EitherQuoted.with([":", "{"]),
        )],
    );
}

/// Each bracket is open for a reason of its own, so each is an error on its line, the outer ones first.
#[test]
fn every_bracket_open_at_the_end_is_an_error_at_it() {
    let input = "function void f() {\n  g(1,";
    assert_parse(
        "typed_argument",
        Entry::File,
        input,
        &[
            never_closed(input, "{", 0, NoteId::CloseBlock),
            never_closed(input, "(", 1, NoteId::Quoted.with([")"])),
        ],
    );
    let input = "function void f() {\n  g(\n    {\n      a: 1,\n      b";
    assert_parse(
        "typed_key",
        Entry::File,
        input,
        &[
            never_closed(input, "{", 0, NoteId::CloseBlock),
            never_closed(input, "(", 1, NoteId::Quoted.with([")"])),
            never_closed(input, "{", 1, NoteId::Quoted.with(["}"])),
            missing_at_the_end(input, NoteId::Quoted.with([":"])),
        ],
    );
    let input = "function void f(\n  List<";
    assert_parse(
        "typed_type_argument",
        Entry::File,
        input,
        &[
            never_closed(input, "(", 0, NoteId::Quoted.with([")"])),
            never_closed(input, "<", 0, NoteId::CloseTypeArguments),
        ],
    );
    let input = "test \"t\" {\n  mock db";
    assert_parse(
        "typed_mock",
        Entry::File,
        input,
        &[
            never_closed(input, "{", 0, NoteId::CloseBlock),
            missing_at_the_end(input, NoteId::Quoted.with(["=>"])),
        ],
    );
}

/// The lines above the last are whole.
#[test]
fn a_hole_that_ends_with_the_file_is_one_error_at_its_opening() {
    let input = "string a = \"x\"\nstring b = \"a @{b ";
    assert_parse(
        "typed_hole",
        Entry::File,
        input,
        &[diag(S046 { sign: "@{" }, at(input, "@{", 0), "@{")],
    );
}

#[test]
fn a_tag_typed_inside_another_on_its_line_is_one_error_and_the_outer_one_closes() {
    let input = "<div><sp\n</div>\n";
    assert_parse(
        "typed_tag_on_its_parents_line",
        Entry::Content,
        input,
        &[diag(
            S021 {
                open: "<sp",
                close: NoteId::CloseStartTag,
            },
            at(input, "<", 1),
            "<",
        )],
    );
}

/// One name says too little to know what it lacks but its type.
#[test]
fn a_line_with_a_word_and_a_name_leaves_the_declaration_below_it_whole() {
    let input = "cookie x\nrecord Below { string b }\n";
    assert_parse(
        "typed_cookie",
        Entry::File,
        input,
        &[diag(
            S103 {
                name: "x",
                what: NoteId::Type,
                fix: NoteId::WriteItBeforeTheName.with(["string x"]),
            },
            at(input, "x", 0),
            "x",
        )],
    );
}
