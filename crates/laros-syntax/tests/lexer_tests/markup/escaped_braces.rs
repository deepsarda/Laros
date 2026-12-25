//! "For a brace that's meant to be seen, write `\{` or `\}`. Any other `\` is text" (Language
//! specification → Markup → Text, rule 1). Each of the two is a token of its own, as `@@` is, and in a
//! quoted attribute value, where braces are text, neither is.

use laros_syntax::{Mode, SyntaxKind};

use crate::{lex_all_in_mode, tok};

/// Asserts that all of `input`, read in `mode`, is text in exactly these pieces, with no error.
#[track_caller]
fn assert_text(mode: Mode, kind: SyntaxKind, input: &str, pieces: &[&str]) {
    assert_eq!(pieces.concat(), input);
    let (items, errors) = lex_all_in_mode(mode, input);
    let expected: Vec<_> = pieces.iter().map(|text| tok(kind, text, false)).collect();
    assert_eq!(items, expected, "of {input:?}");
    assert_eq!(errors, [], "of {input:?}");
}

#[test]
fn an_escaped_brace_in_page_text_is_a_token_of_its_own() {
    for (input, pieces) in [
        ("\\{", &["\\{"][..]),
        ("\\}", &["\\}"]),
        ("a \\{b\\} c", &["a ", "\\{", "b", "\\}", " c"]),
        ("\\{\\}", &["\\{", "\\}"]),
        ("ü\\{ü", &["ü", "\\{", "ü"]),
        ("a\n\\{\r\n\\}", &["a\n", "\\{", "\r\n", "\\}"]),
        ("@@\\{", &["@@", "\\{"]),
        // Only the last `\` is the brace's.
        ("\\\\{", &["\\", "\\{"]),
        ("\\\\\\}", &["\\\\", "\\}"]),
    ] {
        assert_text(Mode::Content, SyntaxKind::MARKUP_TEXT, input, pieces);
    }
}

/// Whether a bare brace is a mistake is for the parser to tell, which knows the element around it.
#[test]
fn any_other_backslash_and_a_bare_brace_stay_in_the_text_around_them() {
    for input in [
        "\\",
        "a \\ b",
        "\\n",
        "C:\\dir\\",
        "\\\\",
        "\\ {",
        "\\(",
        "\\ü",
        "{a}",
        "a } b { c",
        "{{ a }}",
    ] {
        assert_text(Mode::Content, SyntaxKind::MARKUP_TEXT, input, &[input]);
    }
}

#[test]
fn a_backslash_and_braces_in_a_quoted_value_stay_in_its_text() {
    for input in ["\\{", "\\}", "\\{a\\}", "{a}", "a\\b", "\\\\{", "{ \\n }"] {
        let closed = format!("{input}\"");
        let (items, errors) = lex_all_in_mode(Mode::AttrText, &closed);
        let expected = [
            tok(SyntaxKind::ATTR_TEXT, input, false),
            tok(SyntaxKind::STRING_CLOSE, "\"", false),
        ];
        assert_eq!(items, expected, "of {closed:?}");
        assert_eq!(errors, [], "of {closed:?}");
    }
}
