//! A string's sign for a value, `${`, in the text of an attribute: "a `${` is given as" the `@{` that opens a
//! hole there, "with its error" (Compiler → 10. The front end → The lexers → Eight modes).

use laros_diagnostics::{Arg, Code, NoteId};
use laros_syntax::Mode;
use laros_syntax::SyntaxKind::{self, AT_BRACE, ATTR_TEXT, STRING_CLOSE};

use crate::{LexDiag, StreamItem, ldiag, lex_all_in_mode, lex_diags, tok};

/// `S193` at byte `start`, by the names of its two lines of help. The texts are in the parser's tests.
fn wrong_sign(start: usize, help: [NoteId; 2]) -> LexDiag {
    let args = help.map(|line| Arg::Note(line, [].into()));
    let (message, fix) = (Code::S193.message(&args), Code::S193.fix(&args));
    ldiag(Code::S193, start..start + 2, "${", &message, &fix)
}

fn in_an_attribute(start: usize) -> LexDiag {
    let help = [NoteId::InsertInAnAttribute, NoteId::DollarAndBraceAsText];
    wrong_sign(start, help).not_safe("@{")
}

/// The same behind a `\`, where nothing is written for it.
fn behind_a_backslash(start: usize) -> LexDiag {
    let help = [NoteId::DollarAndBraceAsText, NoteId::InsertBehindABackslash];
    wrong_sign(start, help)
}

/// Asserts the whole stream of `input`, an attribute's text and what follows it, and its errors. The code of
/// a hole is text here, since only the parser changes the mode.
#[track_caller]
fn assert_lexes(input: &str, expected: &[(SyntaxKind, &str)], errors: &[LexDiag]) {
    let (items, found) = lex_all_in_mode(Mode::AttrText, input);
    let expected: Vec<StreamItem<'_>> = expected
        .iter()
        .map(|&(kind, text)| tok(kind, text, false))
        .collect();
    assert_eq!(items, expected, "{input:?}");
    assert_eq!(lex_diags(input, &found), errors, "{input:?}");
}

#[test]
fn both_signs_open_a_hole_of_an_attributes_text_and_a_strings_has_the_error() {
    assert_lexes(
        "/a/${b}@{c} $${d}@@${e}\"",
        &[
            (ATTR_TEXT, "/a/"),
            (AT_BRACE, "${"),
            (ATTR_TEXT, "b}"),
            (AT_BRACE, "@{"),
            (ATTR_TEXT, "c} $"),
            (AT_BRACE, "${"),
            (ATTR_TEXT, "d}@@"),
            (AT_BRACE, "${"),
            (ATTR_TEXT, "e}"),
            (STRING_CLOSE, "\""),
        ],
        &[in_an_attribute(3), in_an_attribute(13), in_an_attribute(19)],
    );
}

/// A `$` is no sign that a `\` writes, so a row of them stays in the text, however many there are. The quick
/// fix's `@` would be one.
#[test]
fn a_strings_sign_behind_a_backslash_opens_a_hole_and_has_no_quick_fix() {
    for count in 1..=4 {
        for before in ["", "a", "@"] {
            let text = format!("{before}{}", "\\".repeat(count));
            assert_lexes(
                &format!("{text}${{b}}\""),
                &[
                    (ATTR_TEXT, &text),
                    (AT_BRACE, "${"),
                    (ATTR_TEXT, "b}"),
                    (STRING_CLOSE, "\""),
                ],
                &[behind_a_backslash(text.len())],
            );
        }
    }
}

#[test]
fn an_at_sign_or_a_dollar_that_opens_no_hole_is_text_of_an_attribute() {
    for text in [
        "@", "$", "a@", "a$", "@$", "$@", "$$", "a@b.com", "$5", "@ {a}", "$ {a}", "{'a': 1}",
        "{@a}", "{$a}",
    ] {
        let input = format!("{text}\"");
        let expected = [(ATTR_TEXT, text), (STRING_CLOSE, "\"")];
        assert_lexes(&input, &expected, &[]);
        assert_lexes(text, &expected[..1], &[]);
    }
}
