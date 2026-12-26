//! What the line below a record literal's field starts with. "Where a line break separates the
//! items, rule 2 holds between them as it does between statements: a line that starts with `-` below
//! a complete field of a record literal is the same error" (Language specification → Lexical
//! structure → Statements and line breaks). Any other line that goes on from a value goes on from
//! the field's, and one that starts a value is no field.

use laros_diagnostics::{
    NoteId,
    messages::{S017, S020},
};
use laros_syntax::SyntaxKind;

use crate::reads_as::assert_goes_on;
use crate::{Diag, Entry, assert_parse, at, diag, minus_below};

/// The error at the `-` at its `nth` place in `input`, where the line can't be a value of its own.
fn starts_with_minus(input: &str, nth: usize) -> Diag {
    minus_below(input, nth, S017::BelowAField {})
}

/// The error at `found`, where a field's name goes.
fn no_field(input: &str, found: &str, nth: usize) -> Diag {
    diag(
        S020 {
            expected: NoteId::AName,
            found: NoteId::Quoted.with([found]),
            fix: NoteId::AddHere.with([NoteId::AName]),
        },
        at(input, found, nth),
        found,
    )
}

#[test]
fn a_line_that_goes_on_from_a_fields_value_is_the_fields() {
    for (first, second) in [
        ("x = Todo {\n  a: b", ".c()\n  + d\n  e: 1\n}"),
        ("x = Todo {\n  a: b", "?? c\n  e: 1\n}"),
        ("x = Todo {\n  a: 1 +", "- c\n  d: 1\n}"),
        ("x = Todo {\n  a:", "- c\n  b: 1\n}"),
        ("x = Todo {\n  a: c", "?\n  b: 1\n}"),
        ("x = Todo {\n  a: f(b", "- c)\n  d: 1\n}"),
        ("x = Todo {\n  a: [b", "- c]\n  d: 1\n}"),
        ("x = Todo {\n  a: { \"k\": b", "- c }\n  d: 1\n}"),
        // A map's entries are separated by commas alone, bare names as keys too.
        ("x = {\n  a: b", "- c,\n  \"b\": 1\n}"),
    ] {
        assert_goes_on(Entry::Body, first, second);
    }
}

/// `a: c ?` above `b: 1` is a `?` of its own and a field, though a `:` follows.
#[test]
fn a_question_mark_at_the_end_of_a_field_or_an_entry_is_no_ternary() {
    assert_parse(
        "a_question_mark_at_a_fields_end",
        Entry::Body,
        "x = Todo {\n  a: c ?\n  b: 1\n}\nx = Todo {\n  a: c()?\n  b: 1\n}\n",
        &[],
    );
    assert_parse(
        "a_question_mark_below_an_entry_of_a_config",
        Entry::File,
        concat!(
            "config {\n",
            "  n: a()\n",
            "  ?\n",
            "  p: a() ?\n",
            "  q {\n",
            "    r: a()\n",
            "    ?\n",
            "    s: 1\n",
            "  }\n",
            "}\n",
        ),
        &[],
    );
}

#[test]
fn each_line_that_starts_with_a_minus_below_a_field_is_one_error_and_the_next_field_stays() {
    for (name, input, errors, quick_fixes) in [
        (
            "two_lines_with_a_minus_below_a_field",
            "x = Todo {\n  a: b\n  - c\n  - d\n  e: 1\n}\ny = 1\n",
            2,
            1,
        ),
        // The line above can't end in a `-` that nothing follows.
        (
            "a_minus_alone_below_a_field",
            "x = Todo {\n  a: b\n  -\n  e: 1\n}\ny = 1\n",
            1,
            0,
        ),
        (
            "a_minus_below_a_fields_lambda",
            "x = Todo {\n  a: () => b\n  - c\n  e: 1\n}\ny = 1\n",
            1,
            1,
        ),
    ] {
        let mut expected: Vec<Diag> = (0..errors)
            .map(|nth| starts_with_minus(input, nth))
            .collect();
        // Behind the line above, a second `-` would only wait for that line's own to be moved.
        for below in &mut expected[quick_fixes..] {
            (below.not_safe, below.over) = (None, None);
        }
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 2, "{input}");
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input}");
    }
}

/// After a `,` or a `;` the field above has ended, so nothing could subtract from it.
#[test]
fn a_line_that_starts_with_a_minus_below_a_separator_is_no_field() {
    for (name, input) in [
        (
            "a_minus_below_a_fields_comma",
            "x = Todo {\n  a: b,\n  - c\n}\ny = 1\n",
        ),
        (
            "a_minus_below_a_fields_semicolon",
            "x = Todo {\n  a: b;\n  - c\n}\ny = 1\n",
        ),
    ] {
        let checked = assert_parse(name, Entry::Body, input, &[no_field(input, "-", 0)]);
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input}");
    }
}

/// Neither a `(` nor a `[` goes on from a complete line.
#[test]
fn a_value_on_the_line_below_a_field_is_one_error_and_the_next_field_stays() {
    for (name, line, found) in [
        ("parentheses_below_a_field", "(c)", "("),
        ("a_list_below_a_field", "[c]", "["),
        (
            "a_types_word_in_angle_brackets_below_a_field",
            "<string>",
            "<",
        ),
    ] {
        let input = format!("x = Todo {{\n  a: b\n  {line}\n  d: 1\n}}\ny = 1\n");
        let checked = assert_parse(name, Entry::Body, &input, &[no_field(&input, found, 0)]);
        assert_eq!(checked.count(SyntaxKind::RECORD_FIELD), 2, "{input}");
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2, "{input}");
    }
}
