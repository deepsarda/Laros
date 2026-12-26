//! A `<` in the text of an element that starts neither a tag nor a comment (Language specification
//! → Markup → Text, rule 1): one error at the `<`, whose quick fix writes `&lt;`. One with a space behind it
//! may be a tag that was meant, too.

use laros_diagnostics::messages::S015;
use laros_syntax::{Mode, SyntaxKind};

use crate::{LexDiag, ldiag, lex_all_in_mode, lex_diags, tok};

/// The error at byte `at` of `input`.
fn stray(input: &str, at: usize) -> LexDiag {
    if input[at + 1..].starts_with(char::is_whitespace) {
        ldiag(S015::Space {}, at..at + 1, "<").not_safe("&lt;")
    } else {
        ldiag(S015::Sign {}, at..at + 1, "<").safe("&lt;")
    }
}

#[test]
fn a_less_than_in_text_is_one_error_that_writes_it_as_an_entity() {
    for (input, before, after) in [
        ("a < b", "a ", " b"),
        ("I <3 you", "I ", "3 you"),
        ("a <= b", "a ", "= b"),
        ("a <", "a ", ""),
        ("< b", "", " b"),
        ("<", "", ""),
        ("one\nif a < b\r\ntwo", "one\nif a ", " b\r\ntwo"),
        ("größer < ü", "größer ", " ü"),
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
            [stray(input, before.len())],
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
        [stray(input, 2), stray(input, 6)]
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
