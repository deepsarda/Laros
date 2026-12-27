//! Lines that were once read with no error at all, though no production takes them: a text that
//! doesn't parse always says so, since only a file with no error is compiled (Compiler → 10. The
//! front end → The parser → Error nodes).

use laros_diagnostics::NoteId;
use laros_diagnostics::messages::{S020, S067, S097};

use crate::recovery::open_strings_in_brackets::left_open;
use crate::{Entry, assert_errors, assert_parse, assert_tree, at, diag};

/// "One word left over on a line is part of that line's one error, and isn't looked up as a name"
/// (Recovery, rule 3), a word that starts with a letter outside ASCII too.
#[test]
fn a_word_outside_ascii_after_a_value_starts_another_statement() {
    let input = "function void f() {\n  number x = 30 名s\n  g()\n}\n";
    assert_parse(
        "word_outside_ascii_after_a_value",
        Entry::File,
        input,
        &[diag(S067::TwoThings {}, at(input, "名s", 0), "名s")
            .not_safe_over(at(input, " ", 8), "\n  ")],
    );
}

/// Words left over are the line's one error, whatever is wrong inside them: a letter outside
/// ASCII, or a quote that opens a string.
#[test]
fn words_left_over_with_a_mistake_of_their_own_are_the_lines_one_error() {
    for (line, rest) in [
        ("x += 1é", "é"),
        ("a.trim()é", "é"),
        ("a.b() the row that's there", "the row that's there"),
        (
            "type Status] = \"open\" | 'closed'",
            "Status] = \"open\" | 'closed'",
        ),
    ] {
        let input = format!("{line}\ng()\n");
        let place = at(&input, rest, 0);
        let between = input[..place.start].trim_end().len()..place.start;
        let error = diag(S067::TwoThings {}, place, rest).not_safe_over(between, "\n");
        assert_errors(Entry::Body, &input, &[error]);
    }
}

#[test]
fn a_string_left_open_where_a_type_goes_is_the_lines_one_error() {
    let input = concat!(
        "List<\"x> a = []\n",
        "Map<string, \"x> b = []\n",
        "High < \"x\n",
        "Box<number, \"x>(1)\n",
        "y = Box<\"x> { a: 1 }\n",
        "g()\n",
    );
    assert_errors(
        Entry::Body,
        input,
        &[0, 1, 2, 3, 4].map(|nth| left_open(input, nth)),
    );
}

/// The code that looks ahead takes a string for one left open when an element in its hole holds a `/*` or a `'`,
/// which would hide the quote in code. Read for good, the string is whole, and only its place is wrong.
#[test]
fn a_whole_string_that_looks_left_open_has_an_error_where_none_can_stand() {
    for (entry, before, string, behind) in [
        (Entry::File, "", r#""@{<i>/*</i>}""#, "\n"),
        (Entry::File, "", r#""@{<i>it's</i>}""#, "\n"),
        (Entry::File, "record R {\n  ", r#""@{<i>/*</i>}""#, "\n}\n"),
        (Entry::File, "union U = ", r#""@{<i>/*</i>}""#, "\n"),
        (Entry::File, "newtype N(", r#""@{<i>/*</i>}""#, ")\n"),
        (
            Entry::File,
            "function void f() ",
            r#""@{<i>/*</i>}""#,
            " { }\n",
        ),
        (Entry::Body, "x = a.b", r#""@{<i>/*</i>}""#, "\n"),
        (Entry::Body, "x = a?.b", r#""@{<i>/*</i>}""#, "\n"),
    ] {
        let input = format!("{before}{string}{behind}");
        let message = S020::Leftover {
            found: NoteId::ThisText,
        };
        let error = diag(message, at(&input, string, 0), string);
        assert_errors(entry, &input, &[error]);
    }
}

/// The whole entry is what can't stand there, so what's wrong inside it is no error of its own.
#[test]
fn a_head_entry_that_is_none_is_one_error_whatever_it_holds() {
    for entry in ["x `2`", "x 012 2..3 \"\\q\""] {
        let input = format!("page P() {{\n  head {{ {entry} }}\n  <p>a</p>\n}}\n");
        assert_errors(
            Entry::File,
            &input,
            &[diag(S097::AnythingElse {}, at(&input, entry, 0), entry)],
        );
    }
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_no_broken_line_is_silent() {
    assert_tree("letter_after_a_number", Entry::Body, "x += 1é\ng()\n");
}
