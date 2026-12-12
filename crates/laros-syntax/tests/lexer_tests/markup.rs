use laros_base::TextSize;
use laros_diagnostics::Code;
use laros_syntax::{Mode, SyntaxKind, lex};
use laros_test_support::{assert_contiguous_coverage, assert_lossless_round_trip};

use crate::{err_details, lex_all_in_mode, tok, triv};

#[test]
fn multi_mode_design_doc_input_line_example() {
    // Exact worked multi-mode example from docs/design.md:28284-28299:
    let input = "\n      <input type=\"checkbox\" checked=@{todo.done} on:change=@{() => mark(!todo.done)} /> @{todo.title}\n    </label>";

    let mut offset = 0usize;
    let mut trace: Vec<(Mode, SyntaxKind, &str)> = Vec::new();
    let mut lengths = Vec::new();
    let mut reconstructed = String::new();

    let mut step = |mode: Mode| -> SyntaxKind {
        let lexed = lex(mode, input, TextSize::try_from(offset).unwrap());
        assert_eq!(lexed.errors.as_slice(), &[], "unexpected error in {mode:?}");
        for p in &lexed.trivia {
            let len = usize::from(p.len);
            let s = &input[offset..offset + len];
            trace.push((mode, p.kind, s));
            reconstructed.push_str(s);
            lengths.push(len);
            offset += len;
        }
        let len = usize::from(lexed.token.len);
        if len > 0 {
            let s = &input[offset..offset + len];
            trace.push((mode, lexed.token.kind, s));
            reconstructed.push_str(s);
            lengths.push(len);
            offset += len;
        }
        lexed.token.kind
    };

    // Content: "\n      ", stops at `<`
    assert_eq!(step(Mode::Content), SyntaxKind::MARKUP_TEXT);
    assert_eq!(step(Mode::Content), SyntaxKind::EOF);
    // Tag: < input type = "
    assert_eq!(step(Mode::Tag), SyntaxKind::LT);
    assert_eq!(step(Mode::Tag), SyntaxKind::ATTR_NAME);
    assert_eq!(step(Mode::Tag), SyntaxKind::ATTR_NAME);
    assert_eq!(step(Mode::Tag), SyntaxKind::EQ);
    assert_eq!(step(Mode::Tag), SyntaxKind::STRING_OPEN);
    // AttrText: checkbox "
    assert_eq!(step(Mode::AttrText), SyntaxKind::ATTR_TEXT);
    assert_eq!(step(Mode::AttrText), SyntaxKind::STRING_CLOSE);
    // Tag: checked = @{
    assert_eq!(step(Mode::Tag), SyntaxKind::ATTR_NAME);
    assert_eq!(step(Mode::Tag), SyntaxKind::EQ);
    assert_eq!(step(Mode::Tag), SyntaxKind::AT_BRACE);
    // Code: todo . done }
    assert_eq!(step(Mode::Code), SyntaxKind::NAME);
    assert_eq!(step(Mode::Code), SyntaxKind::DOT);
    assert_eq!(step(Mode::Code), SyntaxKind::NAME);
    assert_eq!(step(Mode::Code), SyntaxKind::R_BRACE);
    // Tag: on:change = @{
    assert_eq!(step(Mode::Tag), SyntaxKind::ATTR_NAME);
    assert_eq!(step(Mode::Tag), SyntaxKind::EQ);
    assert_eq!(step(Mode::Tag), SyntaxKind::AT_BRACE);
    // Code: ( ) => mark ( ! todo . done ) }
    for expected in [
        SyntaxKind::L_PAREN,
        SyntaxKind::R_PAREN,
        SyntaxKind::FAT_ARROW,
        SyntaxKind::NAME,
        SyntaxKind::L_PAREN,
        SyntaxKind::BANG,
        SyntaxKind::NAME,
        SyntaxKind::DOT,
        SyntaxKind::NAME,
        SyntaxKind::R_PAREN,
        SyntaxKind::R_BRACE,
    ] {
        assert_eq!(step(Mode::Code), expected);
    }
    // Tag: />
    assert_eq!(step(Mode::Tag), SyntaxKind::SLASH_GT);
    // Content: " " @{
    assert_eq!(step(Mode::Content), SyntaxKind::MARKUP_TEXT);
    assert_eq!(step(Mode::Content), SyntaxKind::AT_BRACE);
    // Code: todo . title }
    assert_eq!(step(Mode::Code), SyntaxKind::NAME);
    assert_eq!(step(Mode::Code), SyntaxKind::DOT);
    assert_eq!(step(Mode::Code), SyntaxKind::NAME);
    assert_eq!(step(Mode::Code), SyntaxKind::R_BRACE);
    // Content: "\n    ", stops at `</`
    assert_eq!(step(Mode::Content), SyntaxKind::MARKUP_TEXT);
    assert_eq!(step(Mode::Content), SyntaxKind::EOF);
    // Tag: </ label >
    assert_eq!(step(Mode::Tag), SyntaxKind::LT_SLASH);
    assert_eq!(step(Mode::Tag), SyntaxKind::ATTR_NAME);
    assert_eq!(step(Mode::Tag), SyntaxKind::GT);

    assert_eq!(offset, input.len());
    assert_lossless_round_trip(input, &reconstructed);
    assert_contiguous_coverage(input, lengths);
    assert_eq!(
        trace,
        vec![
            (Mode::Content, SyntaxKind::MARKUP_TEXT, "\n      "),
            (Mode::Tag, SyntaxKind::LT, "<"),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "input"),
            (Mode::Tag, SyntaxKind::WHITESPACE, " "),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "type"),
            (Mode::Tag, SyntaxKind::EQ, "="),
            (Mode::Tag, SyntaxKind::STRING_OPEN, "\""),
            (Mode::AttrText, SyntaxKind::ATTR_TEXT, "checkbox"),
            (Mode::AttrText, SyntaxKind::STRING_CLOSE, "\""),
            (Mode::Tag, SyntaxKind::WHITESPACE, " "),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "checked"),
            (Mode::Tag, SyntaxKind::EQ, "="),
            (Mode::Tag, SyntaxKind::AT_BRACE, "@{"),
            (Mode::Code, SyntaxKind::NAME, "todo"),
            (Mode::Code, SyntaxKind::DOT, "."),
            (Mode::Code, SyntaxKind::NAME, "done"),
            (Mode::Code, SyntaxKind::R_BRACE, "}"),
            (Mode::Tag, SyntaxKind::WHITESPACE, " "),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "on:change"),
            (Mode::Tag, SyntaxKind::EQ, "="),
            (Mode::Tag, SyntaxKind::AT_BRACE, "@{"),
            (Mode::Code, SyntaxKind::L_PAREN, "("),
            (Mode::Code, SyntaxKind::R_PAREN, ")"),
            (Mode::Code, SyntaxKind::WHITESPACE, " "),
            (Mode::Code, SyntaxKind::FAT_ARROW, "=>"),
            (Mode::Code, SyntaxKind::WHITESPACE, " "),
            (Mode::Code, SyntaxKind::NAME, "mark"),
            (Mode::Code, SyntaxKind::L_PAREN, "("),
            (Mode::Code, SyntaxKind::BANG, "!"),
            (Mode::Code, SyntaxKind::NAME, "todo"),
            (Mode::Code, SyntaxKind::DOT, "."),
            (Mode::Code, SyntaxKind::NAME, "done"),
            (Mode::Code, SyntaxKind::R_PAREN, ")"),
            (Mode::Code, SyntaxKind::R_BRACE, "}"),
            (Mode::Tag, SyntaxKind::WHITESPACE, " "),
            (Mode::Tag, SyntaxKind::SLASH_GT, "/>"),
            (Mode::Content, SyntaxKind::MARKUP_TEXT, " "),
            (Mode::Content, SyntaxKind::AT_BRACE, "@{"),
            (Mode::Code, SyntaxKind::NAME, "todo"),
            (Mode::Code, SyntaxKind::DOT, "."),
            (Mode::Code, SyntaxKind::NAME, "title"),
            (Mode::Code, SyntaxKind::R_BRACE, "}"),
            (Mode::Content, SyntaxKind::MARKUP_TEXT, "\n    "),
            (Mode::Tag, SyntaxKind::LT_SLASH, "</"),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "label"),
            (Mode::Tag, SyntaxKind::GT, ">"),
        ]
    );
}

#[test]
fn content_mode_at_keywords_emails_escapes_comments_and_stray_lt() {
    let input = "bob@match.com me@@example.com <!-- c -->@if (x) @if y @else { @else if (z) a < b";
    let (items, errors) = lex_all_in_mode(Mode::Content, input);

    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::MARKUP_TEXT, "bob@match.com me", false),
            tok(SyntaxKind::MARKUP_TEXT, "@@", false),
            tok(SyntaxKind::MARKUP_TEXT, "example.com ", false),
            triv(SyntaxKind::COMMENT, "<!-- c -->"),
            tok(SyntaxKind::AT_IF, "@if", false),
            tok(SyntaxKind::MARKUP_TEXT, " (x) ", false),
            tok(SyntaxKind::AT_IF, "@if", false),
            tok(SyntaxKind::MARKUP_TEXT, " y ", false),
            tok(SyntaxKind::AT_ELSE, "@else", false),
            tok(SyntaxKind::MARKUP_TEXT, " { ", false),
            tok(SyntaxKind::AT_ELSE, "@else", false),
            tok(SyntaxKind::MARKUP_TEXT, " if (z) a ", false),
            tok(SyntaxKind::MARKUP_TEXT, "<", false),
            tok(SyntaxKind::MARKUP_TEXT, " b", false),
        ]
    );

    let err_codes: Vec<(Code, &str)> = errors
        .iter()
        .map(|e| {
            (
                e.code,
                &input[usize::from(e.range.start())..usize::from(e.range.end())],
            )
        })
        .collect();
    assert_eq!(err_codes, vec![(Code::S025, "@if"), (Code::S015, "<")]);
}

#[test]
fn markup_utf8_char_boundary_and_attr_text_at_escapes() {
    // Regression: 24-byte lookahead inside `check_at_keyword` must NEVER slice inside a multi-byte UTF-8 char.
    let utf8_content = "@if aaaaaaaaaaaaaaaaaaaaaa😀";
    let (items, errors) = lex_all_in_mode(Mode::Content, utf8_content);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::AT_IF, "@if", false),
            tok(SyntaxKind::MARKUP_TEXT, " aaaaaaaaaaaaaaaaaaaaaa😀", false),
        ]
    );
    assert_eq!(
        err_details(utf8_content, &errors)
            .into_iter()
            .map(|(c, t, _, _)| (c, t))
            .collect::<Vec<_>>(),
        vec![(Code::S025, "@if")]
    );

    // Regression: `@@` inside `Mode::AttrText` escapes literal `@` before `{` so `@@{x}` stays ATTR_TEXT!
    let attr = "a@@{x}@{y}\"";
    let mut off = 0usize;
    let mut parts = Vec::new();
    let mut errs = Vec::new();
    while off < attr.len() {
        let l = lex(Mode::AttrText, attr, TextSize::try_from(off).unwrap());
        errs.extend(l.errors);
        let len = usize::from(l.token.len);
        parts.push((l.token.kind, &attr[off..off + len]));
        off += len;
        if l.token.kind == SyntaxKind::AT_BRACE {
            let c1 = lex(Mode::Code, attr, TextSize::try_from(off).unwrap());
            let l1 = usize::from(c1.token.len);
            parts.push((c1.token.kind, &attr[off..off + l1]));
            off += l1;
            let c2 = lex(Mode::Code, attr, TextSize::try_from(off).unwrap());
            let l2 = usize::from(c2.token.len);
            parts.push((c2.token.kind, &attr[off..off + l2]));
            off += l2;
        }
    }
    assert_eq!(errs, vec![]);
    assert_eq!(
        parts,
        vec![
            (SyntaxKind::ATTR_TEXT, "a"),
            (SyntaxKind::ATTR_TEXT, "@@"),
            (SyntaxKind::ATTR_TEXT, "{x}"),
            (SyntaxKind::AT_BRACE, "@{"),
            (SyntaxKind::NAME, "y"),
            (SyntaxKind::R_BRACE, "}"),
            (SyntaxKind::STRING_CLOSE, "\""),
        ]
    );
}
