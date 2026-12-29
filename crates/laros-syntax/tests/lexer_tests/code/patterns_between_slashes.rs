//! JavaScript's pattern between slashes, `/[a-z]+/g`, is one token and one error, whatever quotes, braces and
//! brackets it holds. No value starts with a `/` (Language specification → Expressions → Grammar), so one does
//! only behind a sign that a value has to follow. Behind anything else the `/` divides.

use laros_diagnostics::words::Place;
use laros_syntax::{Mode, SyntaxKind};

use crate::{LexDiag, StreamItem, lex_all_in_mode, lex_diags, of_word, tok, triv};

const PATTERNS: [&str; 7] = [
    "/^[0-9]{5}$/",
    r"/\s+/g",
    "/^[a-z]+$/i",
    r#"/["'`]/"#,
    // A `/` in `[ ]`, and one behind a `\`, closes nothing.
    r"/[/\]]+\/x/gi",
    r"/^(\d{3})-[^)]+\)$/",
    "/ <b>@{a} /",
];

/// The error of `pattern`, which starts at byte `start`.
fn refused(pattern: &str, start: usize) -> LexDiag {
    LexDiag {
        text: pattern.to_owned(),
        ..of_word("/…/", Place::Before, start..start + pattern.len())
    }
}

#[test]
fn a_pattern_between_slashes_is_one_token_and_one_error() {
    for pattern in PATTERNS {
        println!("{pattern}");
        let input = format!("({pattern}.a, b)");
        let (items, errors) = lex_all_in_mode(Mode::Code, &input);
        assert_eq!(
            items,
            [
                tok(SyntaxKind::L_PAREN, "(", false),
                tok(SyntaxKind::BAD_STRING, pattern, false),
                tok(SyntaxKind::DOT, ".", false),
                tok(SyntaxKind::NAME, "a", false),
                tok(SyntaxKind::COMMA, ",", false),
                triv(SyntaxKind::WHITESPACE, " "),
                tok(SyntaxKind::NAME, "b", false),
                tok(SyntaxKind::R_PAREN, ")", false),
            ]
        );
        assert_eq!(lex_diags(&input, &errors), [refused(pattern, 1)]);
    }
}

/// The signs and the word that a value has to follow.
const BEFORE_A_VALUE: [(SyntaxKind, &str); 11] = [
    (SyntaxKind::L_PAREN, "("),
    (SyntaxKind::L_BRACKET, "["),
    (SyntaxKind::COMMA, ","),
    (SyntaxKind::COLON, ":"),
    (SyntaxKind::EQ, "="),
    (SyntaxKind::EQ_EQ, "=="),
    (SyntaxKind::BANG, "!"),
    (SyntaxKind::AMP_AMP, "&&"),
    (SyntaxKind::PIPE_PIPE, "||"),
    (SyntaxKind::FAT_ARROW, "=>"),
    (SyntaxKind::KW_RETURN, "return"),
];

#[test]
fn a_pattern_starts_behind_each_sign_that_a_value_has_to_follow() {
    let pattern = "/a \"b/g";
    for (kind, sign) in BEFORE_A_VALUE {
        for blank in ["", " "] {
            let input = format!("{sign}{blank}{pattern}");
            let (items, errors) = lex_all_in_mode(Mode::Code, &input);
            let mut expected = vec![tok(kind, sign, false)];
            if !blank.is_empty() {
                expected.push(triv(SyntaxKind::WHITESPACE, blank));
            }
            expected.push(tok(SyntaxKind::BAD_STRING, pattern, false));
            assert_eq!(items, expected, "{input:?}");
            let start = input.len() - pattern.len();
            assert_eq!(lex_diags(&input, &errors), [refused(pattern, start)]);
        }
    }
}

/// What can stand in front of a `/` that divides: its last tokens, and a comment behind it that ends like one of
/// the signs above. A member may be called `return`, with a blank or a line break behind its dot too.
#[test]
fn a_slash_behind_a_value_divides_with_another_one_on_its_line() {
    let name = |text| tok(SyntaxKind::NAME, text, false);
    let values: [Vec<StreamItem<'_>>; 16] = [
        vec![name("a")],
        vec![name("noreturn")],
        vec![
            tok(SyntaxKind::DOT, ".", false),
            tok(SyntaxKind::KW_RETURN, "return", false),
        ],
        vec![
            tok(SyntaxKind::DOT, ".", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::KW_RETURN, "return", false),
        ],
        vec![
            tok(SyntaxKind::DOT, ".", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::KW_RETURN, "return", true),
        ],
        vec![tok(SyntaxKind::R_PAREN, ")", false)],
        vec![tok(SyntaxKind::R_BRACKET, "]", false)],
        vec![tok(SyntaxKind::R_BRACE, "}", false)],
        vec![tok(SyntaxKind::QUESTION, "?", false)],
        vec![tok(SyntaxKind::NUMBER, "2", false)],
        vec![tok(SyntaxKind::DURATION_LIT, "6s", false)],
        vec![tok(SyntaxKind::SIZE_LIT, "2MB", false)],
        vec![tok(SyntaxKind::PERCENT_LIT, "10pct", false)],
        vec![name("a"), triv(SyntaxKind::COMMENT, "<!-- (-->")],
        vec![name("a"), triv(SyntaxKind::COMMENT, "<!--,-->")],
        vec![name("a"), triv(SyntaxKind::COMMENT, "<!-- return -->")],
    ];
    for value in values {
        let written: String = value.iter().map(|item| item.text).collect();
        for (blank, breaks) in [("", false), (" ", false), ("\n", true)] {
            let input = format!("{written}{blank}/{blank}b/2");
            let (items, errors) = lex_all_in_mode(Mode::Code, &input);
            let space = || match blank {
                "" => None,
                "\n" => Some(triv(SyntaxKind::NEWLINE, blank)),
                _ => Some(triv(SyntaxKind::WHITESPACE, blank)),
            };
            let mut expected: Vec<StreamItem<'_>> = Vec::new();
            expected.extend(value.iter().map(|item| StreamItem { ..*item }));
            expected.extend(space());
            expected.push(tok(SyntaxKind::SLASH, "/", breaks));
            expected.extend(space());
            expected.push(tok(SyntaxKind::NAME, "b", breaks));
            expected.push(tok(SyntaxKind::SLASH, "/", false));
            expected.push(tok(SyntaxKind::NUMBER, "2", false));
            assert_eq!(items, expected, "{input:?}");
            assert_eq!(errors, [], "{input:?}");
        }
    }
}

/// Then the `/` is a sign like any other, so what stands behind it is read as usual.
#[test]
fn a_slash_that_nothing_closes_on_its_line_is_no_pattern() {
    let (items, errors) = lex_all_in_mode(Mode::Code, "(/ 2)\n/");
    assert_eq!(
        items,
        [
            tok(SyntaxKind::L_PAREN, "(", false),
            tok(SyntaxKind::SLASH, "/", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "2", false),
            tok(SyntaxKind::R_PAREN, ")", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::SLASH, "/", true),
        ]
    );
    assert_eq!(errors, []);
}
