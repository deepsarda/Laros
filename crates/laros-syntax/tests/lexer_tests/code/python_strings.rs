//! Python's strings in single quotes with a letter before them, like `f'hi {name}'`: one error over
//! the letter and the string, whose edit is the double-quoted string with the same value (Language
//! specification → Lexical structure → Literals → Strings, rule 1; API reference → 3.10 JavaScript
//! globals and what replaces them). What only Python reads as it's meant gets no edit.

use laros_diagnostics::{
    Message, NoteId,
    messages::{S006, S043, S044, S045},
};
use laros_syntax::{Mode, SyntaxKind};

use crate::{ldiag, lex_all_in_mode, lex_diags, tok, triv};

/// `string` alone is one token and one error, `expected` with the message every such string has.
#[track_caller]
fn assert_one_error(string: &str, message: impl Into<Message>, rewrite: Option<&str>) {
    println!("{string}");
    let input = format!("{string}\nx");
    let (items, errors) = lex_all_in_mode(Mode::Code, &input);
    assert_eq!(
        items,
        [
            tok(SyntaxKind::BAD_STRING, string, false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::NAME, "x", true),
        ]
    );
    let error = ldiag(message, 0..string.len(), string);
    let error = match rewrite {
        Some(laros) => error.safe(laros),
        None => error,
    };
    assert_eq!(lex_diags(&input, &errors), [error]);
}

#[test]
fn a_python_string_in_single_quotes_is_rewritten_as_the_string_with_its_value() {
    for (string, laros) in [
        ("f'hi {name}'", r#""hi @{name}""#),
        ("F'{a}{b.c}'", r#""@{a}@{b.c}""#),
        ("f'{ n + 1 }'", r#""@{ n + 1 }""#),
        ("f'hi'", r#""hi""#),
        ("f''", r#""""#),
        // Two braces are one of the text.
        ("f'{{n}} is {n}'", r#""{n} is @{n}""#),
        // Python's `$` is text, and Laros's needs its `\` before a brace.
        ("f'${{n}}'", r#""$\{n\}""#),
        (r#"f'say "{name}"'"#, r#""say \"@{name}\"""#),
        (r"f'it\'s {name}\n'", r#""it's @{name}\n""#),
        // A raw string's `\` is a character of the text.
        (r"r'\d+'", r#""\\d+""#),
        (r"R'a\'b'", r#""a\\'b""#),
        (r"b'a\n'", r#""a\n""#),
        // Only an `f` has holes.
        ("b'{a}'", r#""{a}""#),
        ("f'a {{'", r#""a {""#),
        (r"f'\x41b\u0042'", r#""\u{41}b\u{42}""#),
        (r"f'\U0001F600'", r#""\u{1F600}""#),
        (r"f'\0 \a\v'", r#""\0 \u{7}\u{B}""#),
    ] {
        let message = S006 {
            found: string,
            words: NoteId::SingleQuotes,
            right: laros,
        };
        assert_one_error(string, message, Some(laros));
    }
}

/// Text in the holes that Laros doesn't read, or reads as something else.
#[test]
fn code_that_only_python_reads_is_left_to_the_writer() {
    for string in [
        "f'{n:.2f}'",
        "f'{n!r}'",
        "f'{n=}'",
        "f'{}'",
        "f'{ }'",
        "f'{a if b else c}'",
        "f'{not a}'",
        "f'{a and b}'",
        "f'{None}'",
        "f'{names[\"a\"]}'",
        "f'{names['a']}'",
        "f'{ {1, 2} }'",
        "f'closed }'",
    ] {
        assert_one_error(
            string,
            S045 {
                found: string,
                words: NoteId::SingleQuotes,
            },
            None,
        );
    }
}

#[test]
fn an_escape_that_laros_has_no_form_for_gets_no_edit() {
    for string in [
        r"f'\d{n}'",
        r"f'\101'",
        r"f'\01'",
        r"f'\N{DASH}'",
        r"b'\xff'",
    ] {
        assert_one_error(
            string,
            S044 {
                found: string,
                words: NoteId::SingleQuotes,
            },
            None,
        );
    }
}

#[test]
fn a_python_string_left_open_ends_with_its_line() {
    for string in [
        "f'hi {name}",
        "f'",
        r"r'a\'",
        "f'hi {names['a']}",
        // The quote is still in the hole.
        "f'hi {name'",
    ] {
        assert_one_error(
            string,
            S043 {
                found: string,
                words: NoteId::SingleQuotes,
                or: "",
            },
            None,
        );
    }
}

/// Only one of Python's letters, straight before the quote, belongs to the string.
#[test]
fn a_name_before_a_string_in_single_quotes_is_a_token_of_its_own() {
    for (name, space) in [("name", ""), ("x", ""), ("xf", ""), ("f1", ""), ("f", " ")] {
        println!("{name}{space}'hi'");
        let input = format!("{name}{space}'hi'");
        let (items, errors) = lex_all_in_mode(Mode::Code, &input);
        let mut expected = vec![tok(SyntaxKind::NAME, name, false)];
        if !space.is_empty() {
            expected.push(triv(SyntaxKind::WHITESPACE, space));
        }
        expected.push(tok(SyntaxKind::BAD_STRING, "'hi'", false));
        assert_eq!(items, expected);
        let start = name.len() + space.len();
        assert_eq!(
            lex_diags(&input, &errors),
            [ldiag(
                S006 {
                    found: "'hi'",
                    words: NoteId::SingleQuotes,
                    right: "\"hi\""
                },
                start..input.len(),
                "'hi'"
            )
            .safe("\"hi\"")]
        );
    }
}
