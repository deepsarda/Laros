//! Strings, tags and blocks left open at the end of the file: one error each, at the
//! opener (Language specification → How to read this specification → Grammar notation: "A
//! bracket that closes nothing, and one that's never closed, are reported at that bracket").
//! Brackets left open inside a list close at the `}` of the block around them, with the error
//! at the bracket (Compiler → 10. The front end → The parser → Recovery, rule 2).

use laros_diagnostics::messages::{S007, S021, S082};
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_errors, assert_parse, at, behind, diag};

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
    assert_errors(
        Entry::File,
        input,
        &[diag(S082 { name: "div" }, at(input, "<div", 0), "<div")
            .not_safe_over(end..end, "</div>")],
    );
}

#[test]
fn a_block_open_at_the_end_of_the_file_is_one_error_at_its_brace() {
    let input = "function void f() {\n  return\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(S021::Brace {}, at(input, "{", 0), "{")],
    );
}

#[test]
fn a_match_open_at_the_end_of_the_file_is_one_error_and_its_function_another() {
    // Both braces are really never closed: one error at each, in the order they stand.
    let input = "function number f(number n) {\n  return match (n) {\n    0 => 1\n";
    assert_errors(
        Entry::File,
        input,
        &[
            diag(S021::Brace {}, at(input, "{", 0), "{"),
            diag(S021::Brace {}, at(input, "{", 1), "{"),
        ],
    );
}

#[test]
fn a_record_open_at_the_end_of_the_file_is_one_error_at_its_brace() {
    let input = "record User {\n  string name\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(S021::Brace {}, at(input, "{", 0), "{")],
    );
}

#[test]
fn a_style_block_open_at_the_end_of_the_file_names_its_css_in_the_fix() {
    let input = "component C() {\n  <p>x</p>\n  style {\n    p { margin: 0 }\n";
    assert_errors(
        Entry::File,
        input,
        &[
            diag(S021::Brace {}, at(input, "{", 0), "{"),
            diag(S021::Brace {}, at(input, "{", 1), "{"),
        ],
    );
}

#[test]
fn a_call_open_before_its_blocks_brace_closes_there() {
    let input = "function void f() {\n  g(1, 2\n}\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 1),
            "(",
        )
        .safe_over(behind(input, "2", 0), ")")],
    );
}

#[test]
fn a_paren_open_at_the_end_of_a_line_in_a_body() {
    let input = "x = (1 + 2\ny = 3\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 0),
            "(",
        )
        .safe_over(behind(input, "2", 0), ")")],
    );
}

#[test]
fn a_list_open_at_the_end_of_a_line_in_a_body() {
    let input = "x = [1, 2\ny = 3\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S021::Bracket {
                open: "[",
                close: "]",
            },
            at(input, "[", 0),
            "[",
        )
        .safe_over(behind(input, "2", 0), "]")],
    );
}

#[test]
fn a_call_open_at_the_end_of_the_file() {
    let input = "f(";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 0),
            "(",
        )],
    );
}

#[test]
fn a_parameter_list_open_at_the_end_of_the_file() {
    let input = "function void f(";
    assert_errors(
        Entry::File,
        input,
        &[diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 0),
            "(",
        )],
    );
}

/// It takes every line after it, so nothing else is an error.
#[test]
fn a_multi_line_string_open_at_the_end_of_the_file_is_one_error_at_its_quotes() {
    for input in ["s = \"\"\"", "s = \"\"\"\n  abc\n  \"\nf(s)\n"] {
        let expected = [diag(S021::LongString {}, at(input, "\"\"\"", 0), "\"\"\"")];
        assert_errors(Entry::Body, input, &expected);
    }
}

#[test]
fn type_arguments_open_at_the_end_of_the_file() {
    let input = "List<";
    assert_errors(
        Entry::Body,
        input,
        &[diag(S021::Types {}, at(input, "<", 0), "<")],
    );
}

/// The `,` waits for one more item, and an element on a line of its own isn't it: it's the
/// component's.
#[test]
fn a_value_left_open_after_a_comma_above_an_element_is_one_error_and_the_element_stays() {
    for (value, opener, closer) in [
        ("Todo { a: 1,", "{", "}"),
        ("[1,", "[", "]"),
        ("f(1,", "(", ")"),
    ] {
        let input = format!("component C() {{\n  Todo t = {value}\n  <p>x</p>\n}}\n");
        let nth = usize::from(opener != "[");
        let open = diag(
            S021::Bracket {
                open: opener,
                close: closer,
            },
            at(&input, opener, nth),
            opener,
        );
        let expected = [open.with_its_edit(Entry::File, &input)];
        let checked = assert_errors(Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input}");
    }
}
