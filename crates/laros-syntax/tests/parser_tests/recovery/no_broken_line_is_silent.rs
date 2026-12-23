//! Lines that were once read with no error at all, though no production takes them: a text that
//! doesn't parse always says so, since only a file with no error is compiled (Compiler → 10. The
//! front end → The parser → Error nodes).

use laros_diagnostics::Code;

use crate::recovery::open_strings_in_brackets::left_open;
use crate::{Entry, assert_parse, at, diag};

/// "One word left over on a line is part of that line's one error, and isn't looked up as a name"
/// (Recovery, rule 3), a word that starts with a letter outside ASCII too.
#[test]
fn a_word_outside_ascii_after_a_value_starts_another_statement() {
    let input = "function void f() {\n  number x = 30 名s\n  g()\n}\n";
    assert_parse(
        "word_outside_ascii_after_a_value",
        Entry::File,
        input,
        &[diag(
            Code::S067,
            at(input, "名s", 0),
            "名s",
            "`名s` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does",
            "Put `名s` on a line of its own, or write `;` before it.",
        )],
    );
}

/// Words left over are the line's one error, whatever is wrong inside them: a letter outside
/// ASCII, or a quote that opens a string.
#[test]
fn words_left_over_with_a_mistake_of_their_own_are_the_lines_one_error() {
    for (name, line, rest, first) in [
        ("letter_after_a_number", "x += 1é", "é", "é"),
        ("letter_after_a_call", "a.trim()é", "é", "é"),
        (
            "prose_after_a_call",
            "a.b() the row that's there",
            "the row that's there",
            "the",
        ),
        (
            "typescript_type_with_a_bracket",
            "type Status] = \"open\" | 'closed'",
            "Status] = \"open\" | 'closed'",
            "Status",
        ),
    ] {
        let input = format!("{line}\ng()\n");
        assert_parse(
            name,
            Entry::Body,
            &input,
            &[diag(
                Code::S067,
                at(&input, first, 0),
                first,
                &format!(
                    "`{rest}` starts another statement on this line, and nothing ends the one before it: a line break or a `;` does"
                ),
                &format!("Put `{rest}` on a line of its own, or write `;` before it."),
            )],
        );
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
    assert_parse(
        "strings_left_open_where_types_go",
        Entry::Body,
        input,
        &[0, 1, 2, 3, 4].map(|nth| left_open(input, nth)),
    );
}

/// The whole entry is what can't stand there, so what's wrong inside it is no error of its own.
#[test]
fn a_head_entry_that_is_none_is_one_error_whatever_it_holds() {
    for (name, entry) in [
        ("head_name_and_a_backtick_string", "x `2`"),
        ("head_name_and_broken_literals", "x 012 2..3 \"\\q\""),
    ] {
        let input = format!("page P() {{\n  head {{ {entry} }}\n  <p>a</p>\n}}\n");
        assert_parse(
            name,
            Entry::File,
            &input,
            &[diag(
                Code::S097,
                at(&input, entry, 0),
                entry,
                &format!(
                    "`{entry}` can't stand in head, which holds fields and meta(…) and link(…) lines"
                ),
                "Write a field, like title: …, or a meta(…) or link(…) line.",
            )],
        );
    }
}
