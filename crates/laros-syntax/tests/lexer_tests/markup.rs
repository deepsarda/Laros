use laros_base::TextSize;
use laros_diagnostics::Code;
use laros_syntax::{Mode, SyntaxKind, lex};
use laros_test_support::{assert_contiguous_coverage, assert_lossless_round_trip};

use crate::{at, ldiag, lex_all_in_mode, lex_diags, test_file, tok, triv};

mod at_keywords;
mod stray_less_than;
mod tag_words;

#[test]
fn multi_mode_design_doc_input_line_example() {
    // Exact worked multi-mode example from Compiler → 10. The front end → The lexers → How one
    // mode is built:
    let input = "\n      <input type=\"checkbox\" checked=@{todo.done} on:change=@{() => mark(!todo.done)} /> @{todo.title}\n    </label>";

    let mut offset = 0usize;
    // Each piece with its mode, its kind, its text and, for a token, its `break_before`: "a
    // line break since the last token that isn't trivia". A line break inside markup text is
    // the text's, not trivia, so no token after one has it set; trivia has none of its own.
    let mut trace: Vec<(Mode, SyntaxKind, &str, bool)> = Vec::new();
    let mut lengths = Vec::new();
    let mut reconstructed = String::new();

    let mut step = |mode: Mode| -> SyntaxKind {
        let lexed = lex(
            &test_file(),
            mode,
            input,
            TextSize::try_from(offset).unwrap(),
        );
        assert_eq!(lexed.errors.as_slice(), &[], "unexpected error in {mode:?}");
        for p in &lexed.trivia {
            let len = usize::from(p.len);
            let s = &input[offset..offset + len];
            trace.push((mode, p.kind, s, false));
            reconstructed.push_str(s);
            lengths.push(len);
            offset += len;
        }
        let len = usize::from(lexed.token.len);
        if len > 0 {
            let s = &input[offset..offset + len];
            trace.push((mode, lexed.token.kind, s, lexed.token.break_before));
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
            (Mode::Content, SyntaxKind::MARKUP_TEXT, "\n      ", false),
            (Mode::Tag, SyntaxKind::LT, "<", false),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "input", false),
            (Mode::Tag, SyntaxKind::WHITESPACE, " ", false),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "type", false),
            (Mode::Tag, SyntaxKind::EQ, "=", false),
            (Mode::Tag, SyntaxKind::STRING_OPEN, "\"", false),
            (Mode::AttrText, SyntaxKind::ATTR_TEXT, "checkbox", false),
            (Mode::AttrText, SyntaxKind::STRING_CLOSE, "\"", false),
            (Mode::Tag, SyntaxKind::WHITESPACE, " ", false),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "checked", false),
            (Mode::Tag, SyntaxKind::EQ, "=", false),
            (Mode::Tag, SyntaxKind::AT_BRACE, "@{", false),
            (Mode::Code, SyntaxKind::NAME, "todo", false),
            (Mode::Code, SyntaxKind::DOT, ".", false),
            (Mode::Code, SyntaxKind::NAME, "done", false),
            (Mode::Code, SyntaxKind::R_BRACE, "}", false),
            (Mode::Tag, SyntaxKind::WHITESPACE, " ", false),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "on:change", false),
            (Mode::Tag, SyntaxKind::EQ, "=", false),
            (Mode::Tag, SyntaxKind::AT_BRACE, "@{", false),
            (Mode::Code, SyntaxKind::L_PAREN, "(", false),
            (Mode::Code, SyntaxKind::R_PAREN, ")", false),
            (Mode::Code, SyntaxKind::WHITESPACE, " ", false),
            (Mode::Code, SyntaxKind::FAT_ARROW, "=>", false),
            (Mode::Code, SyntaxKind::WHITESPACE, " ", false),
            (Mode::Code, SyntaxKind::NAME, "mark", false),
            (Mode::Code, SyntaxKind::L_PAREN, "(", false),
            (Mode::Code, SyntaxKind::BANG, "!", false),
            (Mode::Code, SyntaxKind::NAME, "todo", false),
            (Mode::Code, SyntaxKind::DOT, ".", false),
            (Mode::Code, SyntaxKind::NAME, "done", false),
            (Mode::Code, SyntaxKind::R_PAREN, ")", false),
            (Mode::Code, SyntaxKind::R_BRACE, "}", false),
            (Mode::Tag, SyntaxKind::WHITESPACE, " ", false),
            (Mode::Tag, SyntaxKind::SLASH_GT, "/>", false),
            (Mode::Content, SyntaxKind::MARKUP_TEXT, " ", false),
            (Mode::Content, SyntaxKind::AT_BRACE, "@{", false),
            (Mode::Code, SyntaxKind::NAME, "todo", false),
            (Mode::Code, SyntaxKind::DOT, ".", false),
            (Mode::Code, SyntaxKind::NAME, "title", false),
            (Mode::Code, SyntaxKind::R_BRACE, "}", false),
            (Mode::Content, SyntaxKind::MARKUP_TEXT, "\n    ", false),
            (Mode::Tag, SyntaxKind::LT_SLASH, "</", false),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "label", false),
            (Mode::Tag, SyntaxKind::GT, ">", false),
        ]
    );
}

/// `break_before` across the switches between Tag and Code: a line break between a tag's
/// attributes, inside a hole before its value, and before a tag's `/>` is trivia, so the token
/// after each has it set, whichever mode reads that token; a token with only spaces before it
/// has it clear.
#[test]
fn break_before_is_set_after_a_line_break_in_tag_and_code_modes() {
    let input = "<input\n  type=@{\n    a}\n/>";
    let mut offset = 0usize;
    let mut trace: Vec<(Mode, SyntaxKind, &str, bool)> = Vec::new();
    for mode in [
        Mode::Tag,
        Mode::Tag,
        Mode::Tag,
        Mode::Tag,
        Mode::Tag,
        Mode::Code,
        Mode::Code,
        Mode::Tag,
    ] {
        let lexed = lex(
            &test_file(),
            mode,
            input,
            TextSize::try_from(offset).unwrap(),
        );
        assert_eq!(lexed.errors.as_slice(), &[], "unexpected error in {mode:?}");
        for piece in &lexed.trivia {
            let len = usize::from(piece.len);
            trace.push((mode, piece.kind, &input[offset..offset + len], false));
            offset += len;
        }
        let len = usize::from(lexed.token.len);
        trace.push((
            mode,
            lexed.token.kind,
            &input[offset..offset + len],
            lexed.token.break_before,
        ));
        offset += len;
    }
    assert_eq!(offset, input.len());
    assert_eq!(
        trace,
        vec![
            (Mode::Tag, SyntaxKind::LT, "<", false),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "input", false),
            (Mode::Tag, SyntaxKind::NEWLINE, "\n", false),
            (Mode::Tag, SyntaxKind::WHITESPACE, "  ", false),
            (Mode::Tag, SyntaxKind::ATTR_NAME, "type", true),
            (Mode::Tag, SyntaxKind::EQ, "=", false),
            (Mode::Tag, SyntaxKind::AT_BRACE, "@{", false),
            (Mode::Code, SyntaxKind::NEWLINE, "\n", false),
            (Mode::Code, SyntaxKind::WHITESPACE, "    ", false),
            (Mode::Code, SyntaxKind::NAME, "a", true),
            (Mode::Code, SyntaxKind::R_BRACE, "}", false),
            (Mode::Tag, SyntaxKind::NEWLINE, "\n", false),
            (Mode::Tag, SyntaxKind::SLASH_GT, "/>", true),
        ]
    );
}

/// The `@` of an `@else` is a token of its own, and the parser, which knows whether an `@if`'s
/// block stands before it, says what's wrong. The word after it is code there, and text here.
#[test]
fn content_mode_ends_the_text_at_an_at_else_with_its_construct_and_reports_nothing() {
    let (items, errors) = lex_all_in_mode(Mode::Content, "hi @else { x } @else if (b) { y }");
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::MARKUP_TEXT, "hi ", false),
            tok(SyntaxKind::AT, "@", false),
            tok(SyntaxKind::MARKUP_TEXT, "else { x } ", false),
            tok(SyntaxKind::AT, "@", false),
            tok(SyntaxKind::MARKUP_TEXT, "else if (b) { y }", false),
        ]
    );
    assert_eq!(errors, []);
}

#[test]
fn content_mode_at_keywords_emails_escapes_comments_and_stray_lt() {
    let input =
        "bob@match.com me@@example.com <!-- c -->@if (x) @if y { else { @@else if (z) a < b";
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
            tok(SyntaxKind::MARKUP_TEXT, " y { else { ", false),
            tok(SyntaxKind::MARKUP_TEXT, "@@", false),
            tok(SyntaxKind::MARKUP_TEXT, "else if (z) a ", false),
            tok(SyntaxKind::MARKUP_TEXT, "<", false),
            tok(SyntaxKind::MARKUP_TEXT, " b", false),
        ]
    );

    assert_eq!(
        lex_diags(input, &errors),
        [
            // The quote runs to the `{`, and the fix puts the person's own condition in
            // parentheses (Language specification → Markup → Modes → Back to code with @, the printed errors).
            ldiag(
                Code::S025,
                at(input, "@if", 1),
                "@if",
                "`@if y {` looks like an @if without the parentheses around its condition",
                "Write `@if (y) {`. To show the text \"@if\", write `@@if`.",
            ),
            // The fix ends with the person's own text, back to the `{` before it (Language
            // specification → Markup → Text, the printed error).
            ldiag(
                Code::S015,
                at(input, "<", 1),
                "<",
                "a < in text always starts a tag or a comment, and this one starts neither",
                "Write &lt; for the character: else if (z) a &lt; b.",
            )
            .safe("&lt;"),
        ]
    );
}

#[test]
fn markup_utf8_char_boundary_and_attr_text_at_escapes() {
    // Regression: 24-byte lookahead inside `check_at_keyword` must NEVER slice inside a multi-byte UTF-8 char.
    let utf8_content = "@if aaaaaaaaaaaaaaaaaaaaaa😀 {";
    let (items, errors) = lex_all_in_mode(Mode::Content, utf8_content);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::AT_IF, "@if", false),
            tok(
                SyntaxKind::MARKUP_TEXT,
                " aaaaaaaaaaaaaaaaaaaaaa😀 {",
                false
            ),
        ]
    );
    assert_eq!(
        lex_diags(utf8_content, &errors),
        [ldiag(
            Code::S025,
            0..3,
            "@if",
            "`@if aaaaaaaaaaaaaaaaaaaaaa😀 {` looks like an @if without the parentheses around its condition",
            "Write `@if (aaaaaaaaaaaaaaaaaaaaaa😀) {`. To show the text \"@if\", write `@@if`.",
        )]
    );

    // Regression: `@@` inside `Mode::AttrText` escapes literal `@` before `{` so `@@{x}` stays ATTR_TEXT!
    let attr = "a@@{x}@{y}\"";
    let mut off = 0usize;
    let mut parts = Vec::new();
    let mut errs = Vec::new();
    let mut reconstructed = String::new();
    while off < attr.len() {
        let l = lex(
            &test_file(),
            Mode::AttrText,
            attr,
            TextSize::try_from(off).unwrap(),
        );
        assert!(l.trivia.is_empty(), "AttrText must not emit trivia");
        errs.extend(l.errors);
        let len = usize::from(l.token.len);
        let slice = &attr[off..off + len];
        parts.push((l.token.kind, slice));
        reconstructed.push_str(slice);
        off += len;
        if l.token.kind == SyntaxKind::AT_BRACE {
            let c1 = lex(
                &test_file(),
                Mode::Code,
                attr,
                TextSize::try_from(off).unwrap(),
            );
            assert!(c1.trivia.is_empty());
            let l1 = usize::from(c1.token.len);
            let s1 = &attr[off..off + l1];
            parts.push((c1.token.kind, s1));
            reconstructed.push_str(s1);
            off += l1;
            let c2 = lex(
                &test_file(),
                Mode::Code,
                attr,
                TextSize::try_from(off).unwrap(),
            );
            assert!(c2.trivia.is_empty());
            let l2 = usize::from(c2.token.len);
            let s2 = &attr[off..off + l2];
            parts.push((c2.token.kind, s2));
            reconstructed.push_str(s2);
            off += l2;
        }
    }
    assert_lossless_round_trip(attr, &reconstructed);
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
