//! One bracket or word left out of a header is one error, where it goes, and the header's block
//! and the lines below it are read as if it stood there (Compiler → 10. The front end → The parser
//! → Recovery, items 2 and 3).

use laros_diagnostics::{
    NoteId,
    messages::{S020, S100},
};
use laros_syntax::SyntaxKind;

use super::behind_the_token_before;
use crate::{Diag, Entry, assert_parse, at, diag};

/// `expected` is missing where the `nth` `found` of `input` stands.
fn missing(input: &str, expected: &str, found: &str, nth: usize) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with([expected]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::AddHere.with([NoteId::Quoted.with([expected])]),
        },
        behind_the_token_before(input, found, nth),
        "",
    )
}

#[test]
fn a_paren_never_closed_before_a_block_is_the_one_error_and_the_block_stays() {
    for (name, input, nth) in [
        ("if_never_closed", "if (ok {\n  a()\n}\nb()\n", 0),
        (
            "if_with_a_call_never_closed",
            "if (g( {\n  a()\n}\nb()\n",
            0,
        ),
        ("while_never_closed", "while (n < 3 {\n  a()\n}\nb()\n", 0),
        (
            "for_never_closed",
            "for (string s of l {\n  a()\n}\nb()\n",
            0,
        ),
        ("match_never_closed", "match (s {\n  1 => a()\n}\nb()\n", 0),
        (
            "else_if_never_closed",
            "if (ok) { a() } else if (no {\n  c()\n}\nb()\n",
            1,
        ),
        ("timer_never_closed", "after(5s {\n  a()\n}\nb()\n", 0),
    ] {
        let checked = assert_parse(name, Entry::Body, input, &[missing(input, ")", "{", nth)]);
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
    let input = "function void f( {\n  a()\n}\nrecord Below { string b }\n";
    let checked = assert_parse(
        "parameters_never_closed",
        Entry::File,
        input,
        &[missing(input, ")", "{", 0)],
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 1);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// The `}` closes the block whose `{` is missing, as its indentation shows, so it isn't one too
/// many, and no line moves out of the function (item 4).
#[test]
fn a_brace_missing_after_a_header_is_one_error_and_its_function_stays_whole() {
    for (name, body) in [
        ("if_without_its_brace", "  if (ok)\n    a()\n  }\n"),
        (
            "while_without_its_brace",
            "  while (ok)\n    a()\n    a()\n  }\n",
        ),
        (
            "for_without_its_brace",
            "  for (string s of l)\n    a()\n  }\n",
        ),
        (
            "inner_if_without_its_brace",
            "  if (ok) {\n    if (no)\n      a()\n    }\n  }\n",
        ),
        (
            "if_without_its_brace_above_an_else",
            "  if (ok)\n    a()\n  } else {\n    c()\n  }\n",
        ),
        ("if_with_no_braces", "  if (ok)\n    a()\n"),
    ] {
        let input = format!("function void f() {{\n{body}  b()\n}}\nrecord Below {{ string b }}\n");
        // Behind the header, on its line.
        let end = input[..at(&input, "a()", 0).start].trim_end().len();
        let missing = diag(
            S020 {
                expected: NoteId::Quoted.with(["{"]),
                found: NoteId::ALineBreak,
                fix: NoteId::AddHere.with([NoteId::Quoted.with(["{"])]),
            },
            end..end,
            "",
        );
        let checked = assert_parse(name, Entry::File, &input, &[missing]);
        assert_eq!(checked.root().children().count(), 2, "{input}");
        assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1, "{input}");
    }
}

/// A function's header with no block says what the function lacks.
#[test]
fn a_brace_missing_after_a_functions_header_is_one_error_and_its_lines_are_the_body() {
    let input = "function void f()\n  a()\n  a()\n}\nrecord Below { string b }\n";
    let checked = assert_parse(
        "function_without_its_brace",
        Entry::File,
        input,
        &[diag(
            S100 { name: "f" },
            at(input, "f(", 0).start..at(input, "f(", 0).start + 1,
            "f",
        )],
    );
    assert_eq!(checked.count(SyntaxKind::BLOCK), 1);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// C's empty statement: the `;` ends the `if`, and the line below is no part of it.
#[test]
fn a_semicolon_where_the_block_goes_is_one_error_and_ends_the_statement() {
    for (name, input) in [
        ("if_with_no_block", "if (ok);\nb()\n"),
        ("while_with_no_block", "while (ok);\nb()\n"),
        ("for_with_no_block", "for (string s of l);\nb()\n"),
    ] {
        assert_parse(name, Entry::Body, input, &[missing(input, "{", ";", 0)]);
    }
}

#[test]
fn a_for_without_its_of_is_one_error_before_its_list() {
    let input = "for (string s l) { a(s) }\nfor (List<string> s f(l)) {\n  a(s)\n}\nb()\n";
    let checked = assert_parse(
        "for_without_its_of",
        Entry::Body,
        input,
        &[
            missing(input, "of", "l", 0),
            diag(
                S020 {
                    expected: NoteId::Quoted.with(["of"]),
                    found: NoteId::Quoted.with(["f"]),
                    fix: NoteId::AddHere.with([NoteId::Quoted.with(["of"])]),
                },
                behind_the_token_before(input, "f(", 0),
                "",
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FOR_STMT), 2);
    assert_eq!(checked.count(SyntaxKind::BLOCK), 2);
}

/// The string's text closes what was opened on the lines above, and no line below is lost.
#[test]
fn a_string_left_open_on_the_last_line_of_a_list_is_its_one_error() {
    for (name, input) in [
        ("last_argument_left_open", "f(\n  1,\n  \"2)\nb()\n"),
        ("last_item_left_open", "x = [\n  1,\n  \"2]\nb()\n"),
        ("condition_left_open", "if (\n  \"x) {\n  a()\n}\nb()\n"),
    ] {
        let checked = assert_parse(
            name,
            Entry::Body,
            input,
            &[super::open_strings_in_brackets::left_open(input, 0)],
        );
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}
