use laros_base::TextRange;
use laros_diagnostics::Code;
use laros_syntax::{Mode, SyntaxKind};

use crate::{err_details, lex_all_in_mode, tok, triv};

#[test]
fn code_mode_full_stream_with_generics_comments_and_break_before() {
    let input = "List<List<Todo>> x >= 5.max(y) <!-- single -->\n<!-- multi\nline -->_";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(errors, vec![]);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::NAME, "List", false),
            tok(SyntaxKind::LT, "<", false),
            tok(SyntaxKind::NAME, "List", false),
            tok(SyntaxKind::LT, "<", false),
            tok(SyntaxKind::NAME, "Todo", false),
            tok(SyntaxKind::GT, ">", false),
            tok(SyntaxKind::GT, ">", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "x", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::GT, ">", false),
            tok(SyntaxKind::EQ, "=", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "5", false),
            tok(SyntaxKind::DOT, ".", false),
            tok(SyntaxKind::NAME, "max", false),
            tok(SyntaxKind::L_PAREN, "(", false),
            tok(SyntaxKind::NAME, "y", false),
            tok(SyntaxKind::R_PAREN, ")", false),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::COMMENT, "<!-- single -->"),
            triv(SyntaxKind::NEWLINE, "\n"),
            triv(SyntaxKind::COMMENT, "<!-- multi\nline -->"),
            tok(SyntaxKind::UNDERSCORE, "_", true),
        ]
    );
}

#[test]
fn code_mode_nested_comments_multiline_break_before_and_comment_errors() {
    let input = "a <!-- outer <!-- inner -->\nstill outer --> b // line\n/* block */ --> c";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);

    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::NAME, "a", false),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(
                SyntaxKind::COMMENT,
                "<!-- outer <!-- inner -->\nstill outer -->"
            ),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "b", true), // multiline comment sets break_before!
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::COMMENT, "// line"),
            triv(SyntaxKind::NEWLINE, "\n"),
            triv(SyntaxKind::COMMENT, "/* block */"),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::COMMENT, "-->"),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "c", true),
        ]
    );

    let err_summary: Vec<(Code, TextRange, Option<&str>)> = errors
        .iter()
        .map(|e| (e.code, e.range, e.safe_replacement.as_deref()))
        .collect();
    assert_eq!(
        err_summary,
        vec![
            (
                Code::S003,
                TextRange::new(46.into(), 53.into()),
                Some("<!-- line -->")
            ),
            (
                Code::S003,
                TextRange::new(54.into(), 65.into()),
                Some("<!-- block -->")
            ),
            (Code::S005, TextRange::new(66.into(), 69.into()), None),
        ]
    );

    // Unclosed nested comment emits S004 anchored at opening `<!--`.
    let (unclosed_items, unclosed_errs) = lex_all_in_mode(Mode::Code, "x <!-- <!-- inner -->");
    assert_eq!(
        unclosed_items,
        vec![
            tok(SyntaxKind::NAME, "x", false),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::COMMENT, "<!-- <!-- inner -->"),
        ]
    );
    assert_eq!(unclosed_errs.len(), 1);
    assert_eq!(unclosed_errs[0].code, Code::S004);
    assert_eq!(unclosed_errs[0].range, TextRange::new(2.into(), 6.into()));
}

#[test]
fn code_mode_numbers_units_and_exact_number_errors() {
    let valid = "0 42 3.14 1_000 1.5e3ms 0xFF 0b1010 0o17 0B 512B 2kB 1MB 2GB 40pct 30s 5m 24h 7d";
    let (items, errors) = lex_all_in_mode(Mode::Code, valid);
    assert_eq!(errors, vec![]);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::NUMBER, "0", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "42", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "3.14", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1_000", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::DURATION_LIT, "1.5e3ms", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0xFF", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0b1010", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0o17", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::SIZE_LIT, "0B", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::SIZE_LIT, "512B", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::SIZE_LIT, "2kB", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::SIZE_LIT, "1MB", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::SIZE_LIT, "2GB", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::PERCENT_LIT, "40pct", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::DURATION_LIT, "30s", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::DURATION_LIT, "5m", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::DURATION_LIT, "24h", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::DURATION_LIT, "7d", false),
        ]
    );

    let invalid = "007 3x 5min 10KB 0XFF 0b12 1__000 1_ .5 5.";
    let (bad_items, bad_errors) = lex_all_in_mode(Mode::Code, invalid);
    assert_eq!(
        bad_items,
        vec![
            tok(SyntaxKind::NUMBER, "007", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "3x", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "5min", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "10KB", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0XFF", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0b12", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1__000", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1_", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, ".5", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "5.", false),
        ]
    );
    assert_eq!(
        err_details(invalid, &bad_errors),
        vec![
            (Code::S010, "007", TextRange::new(0.into(), 3.into()), None),
            (Code::S010, "3x", TextRange::new(4.into(), 6.into()), None),
            (
                Code::S010,
                "5min",
                TextRange::new(7.into(), 11.into()),
                None
            ),
            (
                Code::S010,
                "10KB",
                TextRange::new(12.into(), 16.into()),
                None
            ),
            (
                Code::S010,
                "0XFF",
                TextRange::new(17.into(), 21.into()),
                None
            ),
            (
                Code::S010,
                "0b12",
                TextRange::new(22.into(), 26.into()),
                None
            ),
            (
                Code::S011,
                "1__000",
                TextRange::new(27.into(), 33.into()),
                None
            ),
            (Code::S011, "1_", TextRange::new(34.into(), 36.into()), None),
            (Code::S012, ".5", TextRange::new(37.into(), 39.into()), None),
            (Code::S012, "5.", TextRange::new(40.into(), 42.into()), None),
        ]
    );
}

#[test]
fn code_mode_refused_js_operators_bad_strings_bom_and_unexpected_chars() {
    let input = "\u{feff}a === b !== c ** d ++ e -- f & g ^ ~h 'hi' `yo` größe “\u{00a0}\u{feff}";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);

    assert_eq!(
        items,
        vec![
            triv(SyntaxKind::BOM, "\u{feff}"),
            tok(SyntaxKind::NAME, "a", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_EQ_EQ_EQ, "===", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "b", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_BANG_EQ_EQ, "!==", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "c", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_STAR_STAR, "**", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "d", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_PLUS_PLUS, "++", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "e", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_MINUS_MINUS, "--", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "f", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_BIT_AND, "&", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "g", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_BIT_XOR, "^", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::REFUSED_BIT_NOT, "~", false),
            tok(SyntaxKind::NAME, "h", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::BAD_STRING, "'hi'", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::BAD_STRING, "`yo`", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NAME, "größe", false),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::ERROR_CHAR, "“"),
            triv(SyntaxKind::ERROR_CHAR, "\u{00a0}"),
            triv(SyntaxKind::ERROR_CHAR, "\u{feff}"), // mid-file BOM is ERROR_CHAR, not BOM!
        ]
    );

    let summary: Vec<(Code, &str, Option<&str>)> = err_details(input, &errors)
        .into_iter()
        .map(|(code, text, _, repl)| (code, text, repl))
        .collect();
    assert_eq!(
        summary,
        vec![
            (Code::S014, "===", Some("==")),
            (Code::S014, "!==", Some("!=")),
            (Code::S014, "**", None),
            (Code::S014, "++", None),
            (Code::S014, "--", None),
            (Code::S014, "&", None),
            (Code::S014, "^", None),
            (Code::S014, "~", None),
            (Code::S006, "'hi'", Some("\"hi\"")),
            (Code::S006, "`yo`", Some("\"yo\"")),
            (Code::S013, "größe", None),
            (Code::S002, "“", None),
            (Code::S002, "\u{00a0}", None),
            (Code::S002, "\u{feff}", None),
        ]
    );
}

#[test]
fn code_mode_hex_subtraction_scientific_sign_and_lone_cr() {
    // Regression: `0xfe-1` and `0x1e+2` must NOT swallow `-1` / `+2` as a scientific exponent!
    // Per `docs/design.md:7273` and `:28322`, lone `\r` is `ERROR_CHAR` trivia with `S002`
    // (not `NEWLINE`), so `a` after `\r` has `break_before: false`.
    let input = "0xfe-1 0x1e+2 1e-3 1e+3 1e-\ra";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::NUMBER, "0xfe", false),
            tok(SyntaxKind::MINUS, "-", false),
            tok(SyntaxKind::NUMBER, "1", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "0x1e", false),
            tok(SyntaxKind::PLUS, "+", false),
            tok(SyntaxKind::NUMBER, "2", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1e-3", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1e+3", false),
            triv(SyntaxKind::WHITESPACE, " "),
            tok(SyntaxKind::NUMBER, "1e", false),
            tok(SyntaxKind::MINUS, "-", false),
            triv(SyntaxKind::ERROR_CHAR, "\r"),
            tok(SyntaxKind::NAME, "a", false),
        ]
    );
    assert_eq!(
        err_details(input, &errors)
            .into_iter()
            .map(|(c, t, _, _)| (c, t))
            .collect::<Vec<_>>(),
        vec![(Code::S010, "1e"), (Code::S002, "\r")]
    );
}
