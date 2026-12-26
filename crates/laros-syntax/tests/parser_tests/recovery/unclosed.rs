//! Strings, tags and blocks left open at the end of the file: one error each, at the
//! opener (Language specification → How to read this specification → Grammar notation: "A
//! bracket that closes nothing, and one that's never closed, are reported at that bracket").
//! Brackets left open inside a list close at the `}` of the block around them, with the error
//! at the bracket (Compiler → 10. The front end → The parser → Recovery, rule 2).

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S007, S021, S082},
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

#[test]
fn a_string_open_at_the_end_of_the_file_is_one_error_at_its_quote() {
    let input = "string s = \"abc";
    assert_parse(
        "unclosed_string_at_eof",
        Entry::File,
        input,
        &[diag(S007 {}, at(input, "\"", 0), "\"")],
    );
}

#[test]
fn a_tag_open_at_its_blocks_end_is_one_error_at_the_tag() {
    let input = "component C() {\n  <div>hi\n}\n";
    let end = at(input, "hi", 0).end;
    assert_parse(
        "unclosed_tag_before_block_end",
        Entry::File,
        input,
        &[diag(S082 { name: "div" }, at(input, "<div", 0), "<div")
            .not_safe_over(end..end, "</div>")],
    );
}

#[test]
fn a_block_open_at_the_end_of_the_file_is_one_error_at_its_brace() {
    let input = "function void f() {\n  return\n";
    assert_parse(
        "unclosed_block_at_eof",
        Entry::File,
        input,
        &[diag(
            S021 {
                open: "{",
                close: NoteId::CloseBlock,
            },
            at(input, "{", 0),
            "{",
        )],
    );
}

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
fn a_match_open_at_the_end_of_the_file_is_one_error_and_its_function_another() {
    // Both braces are really never closed: one error at each, in the order they stand.
    let input = "function number f(number n) {\n  return match (n) {\n    0 => 1\n";
    assert_parse(
        "unclosed_match_at_eof",
        Entry::File,
        input,
        &[
            never_closed(input, "{", 0, NoteId::CloseBlock),
            never_closed(input, "{", 1, NoteId::Quoted.with(["}"])),
        ],
    );
}

#[test]
fn a_record_open_at_the_end_of_the_file_is_one_error_at_its_brace() {
    let input = "record User {\n  string name\n";
    assert_parse(
        "unclosed_record_at_eof",
        Entry::File,
        input,
        &[never_closed(input, "{", 0, NoteId::Quoted.with(["}"]))],
    );
}

#[test]
fn a_style_block_open_at_the_end_of_the_file_names_its_css_in_the_fix() {
    let input = "component C() {\n  <p>x</p>\n  style {\n    p { margin: 0 }\n";
    assert_parse(
        "unclosed_style_at_eof",
        Entry::File,
        input,
        &[
            never_closed(input, "{", 0, NoteId::CloseBlock),
            never_closed(input, "{", 1, NoteId::CloseCss),
        ],
    );
}

#[test]
fn a_call_open_before_its_blocks_brace_closes_there() {
    let input = "function void f() {\n  g(1, 2\n}\n";
    assert_parse(
        "unclosed_call_before_block_end",
        Entry::File,
        input,
        &[never_closed(input, "(", 1, NoteId::Quoted.with([")"]))],
    );
}

#[test]
fn a_paren_open_at_the_end_of_a_line_in_a_body() {
    let input = "x = (1 + 2\ny = 3\n";
    assert_parse(
        "unclosed_paren_in_a_body",
        Entry::Body,
        input,
        &[never_closed(input, "(", 0, NoteId::Quoted.with([")"]))],
    );
}

#[test]
fn a_list_open_at_the_end_of_a_line_in_a_body() {
    let input = "x = [1, 2\ny = 3\n";
    assert_parse(
        "unclosed_list_in_a_body",
        Entry::Body,
        input,
        &[never_closed(input, "[", 0, NoteId::Quoted.with(["]"]))],
    );
}

#[test]
fn a_call_open_at_the_end_of_the_file() {
    let input = "f(";
    assert_parse(
        "unclosed_call_at_eof",
        Entry::Body,
        input,
        &[never_closed(input, "(", 0, NoteId::Quoted.with([")"]))],
    );
}

#[test]
fn a_parameter_list_open_at_the_end_of_the_file() {
    let input = "function void f(";
    assert_parse(
        "unclosed_params_at_eof",
        Entry::File,
        input,
        &[never_closed(input, "(", 0, NoteId::Quoted.with([")"]))],
    );
}

/// It takes every line after it, so nothing else is an error.
#[test]
fn a_multi_line_string_open_at_the_end_of_the_file_is_one_error_at_its_quotes() {
    for (name, input) in [
        ("multi_line_string_with_no_text_at_eof", "s = \"\"\""),
        (
            "multi_line_string_closed_with_one_quote",
            "s = \"\"\"\n  abc\n  \"\nf(s)\n",
        ),
    ] {
        let expected = [never_closed(
            input,
            "\"\"\"",
            0,
            NoteId::CloseMultilineString,
        )];
        assert_parse(name, Entry::Body, input, &expected);
    }
}

#[test]
fn type_arguments_open_at_the_end_of_the_file() {
    let input = "List<";
    assert_parse(
        "unclosed_type_args_at_eof",
        Entry::Body,
        input,
        &[never_closed(input, "<", 0, NoteId::CloseTypeArguments)],
    );
}

/// The `,` waits for one more item, and an element on a line of its own isn't it: it's the
/// component's.
#[test]
fn a_value_left_open_after_a_comma_above_an_element_is_one_error_and_the_element_stays() {
    for (name, value, opener, closer) in [
        ("open_record_above_an_element", "Todo { a: 1,", "{", "}"),
        ("open_list_above_an_element", "[1,", "[", "]"),
        ("open_call_above_an_element", "f(1,", "(", ")"),
    ] {
        let input = format!("component C() {{\n  Todo t = {value}\n  <p>x</p>\n}}\n");
        let nth = usize::from(opener != "[");
        let expected = [never_closed(
            &input,
            opener,
            nth,
            NoteId::Quoted.with([closer]),
        )];
        let checked = assert_parse(name, Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input}");
    }
}
