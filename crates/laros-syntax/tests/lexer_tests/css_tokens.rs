use laros_base::TextSize;
use laros_diagnostics::messages::{S021, S060};
use laros_syntax::{Mode, SyntaxKind, lex};

use crate::{LexDiag, at, ldiag, lex_all_in_mode, lex_diags, mended_comment, test_file, tok, triv};

#[test]
fn urls_strings_and_comments_with_an_unclosed_url_ending_at_its_line() {
    let css = ".a { background: url(//cdn.example.com/bg.png); content: \"}\"; }\n\
.b { background: URL(a\\)b.png); }\n\
.c { background: url( \"a b.png\" ); }\n\
.d { background: my-url(x); }\n\
.e { background: url(bg.png;\n}\n\
.f { background: url(a b.png); }\n\
.g { background: url(a(b)); } <!-- ok --> // bad\n\
.h { background: url(\n  \"c.png\"); }";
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
            tok(SyntaxKind::CSS_UNCLOSED_URL, "url(bg.png", false),
            tok(SyntaxKind::CSS_TEXT, ";", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_R_BRACE, "}", true),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_TEXT, ".f", true),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "background:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_BAD_URL, "url(a b.png)", false),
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
            tok(SyntaxKind::CSS_BAD_URL, "url(a(b))", false),
            tok(SyntaxKind::CSS_TEXT, ";", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::COMMENT, "<!-- ok -->"),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::COMMENT, "// bad"),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_TEXT, ".h", true),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "background:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "url(", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            triv(SyntaxKind::WHITESPACE, "  "),
            tok(SyntaxKind::CSS_STRING, "\"c.png\"", true),
            tok(SyntaxKind::CSS_TEXT, ");", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
        ]
    );

    assert_eq!(
        lex_diags(css, &errors),
        [
            unclosed_url(css, "url(bg.png"),
            bad_url(
                at(css, "url(a b.png)", 0),
                "url(a b.png)",
                "url(\"a b.png\")"
            ),
            // Up to the `)` that closes the `url(`, though CSS ends the address at the first one.
            bad_url(at(css, "url(a(b))", 0), "url(a(b))", "url(\"a(b)\")"),
            mended_comment(at(css, "// bad", 0).start, "// bad", "<!-- bad -->"),
        ]
    );
}

/// The error at the first `url(` of `css`, whose `)` isn't on its line (Language specification → Styles →
/// Syntax, rule 7). `laros fix` writes the `)` behind the address in `open`, the `url(` as far as that goes.
fn unclosed_url(css: &str, open: &str) -> LexDiag {
    let over = at(css, open, 0);
    let url = over.start..over.start + "url(".len();
    let closed = format!("{open})");
    let error = ldiag(S021::AddressInAStyle {}, url.clone(), "url(");
    if over == url {
        return error.safe(&closed);
    }
    error.safe_over(over, &closed)
}

/// The quick fix puts the address that the `url(` holds in quotes (Language specification → Styles → Syntax, rule 7).
fn bad_url(at: std::ops::Range<usize>, text: &str, quoted: &str) -> LexDiag {
    ldiag(S060 {}, at, text).safe(quoted)
}

#[test]
fn an_escaped_paren_at_a_line_end_leaves_the_url_unclosed() {
    let css = ".a { background: url(a\\)\n}";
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
            tok(SyntaxKind::CSS_UNCLOSED_URL, "url(a\\)", false),
            triv(SyntaxKind::NEWLINE, "\n"),
            tok(SyntaxKind::CSS_R_BRACE, "}", true),
        ]
    );
    assert_eq!(lex_diags(css, &errors), [unclosed_url(css, "url(a\\)")]);
}

/// "An unquoted `url(` with no `)` before the end of its line ends there, in front of a `;` or a `}` at the
/// line's end" (Language specification → Styles → Syntax, rule 7).
#[test]
fn a_url_left_open_ends_in_front_of_what_closes_the_declaration_or_the_block() {
    for (line, address) in [
        ("url(/a.png", "url(/a.png"),
        ("url(/a.png ; }", "url(/a.png"),
        ("url(/a.png}", "url(/a.png"),
        ("url(/a;b.png;", "url(/a;b.png"),
        ("url(\n  /a.png )", "url("),
    ] {
        let css = format!("p {{ background: {line}\n}}");
        let (items, errors) = lex_all_in_mode(Mode::Css, &css);
        let found = items.contains(&tok(SyntaxKind::CSS_UNCLOSED_URL, address, false));
        assert!(found, "{css:?}: {items:?}");
        assert_eq!(items.last(), Some(&tok(SyntaxKind::CSS_R_BRACE, "}", true)));
        let error = unclosed_url(&css, address);
        assert_eq!(lex_diags(&css, &errors), [error]);
    }
}

#[test]
fn design_token_mode_reads_single_value_up_to_delimiter() {
    let input = " 4px; 1.5rem\ncubic-bezier(0.2, 0, 0, 1) <!-- note -->}";
    let l1 = lex(&test_file(), Mode::DesignToken, input, 0.into());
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
        &test_file(),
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
    let l = lex(&test_file(), Mode::DesignToken, input, 0.into());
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

#[test]
fn design_token_mode_empty_values_crlf_and_trailing_whitespace_trim() {
    // Empty value before `;`, `}`, and `\n` returns EOF after horizontal whitespace trivia.
    for (input, expected_rest) in [("  ;", ";"), ("  }", "}"), ("  \n", "\n")] {
        let l = lex(&test_file(), Mode::DesignToken, input, 0.into());
        assert_eq!(l.errors.as_slice(), &[]);
        assert_eq!(
            l.trivia.as_slice(),
            &[laros_syntax::Piece {
                kind: SyntaxKind::WHITESPACE,
                len: 2.into(),
            }]
        );
        assert_eq!(l.token.kind, SyntaxKind::EOF);
        assert_eq!(usize::from(l.token.len), 0);
        assert!(!l.token.break_before);
        assert_eq!(&input[usize::from(l.total_len())..], expected_rest);
    }

    // CRLF terminates the token value cleanly, leaving `\r\n` unconsumed.
    let crlf = " 12px\r\n";
    let l_crlf = lex(&test_file(), Mode::DesignToken, crlf, 0.into());
    assert_eq!(l_crlf.errors.as_slice(), &[]);
    assert_eq!(
        l_crlf.trivia.as_slice(),
        &[laros_syntax::Piece {
            kind: SyntaxKind::WHITESPACE,
            len: 1.into(),
        }]
    );
    assert_eq!(l_crlf.token.kind, SyntaxKind::DESIGN_TOKEN_VALUE);
    assert_eq!(&crlf[1..usize::from(l_crlf.total_len())], "12px");
    assert_eq!(&crlf[usize::from(l_crlf.total_len())..], "\r\n");

    // Trailing horizontal whitespace before `<!-- note -->` is trimmed from DESIGN_TOKEN_VALUE.
    let trimmed = " 4px   <!-- note -->\n";
    let l_trim = lex(&test_file(), Mode::DesignToken, trimmed, 0.into());
    assert_eq!(l_trim.errors.as_slice(), &[]);
    assert_eq!(
        l_trim.trivia.as_slice(),
        &[laros_syntax::Piece {
            kind: SyntaxKind::WHITESPACE,
            len: 1.into(),
        }]
    );
    assert_eq!(l_trim.token.kind, SyntaxKind::DESIGN_TOKEN_VALUE);
    assert_eq!(&trimmed[1..usize::from(l_trim.total_len())], "4px");
    assert_eq!(
        &trimmed[usize::from(l_trim.total_len())..],
        "   <!-- note -->\n"
    );
}

#[test]
fn css_mode_string_crlf_line_continuation() {
    let css = ".a { content: \"a\\\r\nb\"; }";
    let (items, errors) = lex_all_in_mode(Mode::Css, css);
    assert_eq!(errors, vec![]);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::CSS_TEXT, ".a", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_L_BRACE, "{", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_TEXT, "content:", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_STRING, "\"a\\\r\nb\"", false),
            tok(SyntaxKind::CSS_TEXT, ";", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::CSS_R_BRACE, "}", false),
        ]
    );
}
