use laros_base::TextSize;
use laros_diagnostics::Code;
use laros_syntax::{Mode, SyntaxKind, decode_utf8_source, lex};

use crate::{err_details, lex_all_in_mode, tok};

#[test]
fn string_single_and_multi_escapes_interpolations_and_errors() {
    // Valid escapes + interpolation inside single-line string (after opening `"`).
    let s = "Hi \\n\\u{1F600}\\$${x}\"";
    let mut offset = 0usize;
    let mut parts = Vec::new();
    let mut errors = Vec::new();
    while offset < s.len() {
        let l = lex(Mode::StringSingle, s, TextSize::try_from(offset).unwrap());
        errors.extend(l.errors);
        let len = usize::from(l.token.len);
        parts.push((l.token.kind, &s[offset..offset + len]));
        offset += len;
        if l.token.kind == SyntaxKind::DOLLAR_L_BRACE {
            // Switch to Code for `x}`
            let c1 = lex(Mode::Code, s, TextSize::try_from(offset).unwrap());
            let l1 = usize::from(c1.token.len);
            parts.push((c1.token.kind, &s[offset..offset + l1]));
            offset += l1;
            let c2 = lex(Mode::Code, s, TextSize::try_from(offset).unwrap());
            let l2 = usize::from(c2.token.len);
            parts.push((c2.token.kind, &s[offset..offset + l2]));
            offset += l2;
        }
    }
    assert_eq!(errors, vec![]);
    assert_eq!(
        parts,
        vec![
            (SyntaxKind::STRING_TEXT, "Hi "),
            (SyntaxKind::STRING_ESCAPE, "\\n"),
            (SyntaxKind::STRING_ESCAPE, "\\u{1F600}"),
            (SyntaxKind::STRING_ESCAPE, "\\$"),
            (SyntaxKind::DOLLAR_L_BRACE, "${"),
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
    loop {
        let l = lex(Mode::StringSingle, bad, TextSize::try_from(off).unwrap());
        bad_errs.extend(l.errors);
        if l.token.kind == SyntaxKind::EOF {
            break;
        }
        let len = usize::from(l.token.len);
        bad_tokens.push((l.token.kind, &bad[off..off + len]));
        off += len;
    }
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
        err_details(bad, &bad_errs)
            .into_iter()
            .map(|(c, t, _, _)| (c, t))
            .collect::<Vec<_>>(),
        vec![
            (Code::S008, "\\u{}"),
            (Code::S008, "\\u{1234567}"),
            (Code::S008, "\\u{110000}"),
            (Code::S008, "\\u{D800}"),
            (Code::S009, "\\q"),
            (Code::S008, "\\u{1F"),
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
fn decode_utf8_source_reports_exact_bad_byte_and_line() {
    let (valid, err) = decode_utf8_source(b"page Home() {}\n");
    assert_eq!(valid, "page Home() {}\n");
    assert_eq!(err, None);

    let (lossy, err) = decode_utf8_source(b"line1\nline2\nline3\npre\xE9post");
    assert_eq!(lossy, "line1\nline2\nline3\npre\u{FFFD}post");
    assert_eq!(err, Some((0xE9, 4)));
}
