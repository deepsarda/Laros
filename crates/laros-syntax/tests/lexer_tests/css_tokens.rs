use laros_base::TextSize;
use laros_diagnostics::Code;
use laros_syntax::{Mode, SyntaxKind, lex};

use crate::{err_details, lex_all_in_mode, tok, triv};

#[test]
fn css_mode_urls_strings_comments_and_eol_recovery() {
    let css = ".a { background: url(//cdn.example.com/bg.png); content: \"}\"; }\n\
.b { background: URL(a\\)b.png); }\n\
.c { background: url( \"a b.png\" ); }\n\
.d { background: my-url(x); }\n\
.e { background: url(bg.png;\n}\n\
.f { background: url(a b.png); }\n\
.g { background: url(a(b)); } <!-- ok --> // bad";
    let (items, errors) = lex_all_in_mode(Mode::Css, css);

    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::CSS_TEXT, ".a", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "background:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_URL, "url(//cdn.example.com/bg.png)", false),
            tok(SyntaxKind::CSS_TEXT, ";", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "content:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_STRING, "\"}\"", false),
            tok(SyntaxKind::CSS_TEXT, ";", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_TEXT, ".b", true),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "background:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_URL, "URL(a\\)b.png)", false),
            tok(SyntaxKind::CSS_TEXT, ";", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_TEXT, ".c", true),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "background:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "url(", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_STRING, "\"a b.png\"", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, ");", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_TEXT, ".d", true),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "background:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "my-url(x);", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_TEXT, ".e", true),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "background:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_URL, "url(bg.png;", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_R_BRACE, "}", true),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_TEXT, ".f", true),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "background:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_URL, "url(a b.png)", false),
            tok(SyntaxKind::CSS_TEXT, ";", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_TEXT, ".g", true),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "background:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_URL, "url(a(b)", false),
            tok(SyntaxKind::CSS_TEXT, ");", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::COMMENT, "<!-- ok -->"),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::COMMENT, "// bad"),
        ]
    );

    assert_eq!(
        err_details(css, &errors)
            .into_iter()
            .map(|(code, text, _, repl)| (code, text, repl))
            .collect::<Vec<_>>(),
        vec![
            (Code::S016, "url(bg.png;", None),
            (Code::S016, "url(a b.png)", None),
            (Code::S016, "url(a(b)", None),
            (Code::S003, "// bad", Some("<!-- bad -->")),
        ]
    );
}

#[test]
fn design_token_mode_reads_single_value_up_to_delimiter() {
    let input = " 4px; 1.5rem\ncubic-bezier(0.2, 0, 0, 1) <!-- note -->}";
    let l1 = lex(Mode::DesignToken, input, 0.into());
    assert_eq!(l1.errors.as_slice(), &[]);
    assert_eq!(
        l1.trivia.as_slice(),
        &[laros_syntax::Piece {
            kind: SyntaxKind::WHITESPACE,
            len: 1.into()
        }]
    );
    assert_eq!(l1.token.kind, SyntaxKind::DESIGN_TOKEN_VALUE);
    assert_eq!(&input[1..usize::from(l1.total_len())], "4px");

    let start2 = input.find("cubic-bezier").unwrap();
    let l2 = lex(
        Mode::DesignToken,
        input,
        TextSize::try_from(start2).unwrap(),
    );
    assert_eq!(l2.errors.as_slice(), &[]);
    assert_eq!(l2.token.kind, SyntaxKind::DESIGN_TOKEN_VALUE);
    assert_eq!(
        &input[start2..start2 + usize::from(l2.token.len)],
        "cubic-bezier(0.2, 0, 0, 1)"
    );
}

#[test]
fn design_token_mode_multiline_comment_returns_eof_after_trivia() {
    // Regression: a multiline `<!-- ...\n... -->` comment before a token value ends the line
    // in `Mode::DesignToken`, returning `EOF` with `break_before: true` instead of falling through.
    let input = " <!-- line1\nline2 --> 4px";
    let l = lex(Mode::DesignToken, input, 0.into());
    assert_eq!(l.errors.as_slice(), &[]);
    assert_eq!(
        l.trivia.as_slice(),
        &[
            laros_syntax::Piece {
                kind: SyntaxKind::WHITESPACE,
                len: 1.into(),
            },
            laros_syntax::Piece {
                kind: SyntaxKind::COMMENT,
                len: 20.into(),
            },
        ]
    );
    assert_eq!(l.token.kind, SyntaxKind::EOF);
    assert_eq!(usize::from(l.token.len), 0);
    assert!(l.token.break_before);
    assert_eq!(&input[usize::from(l.total_len())..], " 4px");
}
