//! JavaScript's sign for a value, `${`, in a string, in page text and in the text of an attribute: "a `${` is
//! given as" the `@{` that opens a hole there, "with its error" (Compiler → 10. The front end → The lexers →
//! Eight modes).

use laros_diagnostics::{Arg, Code, NoteId};
use laros_syntax::Mode;
use laros_syntax::SyntaxKind::{
    self, AT_BRACE, ATTR_TEXT, EOF, MARKUP_TEXT, MULTILINE_STRING_CLOSE, STRING_CLOSE,
    STRING_ESCAPE, STRING_TEXT,
};

use crate::{LexDiag, StreamItem, ldiag, lex_all_in_mode, lex_diags, tok};

/// What closes a text: the kind of the token, and the token.
type Close = (SyntaxKind, &'static str);

/// Each kind of text that a hole can stand in, with the kind of its tokens and what closes it.
const TEXTS: [(Mode, SyntaxKind, Close); 4] = [
    (Mode::AttrText, ATTR_TEXT, (STRING_CLOSE, "\"")),
    (Mode::StringSingle, STRING_TEXT, (STRING_CLOSE, "\"")),
    (
        Mode::StringMulti,
        STRING_TEXT,
        (MULTILINE_STRING_CLOSE, "\"\"\""),
    ),
    // A page's text goes on to its closing tag, which isn't read here.
    (Mode::Content, MARKUP_TEXT, (EOF, "")),
];

/// `S193` at byte `start`, by the names of its two notes for the help. The texts are in the parser's tests.
fn wrong_sign(start: usize, help: [NoteId; 2]) -> LexDiag {
    let args = help.map(|line| Arg::Note(line, [].into()));
    let (message, fix) = (Code::S193.message(&args), Code::S193.fix(&args));
    ldiag(Code::S193, start..start + 2, "${", &message, &fix)
}

/// The error of the sign, wherever it stands.
pub(crate) fn dollar_sign(start: usize) -> LexDiag {
    let help = [NoteId::InsertWithAnAtSign, NoteId::DollarAndBraceAsText];
    wrong_sign(start, help).not_safe("@{")
}

/// The same behind a `\` on a page or in an attribute's quotes, where nothing is written for it.
fn behind_a_backslash(start: usize) -> LexDiag {
    let help = [NoteId::DollarAndBraceAsText, NoteId::InsertBehindABackslash];
    wrong_sign(start, help)
}

/// Asserts the whole stream of `input`, read in `mode`, and its errors. The code of a hole is text here,
/// since only the parser changes the mode.
#[track_caller]
fn assert_lexes(mode: Mode, input: &str, expected: &[(SyntaxKind, &str)], errors: &[LexDiag]) {
    let (items, found) = lex_all_in_mode(mode, input);
    let expected: Vec<StreamItem<'_>> = expected
        .iter()
        .filter(|(_, text)| !text.is_empty())
        .map(|&(kind, text)| tok(kind, text, false))
        .collect();
    assert_eq!(items, expected, "{input:?} in {mode:?}");
    assert_eq!(lex_diags(input, &found), errors, "{input:?} in {mode:?}");
}

#[test]
fn both_signs_open_a_hole_in_every_text_and_javascripts_has_the_error() {
    for (mode, kind, close) in TEXTS {
        // The `}` of a hole would be a bare one on a page, so the holes are left open here.
        assert_lexes(
            mode,
            &format!("/a/${{b @{{c $${{d @@${{e{}", close.1),
            &[
                (kind, "/a/"),
                (AT_BRACE, "${"),
                (kind, "b "),
                (AT_BRACE, "@{"),
                (kind, "c $"),
                (AT_BRACE, "${"),
                (kind, "d @@"),
                (AT_BRACE, "${"),
                (kind, "e"),
                close,
            ],
            &[dollar_sign(3), dollar_sign(12), dollar_sign(18)],
        );
    }
}

/// A `$` is no sign that a `\` writes, so a row of them stays in the text, however many there are. The quick
/// fix's `@` would be one.
#[test]
fn a_dollar_sign_behind_a_backslash_opens_a_hole_and_has_no_quick_fix() {
    for (mode, kind, close) in [TEXTS[0], TEXTS[3]] {
        for count in 1..=4 {
            for before in ["", "a", "@"] {
                let text = format!("{before}{}", "\\".repeat(count));
                assert_lexes(
                    mode,
                    &format!("{text}${{b{}", close.1),
                    &[(kind, &text), (AT_BRACE, "${"), (kind, "b"), close],
                    &[behind_a_backslash(text.len())],
                );
            }
        }
    }
}

/// In a string `\\` is an escape wherever it stands, so the sign behind it is one like any other.
#[test]
fn a_dollar_sign_behind_the_escape_of_a_backslash_opens_a_hole_of_a_string() {
    for (mode, kind, close) in [TEXTS[1], TEXTS[2]] {
        assert_lexes(
            mode,
            &format!("a\\\\${{b}}\\@${{c}}{}", close.1),
            &[
                (kind, "a"),
                (STRING_ESCAPE, "\\\\"),
                (AT_BRACE, "${"),
                (kind, "b}"),
                (STRING_ESCAPE, "\\@"),
                (AT_BRACE, "${"),
                (kind, "c}"),
                close,
            ],
            &[dollar_sign(3), dollar_sign(9)],
        );
    }
}

#[test]
fn a_dollar_sign_that_opens_no_hole_is_text_everywhere() {
    for (mode, kind, close) in TEXTS {
        for text in ["$", "a$", "$$", "$@", "@$", "$5", "$a", "$(a)", "5 $"] {
            let expected = [(kind, text), close];
            assert_lexes(mode, &format!("{text}{}", close.1), &expected, &[]);
        }
    }
}

#[test]
fn a_brace_with_no_sign_right_before_it_is_text_between_quotes() {
    for (mode, kind, close) in &TEXTS[..3] {
        for text in [
            "@", "a@", "a@b.com", "@ {a}", "$ {a}", "{'a': 1}", "{@a}", "{$a}", "{a}$", "{a}@",
        ] {
            let expected = [(*kind, text), *close];
            assert_lexes(*mode, &format!("{text}{}", close.1), &expected, &[]);
        }
    }
}
