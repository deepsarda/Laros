//! A string's sign for a value, `${`, in the text of an attribute: "a `${` is given as" the `@{` that opens a
//! hole there, "with its error" (Compiler → 10. The front end → The lexers → Eight modes).

use laros_diagnostics::{Arg, Code, NoteId};
use laros_syntax::Mode;
use laros_syntax::SyntaxKind::{self, AT_BRACE, ATTR_TEXT, STRING_CLOSE};

use crate::{LexDiag, StreamItem, ldiag, lex_all_in_mode, lex_diags, tok};

/// `S193` at byte `start`, by the name of its first line. The texts are in the parser's tests.
fn wrong_sign(start: usize, note: NoteId, right: &str) -> LexDiag {
    let args = [Arg::Note(note, [].into())];
    let (message, fix) = (Code::S193.message(&args), Code::S193.fix(&args));
    ldiag(Code::S193, start..start + 2, "${", &message, &fix).not_safe(right)
}

fn in_an_attribute(start: usize) -> LexDiag {
    wrong_sign(start, NoteId::InsertInAnAttribute, "@{")
}

/// The same behind an `@` that isn't written twice yet.
fn after_an_at_sign(start: usize) -> LexDiag {
    wrong_sign(start, NoteId::InsertAfterAnAtSign, "@@{")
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
            (ATTR_TEXT, "d}"),
            (ATTR_TEXT, "@@"),
            (AT_BRACE, "${"),
            (ATTR_TEXT, "e}"),
            (STRING_CLOSE, "\""),
        ],
        &[in_an_attribute(3), in_an_attribute(13), in_an_attribute(19)],
    );
}

/// "`@@` writes one `@`", so whether the last `@` in front of a `${` is still a lone one depends on how
/// many there are.
#[test]
fn a_strings_sign_behind_an_odd_number_of_at_signs_is_written_with_one_more() {
    for (count, is_lone) in [
        (0, false),
        (1, true),
        (2, false),
        (3, true),
        (4, false),
        (5, true),
    ] {
        for before in ["", "a", "a "] {
            let input = format!("{before}{}${{b}}\"", "@".repeat(count));
            let (_, found) = lex_all_in_mode(Mode::AttrText, &input);
            let start = before.len() + count;
            let error = if is_lone {
                after_an_at_sign(start)
            } else {
                in_an_attribute(start)
            };
            assert_eq!(lex_diags(&input, &found), [error], "{input:?}");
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
