//! A `<` in the text of an element that starts neither a tag nor a comment (Language specification
//! → Markup → Text, rule 1): one error at the `<`, whose fix shows the person's own text with the
//! `<` written as `&lt;`.

use laros_diagnostics::Code;
use laros_syntax::{Mode, SyntaxKind};

use crate::{LexDiag, ldiag, lex_all_in_mode, lex_diags, tok};

/// The error at byte `at` of an input, whose fix ends with `example`.
fn stray(at: usize, example: &str) -> LexDiag {
    ldiag(
        Code::S015,
        at..at + 1,
        "<",
        "a < in text always starts a tag or a comment, and this one starts neither",
        &format!("Write &lt; for the character{example}."),
    )
    .safe("&lt;")
}

#[test]
fn a_less_than_in_text_shows_the_persons_own_text_in_its_fix() {
    for (input, before, after, example) in [
        ("a < b", "a ", " b", ": a &lt; b"),
        ("I <3 you", "I ", "3 you", ": I &lt;3 you"),
        ("a <= b", "a ", "= b", ": a &lt;= b"),
        ("a <", "a ", "", ": a &lt;"),
        ("< b", "", " b", ": &lt; b"),
        ("<", "", "", ""),
        // Only the text of its own line is shown.
        (
            "one\nif a < b\r\ntwo",
            "one\nif a ",
            " b\r\ntwo",
            ": if a &lt; b",
        ),
        // Text too long to show is cut at a word.
        (
            "all the numbers that are < the largest of the numbers here",
            "all the numbers that are ",
            " the largest of the numbers here",
            ": numbers that are &lt; the largest of the",
        ),
        ("größer < ü", "größer ", " ü", ": größer &lt; ü"),
    ] {
        let (items, errors) = lex_all_in_mode(Mode::Content, input);
        let expected: Vec<_> = [before, "<", after]
            .into_iter()
            .filter(|text| !text.is_empty())
            .map(|text| tok(SyntaxKind::MARKUP_TEXT, text, false))
            .collect();
        assert_eq!(items, expected, "of {input:?}");
        assert_eq!(
            lex_diags(input, &errors),
            [stray(before.len(), example)],
            "of {input:?}"
        );
    }
}

#[test]
fn each_less_than_in_a_text_is_an_error_of_its_own() {
    let input = "a < b < c";
    let (items, errors) = lex_all_in_mode(Mode::Content, input);
    assert_eq!(
        items,
        ["a ", "<", " b ", "<", " c"].map(|text| tok(SyntaxKind::MARKUP_TEXT, text, false))
    );
    assert_eq!(
        lex_diags(input, &errors),
        [stray(2, ": a &lt; b"), stray(6, ": b &lt; c")]
    );
}

#[test]
fn a_less_than_written_as_a_character_reference_is_text() {
    for input in ["a &lt; b", "a &#60; b", "a > b >= c"] {
        let (items, errors) = lex_all_in_mode(Mode::Content, input);
        assert_eq!(
            items,
            [tok(SyntaxKind::MARKUP_TEXT, input, false)],
            "of {input:?}"
        );
        assert_eq!(lex_diags(input, &errors), [], "of {input:?}");
    }
}
