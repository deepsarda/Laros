use laros_base::TextSize;
use laros_diagnostics::messages::{S008, S009};
use laros_syntax::{Mode, SyntaxKind, lex};
use laros_test_support::assert_lossless_round_trip;

use crate::{ldiag, lex_all_in_mode, lex_diags, test_file, tok};

#[test]
fn string_single_and_multi_escapes_interpolations_and_errors() {
    // Valid escapes + interpolation inside single-line string (after opening `"`).
    let s = "Hi \\n\\u{1F600}\\@@{x}\"";
    let mut offset = 0usize;
    let mut parts = Vec::new();
    let mut errors = Vec::new();
    let mut reconstructed = String::new();
    while offset < s.len() {
        let l = lex(
            &test_file(),
            Mode::StringSingle,
            s,
            TextSize::try_from(offset).unwrap(),
        );
        assert!(l.trivia.is_empty(), "StringSingle must not emit trivia");
        errors.extend(l.errors);
        let len = usize::from(l.token.len);
        let slice = &s[offset..offset + len];
        parts.push((l.token.kind, slice));
        reconstructed.push_str(slice);
        offset += len;
        if l.token.kind == SyntaxKind::AT_BRACE {
            // Switch to Code for `x}`
            let c1 = lex(
                &test_file(),
                Mode::Code,
                s,
                TextSize::try_from(offset).unwrap(),
            );
            assert!(c1.trivia.is_empty());
            let l1 = usize::from(c1.token.len);
            let s1 = &s[offset..offset + l1];
            parts.push((c1.token.kind, s1));
            reconstructed.push_str(s1);
            offset += l1;
            let c2 = lex(
                &test_file(),
                Mode::Code,
                s,
                TextSize::try_from(offset).unwrap(),
            );
            assert!(c2.trivia.is_empty());
            let l2 = usize::from(c2.token.len);
            let s2 = &s[offset..offset + l2];
            parts.push((c2.token.kind, s2));
            reconstructed.push_str(s2);
            offset += l2;
        }
    }
    assert_lossless_round_trip(s, &reconstructed);
    assert_eq!(errors, vec![]);
    assert_eq!(
        parts,
        vec![
            (SyntaxKind::STRING_TEXT, "Hi "),
            (SyntaxKind::STRING_ESCAPE, "\\n"),
            (SyntaxKind::STRING_ESCAPE, "\\u{1F600}"),
            (SyntaxKind::STRING_ESCAPE, "\\@"),
            (SyntaxKind::AT_BRACE, "@{"),
            (SyntaxKind::NAME, "x"),
            (SyntaxKind::R_BRACE, "}"),
            (SyntaxKind::STRING_CLOSE, "\""),
        ]
    );

    // Invalid escapes (including unclosed `\u{1F`) + unclosed single-line string at EOL.
    let bad = "\\u{}\\u{1234567}\\u{110000}\\u{D800}\\q\\u{1F\n";
    let mut off = 0usize;
    let mut bad_tokens = Vec::new();
    let mut bad_errs = Vec::new();
    let mut bad_reconstructed = String::new();
    loop {
        let l = lex(
            &test_file(),
            Mode::StringSingle,
            bad,
            TextSize::try_from(off).unwrap(),
        );
        assert!(l.trivia.is_empty(), "StringSingle must not emit trivia");
        bad_errs.extend(l.errors);
        if l.token.kind == SyntaxKind::EOF {
            break;
        }
        let len = usize::from(l.token.len);
        let slice = &bad[off..off + len];
        bad_tokens.push((l.token.kind, slice));
        bad_reconstructed.push_str(slice);
        off += len;
    }
    bad_reconstructed.push_str(&bad[off..]);
    assert_lossless_round_trip(bad, &bad_reconstructed);
    assert_eq!(
        bad_tokens,
        vec![
            (SyntaxKind::STRING_ESCAPE, "\\u{}"),
            (SyntaxKind::STRING_ESCAPE, "\\u{1234567}"),
            (SyntaxKind::STRING_ESCAPE, "\\u{110000}"),
            (SyntaxKind::STRING_ESCAPE, "\\u{D800}"),
            (SyntaxKind::STRING_ESCAPE, "\\q"),
            (SyntaxKind::STRING_ESCAPE, "\\u{1F"),
        ]
    );
    assert_eq!(
        lex_diags(bad, &bad_errs),
        [
            ldiag(S008 { found: "\\u{}" }, 0..4, "\\u{}"),
            ldiag(
                S008 {
                    found: "\\u{1234567}"
                },
                4..15,
                "\\u{1234567}"
            ),
            ldiag(
                S008 {
                    found: "\\u{110000}"
                },
                15..25,
                "\\u{110000}"
            ),
            ldiag(S008 { found: "\\u{D800}" }, 25..33, "\\u{D800}"),
            ldiag(
                S009::NoSuchEscape {
                    found: "\\q",
                    letter: "q"
                },
                33..35,
                "\\q"
            )
            .not_safe("\\\\q"),
            ldiag(S008 { found: "\\u{1F" }, 35..40, "\\u{1F"),
        ]
    );
    assert_eq!(&bad[off..], "\n"); // newline left for parser (which emits S007 at opening quote)!

    // Multi-line string allows newlines and single `"` and closes on `"""`.
    let multi = "\n  \"quoted\"\n  \"\"\"";
    let (multi_items, multi_errs) = lex_all_in_mode(Mode::StringMulti, multi);
    assert_eq!(multi_errs, vec![]);
    assert_eq!(
        multi_items,
        vec![
            tok(SyntaxKind::STRING_TEXT, "\n  \"quoted\"\n  ", false),
            tok(SyntaxKind::MULTILINE_STRING_CLOSE, "\"\"\"", false),
        ]
    );
}

#[test]
fn string_multi_escapes_interpolation_four_quotes_and_unclosed_eof() {
    // Escapes (`\n`, `\u{1F600}`), `@{x}` interpolation, and 4 quotes (`""""`) in Mode::StringMulti.
    let s = "a\\n\\u{1F600}@{x}\"\"\"\"";
    let mut off = 0usize;
    let mut parts = Vec::new();
    let mut errs = Vec::new();
    let mut reconstructed = String::new();
    while off < s.len() {
        let l = lex(
            &test_file(),
            Mode::StringMulti,
            s,
            TextSize::try_from(off).unwrap(),
        );
        assert!(l.trivia.is_empty(), "StringMulti must not emit trivia");
        errs.extend(l.errors);
        if l.token.kind == SyntaxKind::EOF {
            break;
        }
        let len = usize::from(l.token.len);
        let slice = &s[off..off + len];
        parts.push((l.token.kind, slice));
        reconstructed.push_str(slice);
        off += len;
        if l.token.kind == SyntaxKind::AT_BRACE {
            let c1 = lex(
                &test_file(),
                Mode::Code,
                s,
                TextSize::try_from(off).unwrap(),
            );
            assert!(c1.trivia.is_empty());
            let l1 = usize::from(c1.token.len);
            parts.push((c1.token.kind, &s[off..off + l1]));
            reconstructed.push_str(&s[off..off + l1]);
            off += l1;
            let c2 = lex(
                &test_file(),
                Mode::Code,
                s,
                TextSize::try_from(off).unwrap(),
            );
            assert!(c2.trivia.is_empty());
            let l2 = usize::from(c2.token.len);
            parts.push((c2.token.kind, &s[off..off + l2]));
            reconstructed.push_str(&s[off..off + l2]);
            off += l2;
        } else if l.token.kind == SyntaxKind::MULTILINE_STRING_CLOSE {
            break;
        }
    }
    let trailing = &s[off..];
    reconstructed.push_str(trailing);
    assert_lossless_round_trip(s, &reconstructed);
    assert_eq!(errs, vec![]);
    assert_eq!(
        parts,
        vec![
            (SyntaxKind::STRING_TEXT, "a"),
            (SyntaxKind::STRING_ESCAPE, "\\n"),
            (SyntaxKind::STRING_ESCAPE, "\\u{1F600}"),
            (SyntaxKind::AT_BRACE, "@{"),
            (SyntaxKind::NAME, "x"),
            (SyntaxKind::R_BRACE, "}"),
            (SyntaxKind::MULTILINE_STRING_CLOSE, "\"\"\""),
        ]
    );
    assert_eq!(trailing, "\"");

    // Unclosed `"""` running to EOF in Mode::StringMulti.
    let unclosed = "line 1\nline 2\"\"";
    let (items, errors) = lex_all_in_mode(Mode::StringMulti, unclosed);
    assert_eq!(errors, vec![]);
    assert_eq!(
        items,
        vec![tok(SyntaxKind::STRING_TEXT, "line 1\nline 2\"\"", false)]
    );
}

#[test]
fn string_single_crlf_and_trailing_lone_backslash_at_eof() {
    // CRLF terminates Mode::StringSingle before `\r\n`, leaving `\r\n` for the parser.
    let crlf = "abc\r\n";
    let mut off = 0usize;
    let mut parts = Vec::new();
    let mut errs = Vec::new();
    let mut reconstructed = String::new();
    loop {
        let l = lex(
            &test_file(),
            Mode::StringSingle,
            crlf,
            TextSize::try_from(off).unwrap(),
        );
        assert!(l.trivia.is_empty(), "StringSingle must not emit trivia");
        errs.extend(l.errors);
        if l.token.kind == SyntaxKind::EOF {
            break;
        }
        let len = usize::from(l.token.len);
        let slice = &crlf[off..off + len];
        parts.push((l.token.kind, slice));
        reconstructed.push_str(slice);
        off += len;
    }
    reconstructed.push_str(&crlf[off..]);
    assert_lossless_round_trip(crlf, &reconstructed);
    assert_eq!(errs, vec![]);
    assert_eq!(parts, vec![(SyntaxKind::STRING_TEXT, "abc")]);
    assert_eq!(&crlf[off..], "\r\n");

    // Trailing lone backslash at EOF in Mode::StringSingle.
    let lone_bs = "abc\\";
    let (bs_items, bs_errs) = lex_all_in_mode(Mode::StringSingle, lone_bs);
    assert_eq!(
        bs_items,
        vec![
            tok(SyntaxKind::STRING_TEXT, "abc", false),
            tok(SyntaxKind::STRING_ESCAPE, "\\", false),
        ]
    );
    assert_eq!(
        lex_diags(lone_bs, &bs_errs),
        [ldiag(S009::LineEnd {}, 3..4, "\\")]
    );
}

/// "After a `\\` at its line's end, the string goes on below up to its `\"`" (Compiler → 10. The front end →
/// The lexers → Errors the lexer finds). It does where the next line has a `"`, or ends in such a `\\` too.
#[test]
fn a_backslash_at_a_lines_end_goes_on_below_where_the_text_does() {
    let text = |text| tok(SyntaxKind::STRING_TEXT, text, false);
    let escape = |text| tok(SyntaxKind::STRING_ESCAPE, text, false);
    let close = || tok(SyntaxKind::STRING_CLOSE, "\"", false);
    for (input, tokens) in [
        (
            "a \\\nb\"",
            vec![text("a "), escape("\\\n"), text("b"), close()],
        ),
        (
            "a \\\r\nb\"",
            vec![text("a "), escape("\\\r\n"), text("b"), close()],
        ),
        (
            "a\\\nb\\\nc\"",
            vec![
                text("a"),
                escape("\\\n"),
                text("b"),
                escape("\\\n"),
                text("c"),
                close(),
            ],
        ),
    ] {
        let (items, errors) = lex_all_in_mode(Mode::StringSingle, input);
        assert_eq!(items, tokens, "{input:?}");
        let ends = input.match_indices("\\").map(|(at, _)| at);
        let expected: Vec<_> = ends
            .map(|at| ldiag(S009::LineEnd {}, at..at + 1, "\\"))
            .collect();
        assert_eq!(lex_diags(input, &errors), expected, "{input:?}");
    }
}

/// Escapes for signs, and signs that need none, in strings of both kinds. The braces behind an escaped `@`,
/// and those with no sign before them, are text.
#[test]
fn escapes_for_signs_stand_alone_and_other_signs_are_text() {
    for (mode, closing, close) in [
        (Mode::StringSingle, SyntaxKind::STRING_CLOSE, "\""),
        (
            Mode::StringMulti,
            SyntaxKind::MULTILINE_STRING_CLOSE,
            "\"\"\"",
        ),
    ] {
        let input = format!("a\\@{{b}}\\{{c\\}}\\\\\\@ $5 {{d}} e@f$\\{{{close}");
        let (items, errors) = lex_all_in_mode(mode, &input);
        assert_eq!(
            items,
            [
                tok(SyntaxKind::STRING_TEXT, "a", false),
                tok(SyntaxKind::STRING_ESCAPE, "\\@", false),
                tok(SyntaxKind::STRING_TEXT, "{b}", false),
                tok(SyntaxKind::STRING_ESCAPE, "\\{", false),
                tok(SyntaxKind::STRING_TEXT, "c", false),
                tok(SyntaxKind::STRING_ESCAPE, "\\}", false),
                tok(SyntaxKind::STRING_ESCAPE, "\\\\", false),
                tok(SyntaxKind::STRING_ESCAPE, "\\@", false),
                tok(SyntaxKind::STRING_TEXT, " $5 {d} e@f$", false),
                tok(SyntaxKind::STRING_ESCAPE, "\\{", false),
                tok(closing, close, false),
            ],
            "{input:?}"
        );
        assert_eq!(lex_diags(&input, &errors), [], "{input:?}");
    }
}
