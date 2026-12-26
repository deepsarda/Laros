//! A string in single quotes or backticks is one token and one error (Language specification → Lexical
//! structure → Literals → Strings, rule 1). `laros fix` writes the double-quoted string with the same text,
//! and leaves alone what it can't be sure of.

use laros_diagnostics::{NoteId, messages::S006};
use laros_syntax::{Mode, SyntaxKind};

use crate::{ldiag, lex_all_in_mode, lex_diags, tok, triv};

/// Strings, and what the quick fix writes for each, if there's one.
const STRINGS: [(&str, Option<&str>); 17] = [
    ("'hi'", Some(r#""hi""#)),
    ("''", Some(r#""""#)),
    (r#"'say "hi"'"#, Some(r#""say \"hi\"""#)),
    (r"'it\'s'", Some(r#""it's""#)),
    (r#"'a\"b'"#, Some(r#""a\"b""#)),
    (r"'a\n\r\t\\'", Some(r#""a\n\r\t\\""#)),
    (r"'\x41\xe9'", Some(r#""\u{41}\u{E9}""#)),
    ("'@{name}'", Some(r#""@{name}""#)),
    ("`a ${b} c`", Some(r#""a @{b} c""#)),
    ("`$5 {a} $${b.c(1)}`", Some(r#""$5 {a} $@{b.c(1)}""#)),
    // In single quotes, a `${` can be text too, so it stays, and has its own error after the quick fix.
    ("'${x}'", Some(r#""${x}""#)),
    // Escapes that Laros doesn't have, and an octal number.
    (r"'\u0041'", None),
    (r"'\d'", None),
    (r"'\101'", None),
    // Code that is JavaScript's too.
    ("`a ${`b`} c`", None),
    // Nothing closes these on their line.
    ("'open", None),
    ("`open", None),
];

#[test]
fn a_string_in_single_quotes_or_backticks_is_one_token_and_one_error() {
    for (string, right) in STRINGS {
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
        let words = if string.starts_with('`') {
            NoteId::Backticks
        } else {
            NoteId::SingleQuotes
        };
        let mut error = ldiag(S006::Quotes { words }, 0..string.len(), string);
        if let Some(right) = right {
            error = error.safe(right);
        }
        assert_eq!(lex_diags(&input, &errors), [error]);
    }
}

#[test]
fn a_name_before_a_string_in_single_quotes_is_a_token_of_its_own() {
    for name in ["name", "x", "f"] {
        let input = format!("{name}'hi'");
        let (items, errors) = lex_all_in_mode(Mode::Code, &input);
        assert_eq!(
            items,
            [
                tok(SyntaxKind::NAME, name, false),
                tok(SyntaxKind::BAD_STRING, "'hi'", false),
            ]
        );
        let words = NoteId::SingleQuotes;
        let quotes = ldiag(S006::Quotes { words }, name.len()..input.len(), "'hi'");
        assert_eq!(lex_diags(&input, &errors), [quotes.safe("\"hi\"")]);
    }
}
