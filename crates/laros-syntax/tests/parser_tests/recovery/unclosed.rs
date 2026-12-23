//! Strings, tags and blocks left open at the end of the file: one error each, at the
//! opener (Language specification → How to read this specification → Grammar notation: "A
//! bracket that closes nothing, and one that's never closed, are reported at that bracket").
//! Brackets left open inside a list close at the `}` of the block around them, with the error
//! at the bracket (Compiler → 10. The front end → The parser → Recovery, rule 2).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

#[test]
fn a_string_open_at_the_end_of_the_file_is_one_error_at_its_quote() {
    let input = "string s = \"abc";
    assert_parse(
        "unclosed_string_at_eof",
        Entry::File,
        input,
        &[diag(
            Code::S007,
            at(input, "\"", 0),
            "\"",
            "this string isn't closed before the end of its line",
            "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
        )],
    );
}

#[test]
fn a_tag_open_at_its_blocks_end_is_one_error_at_the_tag() {
    let input = "component C() {\n  <div>hi\n}\n";
    assert_parse(
        "unclosed_tag_before_block_end",
        Entry::File,
        input,
        &[diag(
            Code::S082,
            at(input, "<div", 0),
            "<div",
            "<div> is never closed",
            "Close it with `</div>`.",
        )],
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
            Code::S021,
            at(input, "{", 0),
            "{",
            "this `{` is never closed",
            "Close it with `}` where its block ends.",
        )],
    );
}

fn never_closed(input: &str, opener: &str, nth: usize, fix: &str) -> Diag {
    diag(
        Code::S021,
        at(input, opener, nth),
        opener,
        &format!("this `{opener}` is never closed"),
        fix,
    )
}

const CLOSE_BLOCK: &str = "Close it with `}` where its block ends.";

#[test]
fn a_match_open_at_the_end_of_the_file_is_one_error_and_its_function_another() {
    // Both braces are really never closed: one error at each, in the order they stand.
    let input = "function number f(number n) {\n  return match (n) {\n    0 => 1\n";
    assert_parse(
        "unclosed_match_at_eof",
        Entry::File,
        input,
        &[
            never_closed(input, "{", 0, CLOSE_BLOCK),
            never_closed(input, "{", 1, "Close it with `}`."),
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
        &[never_closed(input, "{", 0, "Close it with `}`.")],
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
            never_closed(input, "{", 0, CLOSE_BLOCK),
            never_closed(input, "{", 1, "Close it with `}` where its CSS ends."),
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
        &[never_closed(input, "(", 1, "Close it with `)`.")],
    );
}

#[test]
fn a_paren_open_at_the_end_of_a_line_in_a_body() {
    let input = "x = (1 + 2\ny = 3\n";
    assert_parse(
        "unclosed_paren_in_a_body",
        Entry::Body,
        input,
        &[never_closed(input, "(", 0, "Close it with `)`.")],
    );
}

#[test]
fn a_list_open_at_the_end_of_a_line_in_a_body() {
    let input = "x = [1, 2\ny = 3\n";
    assert_parse(
        "unclosed_list_in_a_body",
        Entry::Body,
        input,
        &[never_closed(input, "[", 0, "Close it with `]`.")],
    );
}

#[test]
fn a_call_open_at_the_end_of_the_file() {
    let input = "f(";
    assert_parse(
        "unclosed_call_at_eof",
        Entry::Body,
        input,
        &[never_closed(input, "(", 0, "Close it with `)`.")],
    );
}

#[test]
fn a_parameter_list_open_at_the_end_of_the_file() {
    let input = "function void f(";
    assert_parse(
        "unclosed_params_at_eof",
        Entry::File,
        input,
        &[never_closed(input, "(", 0, "Close it with `)`.")],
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
            "Close it with `\"\"\"` on its own line.",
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
        &[never_closed(
            input,
            "<",
            0,
            "Close it with `>` after its type arguments.",
        )],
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
            &format!("Close it with `{closer}`."),
        )];
        let checked = assert_parse(name, Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input}");
    }
}
