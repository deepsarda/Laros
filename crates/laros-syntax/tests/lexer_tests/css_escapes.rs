//! Escapes in a `style` block, outside its strings. "The block's contents are CSS", "read by CSS's
//! own rules" (Language specification → Styles → Syntax), and in CSS a `\` takes the character
//! after it into the name or value it stands in, whatever that character does alone: a quote opens
//! no string, a brace opens and closes nothing, and a slash starts no comment.

use laros_syntax::{Mode, SyntaxKind};

use crate::{lex_all_in_mode, tok, triv};

/// An escape of each character that means something to the lexer alone, and of some that don't.
const ESCAPED: [&str; 19] = [
    "\\\"", "\\'", "\\{", "\\}", "\\\\", "\\[", "\\]", "\\(", "\\)", "\\:", "\\;", "\\,", "\\/",
    "\\.", "\\#", "\\@", "\\<", "\\ ", "\\é",
];

/// CSS with `§` where a letter or an escape may stand.
const TEXTS: [&str; 16] = [
    ".§ { b: c }",
    ".a§ { b: c }",
    ".a§{ b: c }",
    ".a§b\n{ b: c }",
    ".a§\"b\" { c: d }",
    ".a§§b { c: d }",
    "a[b=§] { c: d }",
    "a { b: §; c: d }\n.e { f: g }",
    "a { b: §c }",
    "a { b: c§ }",
    "a { b: c§}",
    "a { b: c§\r\n}",
    "a { b: f(§, 'c'); d: e }",
    "@media (a: §) { .b { c: d } }",
    "a { b: url(§.png) }",
    "a { b: \"§\"; c: '§' }",
];

/// The kind, the length and the `break_before` of each token and piece of trivia.
fn shape(css: &str) -> (Vec<(SyntaxKind, usize, bool)>, usize) {
    let (items, errors) = lex_all_in_mode(Mode::Css, css);
    let shape = items
        .iter()
        .map(|item| (item.kind, item.text.len(), item.break_before))
        .collect();
    (shape, errors.len())
}

#[test]
fn an_escape_reads_as_letters_do_in_every_place() {
    let mut wrong = Vec::new();
    for text in TEXTS {
        for escape in ESCAPED {
            let css = text.replace('§', escape);
            let letters = shape(&text.replace('§', &"x".repeat(escape.len())));
            assert_eq!(letters.1, 0, "{text:?}");
            if shape(&css) != letters {
                wrong.push(css);
            }
        }
    }
    let all = TEXTS.len() * ESCAPED.len();
    assert!(wrong.is_empty(), "{} of {all}: {wrong:#?}", wrong.len());
}

#[test]
fn escaped_brackets_and_quotes_of_a_selector_are_one_text() {
    let css = ".content-\\[\\'x\\'\\]::before { content: \"x\"; }";
    let (items, errors) = lex_all_in_mode(Mode::Css, css);
    assert_eq!(errors, []);
    assert_eq!(
        items,
        [
            tok(
                SyntaxKind::CSS_TEXT,
                ".content-\\[\\'x\\'\\]::before",
                false
            ),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "content:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_STRING, "\"x\"", false),
            tok(SyntaxKind::CSS_TEXT, ";", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
        ]
    );
}

/// The first `\` escapes the second, so what follows them keeps its meaning.
#[test]
fn a_brace_or_a_quote_after_an_escaped_backslash_is_its_own_token() {
    let css = ".a\\\\{ b: \\\\\"c\"; d: \\\\}";
    let (items, errors) = lex_all_in_mode(Mode::Css, css);
    assert_eq!(errors, []);
    assert_eq!(
        items,
        [
            tok(SyntaxKind::CSS_TEXT, ".a\\\\", false),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "b:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "\\\\", false),
            tok(SyntaxKind::CSS_STRING, "\"c\"", false),
            tok(SyntaxKind::CSS_TEXT, ";", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "d:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "\\\\", false),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
        ]
    );
}

/// The `/` the `\` escapes is part of the name, so the one after it starts no `//` or `/*`.
#[test]
fn an_escaped_slash_starts_no_comment() {
    let css = ".a\\//b { c: d }\n.a\\/*b { c: d }";
    let (items, errors) = lex_all_in_mode(Mode::Css, css);
    assert_eq!(errors, []);
    let rule = |selector, break_before| {
        [
            tok(SyntaxKind::CSS_TEXT, selector, break_before),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "c:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "d", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
        ]
    };
    let mut expected = Vec::from(rule(".a\\//b", false));
    expected.push(triv(SyntaxKind::NEWLINE, "\n"));
    expected.extend(rule(".a\\/*b", true));
    assert_eq!(items, expected);
}

/// In CSS a `\` escapes any character but a line break.
#[test]
fn a_backslash_at_the_end_of_a_line_takes_nothing_from_the_next() {
    for line_break in ["\n", "\r\n"] {
        let css = format!(".a\\{line_break}{{ b: c\\{line_break}}}\\");
        let (items, errors) = lex_all_in_mode(Mode::Css, &css);
        assert_eq!(errors, []);
        assert_eq!(
            items,
            [
                tok(SyntaxKind::CSS_TEXT, ".a\\", false),
                triv(SyntaxKind::NEWLINE, line_break),
                tok(SyntaxKind::CSS_L_BRACE, "{", true),
                triv(SyntaxKind::WHITESPACE, " "),
                tok(SyntaxKind::CSS_TEXT, "b:", false),
                triv(SyntaxKind::WHITESPACE, " "),
                tok(SyntaxKind::CSS_TEXT, "c\\", false),
                triv(SyntaxKind::NEWLINE, line_break),
                tok(SyntaxKind::CSS_R_BRACE, "}", true),
                // Nor is there anything to take at the end of the file.
                tok(SyntaxKind::CSS_TEXT, "\\", false),
            ],
            "{css:?}"
        );
    }
}
