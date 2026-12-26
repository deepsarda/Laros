//! A list in brackets that a `;` cuts off before its closing bracket: `f(1;` above `b()`. The `;`
//! is a token the list can't use, so it's "**one** error" there, and "a run of broken text is one
//! error" (Compiler → 10. The front end → The parser → Recovery, rule 1). The bracket that's never
//! closed is part of that mistake, with no error of its own, and "a broken statement resumes at the
//! next line that can start one" (rule 3).

use laros_diagnostics::messages::S021;

use crate::reads_as::assert_reads_as;
use crate::{Entry, assert_parse, at, behind, diag};

/// The error at the bracket of `input` that `close` closes and nothing does.
fn cut_off(entry: Entry, input: &str, close: &'static str) -> crate::Diag {
    let open = match close {
        ")" => "(",
        "]" => "[",
        _ => "{",
    };
    let cut = &input[..at(input, ";", 0).start];
    let start = cut.rfind(open).expect("the open bracket");
    diag(S021::Bracket { open, close }, start..start + 1, open).with_its_edit(entry, input)
}

/// Each `(broken, close, meant)` has a `;` where `close` goes, and `meant` has `close` there.
fn assert_cut_off(entry: Entry, cases: &[(&str, &'static str, &str)]) {
    for (broken, close, meant) in cases {
        let expected = [cut_off(entry, broken, close)];
        assert_reads_as(entry, broken, meant, &[";"], &expected);
    }
}

#[test]
fn a_list_of_values_is_one_error_and_the_line_below_stays() {
    assert_cut_off(
        Entry::Body,
        &[
            ("f(1;\nb()\n", ")", "f(1)\nb()\n"),
            ("f(1, a: 2;\nb()\n", ")", "f(1, a: 2)\nb()\n"),
            ("x = [1, 2;\nb()\n", "]", "x = [1, 2]\nb()\n"),
            ("x = { \"a\": 1;\nb()\n", "}", "x = { \"a\": 1 }\nb()\n"),
            (
                "if (c) {\n  f(1;\n}\nb()\n",
                ")",
                "if (c) {\n  f(1)\n}\nb()\n",
            ),
        ],
    );
}

/// With nothing below, the end of the file is no second mistake.
#[test]
fn a_list_of_values_at_the_end_of_a_file_is_one_error() {
    assert_cut_off(
        Entry::Body,
        &[
            ("f(1;", ")", "f(1)"),
            ("f(1;\n", ")", "f(1)\n"),
            ("x = [1, 2;", "]", "x = [1, 2]"),
            ("x = [1, 2;\n", "]", "x = [1, 2]\n"),
            ("x = { \"a\": 1;\n", "}", "x = { \"a\": 1 }\n"),
        ],
    );
}

#[test]
fn a_declarations_parameters_are_one_error_and_the_declaration_below_stays() {
    assert_cut_off(
        Entry::File,
        &[
            (
                "tag T(string a;\nrecord R { string s }\n",
                ")",
                "tag T(string a)\nrecord R { string s }\n",
            ),
            (
                "interface I {\n  function void f(number a;\n  function void g()\n}\n",
                ")",
                "interface I {\n  function void f(number a)\n  function void g()\n}\n",
            ),
        ],
    );
}

#[test]
fn the_tree_of_lists_cut_off_keeps_their_items_and_the_lines_around_them() {
    let input = "a()\nf(1;\nb()\n";
    let expected = [diag(
        S021::Bracket {
            open: "(",
            close: ")",
        },
        at(input, "(", 1),
        "(",
    )
    .safe_over(behind(input, "1", 0), ")")];
    assert_parse("call_cut_off_by_a_semicolon", Entry::Body, input, &expected);
    let input = "a()\nx = [1, 2;\nb()\n";
    let expected = [diag(
        S021::Bracket {
            open: "[",
            close: "]",
        },
        at(input, "[", 0),
        "[",
    )
    .safe_over(behind(input, "2", 0), "]")];
    assert_parse("list_cut_off_by_a_semicolon", Entry::Body, input, &expected);
}
