//! "A `\` in front of an `@`, a `{` or a `}` writes the sign itself, in text and in a quoted attribute
//! value. It's the one escape there" (Language specification → Markup → Modes → Back to code with @, rule 8).
//! "An escape is one text token, wherever it stands" (Compiler → 10. The front end → The parser → Where the
//! grammar alone can't choose).

use laros_syntax::{Mode, SyntaxKind};

use crate::{StreamItem, lex_all_in_mode, tok};

/// Page text and a quoted value's text, with the kind of their text.
const TEXTS: [(Mode, SyntaxKind); 2] = [
    (Mode::Content, SyntaxKind::MARKUP_TEXT),
    (Mode::AttrText, SyntaxKind::ATTR_TEXT),
];

/// Asserts that `input`, read in `mode`, is exactly `expected`, with no error.
#[track_caller]
fn assert_lexes(mode: Mode, input: &str, expected: &[StreamItem<'_>]) {
    let (items, errors) = lex_all_in_mode(mode, input);
    assert_eq!(items, expected, "of {input:?} in {mode:?}");
    assert_eq!(errors, [], "of {input:?} in {mode:?}");
}

/// Asserts that all of `input` is text in exactly these pieces, in a page and in a quoted value.
#[track_caller]
fn assert_text(input: &str, pieces: &[&str]) {
    assert_eq!(pieces.concat(), input);
    for (mode, kind) in TEXTS {
        let expected: Vec<_> = pieces.iter().map(|text| tok(kind, text, false)).collect();
        assert_lexes(mode, input, &expected);
    }
}

#[test]
fn an_escape_is_a_token_of_its_own() {
    for (input, pieces) in [
        ("\\{", &["\\{"][..]),
        ("\\}", &["\\}"]),
        ("\\@", &["\\@"]),
        ("a \\{b\\} c", &["a ", "\\{", "b", "\\}", " c"]),
        ("\\{\\}", &["\\{", "\\}"]),
        ("\\@\\{\\@", &["\\@", "\\{", "\\@"]),
        ("ü\\{ü", &["ü", "\\{", "ü"]),
        ("a\\@b.com", &["a", "\\@", "b.com"]),
        ("$\\{a\\}", &["$", "\\{", "a", "\\}"]),
        ("@\\{", &["@", "\\{"]),
        ("@@\\{", &["@@", "\\{"]),
        // What it would open without the `\` is text behind it.
        ("\\@{a} b", &["\\@", "{a} b"]),
        ("\\@if (a) {", &["\\@", "if (a) {"]),
        ("\\@@", &["\\@", "@"]),
    ] {
        assert_text(input, pieces);
    }
}

/// "Two `\` in front of a sign write one. In a longer row each two write one, and one that's left over
/// belongs to the sign", so a row is one token, with the sign in it if that's its own.
#[test]
fn a_row_of_backslashes_in_front_of_a_sign_is_one_token() {
    for count in 1..=6 {
        for sign in ["@", "{", "}"] {
            for (before, after) in [("", ""), ("a", "b"), ("\\ ", " \\")] {
                let row = "\\".repeat(count);
                let input = format!("{before}{row}{sign}{after}");
                let with_sign = format!("{row}{sign}");
                let behind = format!("{sign}{after}");
                let pieces = if count % 2 == 1 {
                    [before, &with_sign, after]
                } else {
                    [before, &row, &behind]
                };
                let pieces: Vec<&str> = pieces.into_iter().filter(|it| !it.is_empty()).collect();
                assert_text(&input, &pieces);
            }
        }
    }
}

#[test]
fn an_insertion_behind_an_even_row_of_backslashes_opens() {
    for (mode, kind) in TEXTS {
        for row in ["\\\\", "\\\\\\\\"] {
            assert_lexes(
                mode,
                &format!("a{row}@{{b"),
                &[
                    tok(kind, "a", false),
                    tok(kind, row, false),
                    tok(SyntaxKind::AT_BRACE, "@{", false),
                    tok(kind, "b", false),
                ],
            );
        }
        for before in ["@", "@@", "\\@"] {
            assert_lexes(
                mode,
                &format!("{before}@{{b"),
                &[
                    tok(kind, before, false),
                    tok(SyntaxKind::AT_BRACE, "@{", false),
                    tok(kind, "b", false),
                ],
            );
        }
    }
}

/// Whether a bare brace is a mistake is for the parser to tell, which knows what's around it.
#[test]
fn any_other_backslash_and_a_bare_brace_stay_in_the_text_around_them() {
    for input in [
        "\\",
        "a \\ b",
        "\\n",
        "C:\\dir\\",
        "\\\\",
        "\\\\server\\a",
        "\\d+",
        "\\ {",
        "\\ @",
        "\\(",
        "\\$",
        "\\ü",
        "{a}",
        "a } b { c",
        "{{ a }}",
        "@@",
    ] {
        assert_text(input, &[input]);
    }
}

/// A line's end is a piece's end only in a quoted value, whose lines the parser puts together.
#[test]
fn an_escape_beside_a_line_break_is_a_token_of_its_own_too() {
    let text = |text| tok(SyntaxKind::MARKUP_TEXT, text, false);
    assert_lexes(
        Mode::Content,
        "a\n\\{\r\n\\}\\\n{",
        &[
            text("a\n"),
            text("\\{"),
            text("\r\n"),
            text("\\}"),
            text("\\\n{"),
        ],
    );
}

/// A quoted value holds "any characters up to the closing `"`" (Markup → Attributes), so a `\` in front of
/// one is text.
#[test]
fn a_backslash_before_the_closing_quote_is_text() {
    for (input, pieces) in [
        ("\\\"", &["\\"][..]),
        ("C:\\dir\\\\\"", &["C:\\dir\\\\"]),
        ("\\{\\\"", &["\\{", "\\"]),
        ("\\\\{\\\"", &["\\\\", "{\\"]),
    ] {
        let mut expected: Vec<_> = pieces
            .iter()
            .map(|text| tok(SyntaxKind::ATTR_TEXT, text, false))
            .collect();
        expected.push(tok(SyntaxKind::STRING_CLOSE, "\"", false));
        assert_lexes(Mode::AttrText, input, &expected);
    }
}
