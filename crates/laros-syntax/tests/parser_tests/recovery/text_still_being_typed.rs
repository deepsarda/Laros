//! A file that ends in the middle of a statement, a header or a pattern, as every file does while
//! it's typed. The error is at the bracket that's never closed, or where the missing token goes
//! (Compiler → 10. The front end → The parser → Recovery, items 1 and 2), and what stands there
//! already is read.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the end of `input`, where `expected` is missing.
fn missing_at_the_end(input: &str, expected: &str) -> Diag {
    diag(
        Code::S020,
        input.trim_end().len()..input.trim_end().len(),
        "",
        &format!("expected {expected}, found end of file"),
        &format!("Add {expected} here."),
    )
}

/// The error at the `nth` `opener` of `input`.
fn never_closed(input: &str, opener: &str, nth: usize, fix: &str) -> Diag {
    diag(
        Code::S021,
        at(input, opener, nth),
        opener,
        &format!("this `{opener}` is never closed"),
        fix,
    )
}

#[test]
fn a_statement_that_ends_with_the_file_is_one_error_or_none() {
    for (name, input) in [("typed_match", "match (s)"), ("typed_if", "a()\nif (ok)")] {
        assert_parse(
            name,
            Entry::Body,
            input,
            &[missing_at_the_end(input, "`{`")],
        );
    }
    assert_parse("typed_return", Entry::Body, "a()\nreturn ", &[]);
    let input = "a()\neveryFrame(number ";
    assert_parse(
        "typed_every_frame",
        Entry::Body,
        input,
        &[never_closed(input, "(", 1, "Close it with `)`.")],
    );
    let input = "try { g() } catch ";
    assert_parse(
        "typed_catch",
        Entry::Body,
        input,
        &[diag(
            Code::S159,
            at(input, "try", 0),
            "try",
            "Laros has no `try`",
            "Write `match (…) { Ok(value) => …; Err(error) => … }` instead.",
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
            &[never_closed(
                input,
                "(",
                0,
                "Close it with `)` after the case's fields.",
            )],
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
        &[missing_at_the_end(input, "`:` or `{`")],
    );
}

/// Each bracket is open for a reason of its own, so each is an error on its line, the outer ones first.
#[test]
fn every_bracket_open_at_the_end_is_an_error_at_it() {
    const BLOCK: &str = "Close it with `}` where its block ends.";
    let input = "function void f() {\n  g(1,";
    assert_parse(
        "typed_argument",
        Entry::File,
        input,
        &[
            never_closed(input, "{", 0, BLOCK),
            never_closed(input, "(", 1, "Close it with `)`."),
        ],
    );
    let input = "function void f() {\n  g(\n    {\n      a: 1,\n      b";
    assert_parse(
        "typed_key",
        Entry::File,
        input,
        &[
            never_closed(input, "{", 0, BLOCK),
            never_closed(input, "(", 1, "Close it with `)`."),
            never_closed(input, "{", 1, "Close it with `}`."),
            missing_at_the_end(input, "`:`"),
        ],
    );
    let input = "function void f(\n  List<";
    assert_parse(
        "typed_type_argument",
        Entry::File,
        input,
        &[
            never_closed(input, "(", 0, "Close it with `)`."),
            never_closed(input, "<", 0, "Close it with `>` after its type arguments."),
        ],
    );
    let input = "test \"t\" {\n  mock db";
    assert_parse(
        "typed_mock",
        Entry::File,
        input,
        &[
            never_closed(input, "{", 0, BLOCK),
            missing_at_the_end(input, "`=>`"),
        ],
    );
}

/// The lines above the last are whole.
#[test]
fn a_hole_that_ends_with_the_file_is_one_error_at_its_opening() {
    let input = "string a = \"x\"\nstring b = \"a ${b ";
    assert_parse(
        "typed_hole",
        Entry::File,
        input,
        &[diag(
            Code::S046,
            at(input, "${", 0),
            "${",
            "this `${` isn't closed on its line",
            "Put the expression on one line, or compute it into a constant first.",
        )],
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
            Code::S021,
            at(input, "<", 1),
            "<",
            "this `<sp` is never closed",
            "Close it with `>` or `/>`.",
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
            Code::S103,
            at(input, "x", 0),
            "x",
            "`x` has no type",
            "Write it before the name, like `string x`.",
        )],
    );
}
