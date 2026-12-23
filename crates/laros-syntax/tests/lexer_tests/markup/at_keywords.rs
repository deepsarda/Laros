//! The `@` keywords in the text of an element (Language specification → Markup → Modes → Back to
//! code with @, rule 3): each switches to code when its construct follows, is an error when
//! something else stands after it on its line, and is text in every other case.

use laros_diagnostics::Code;
use laros_syntax::{Mode, SyntaxKind};

use crate::{LexDiag, StreamItem, at, ldiag, lex_all_in_mode, lex_diags, tok, triv};

fn text(text: &str) -> StreamItem<'_> {
    tok(SyntaxKind::MARKUP_TEXT, text, false)
}

/// The error at the first `keyword` of `input`, which reads as "an @if", or as "a @for" and "a"
/// each other one: `quoted` is the person's own text from the `@`,
/// `needs` what stands in the parentheses it lacks, and `written` the construct in full.
fn no_construct(input: &str, keyword: &str, quoted: &str, needs: &str, written: &str) -> LexDiag {
    let article = if keyword == "@if" { "an" } else { "a" };
    ldiag(
        Code::S025,
        at(input, keyword, 0),
        keyword,
        &format!(
            "`{quoted}` looks like {article} {keyword} without the parentheses around {needs}"
        ),
        &format!("Write `{written}`. To show the text \"{keyword}\", write `@{keyword}`."),
    )
}

#[test]
fn an_at_keyword_before_its_parenthesis_is_the_keyword() {
    for (word, kind) in [
        ("@if", SyntaxKind::AT_IF),
        ("@for", SyntaxKind::AT_FOR),
        ("@match", SyntaxKind::AT_MATCH),
        ("@catch", SyntaxKind::AT_CATCH),
    ] {
        for between in ["", " ", "  \t", "\n", "\r\n  "] {
            let input = format!("a {word}{between}(b) c");
            let rest = format!("{between}(b) c");
            let (items, errors) = lex_all_in_mode(Mode::Content, &input);
            assert_eq!(
                items,
                [text("a "), tok(kind, word, false), text(&rest)],
                "of {input:?}"
            );
            assert_eq!(lex_diags(&input, &errors), [], "of {input:?}");
        }
    }
}

#[test]
fn an_at_keyword_before_a_header_with_no_parentheses_is_the_keyword_and_one_error() {
    for (keyword, kind, header, needs, written) in [
        (
            "@if",
            SyntaxKind::AT_IF,
            " a && b {",
            "its condition",
            "@if (a && b) {",
        ),
        (
            "@for",
            SyntaxKind::AT_FOR,
            " Todo t of todos; key t.id {",
            "its header",
            "@for (Todo t of todos; key t.id) {",
        ),
        (
            "@match",
            SyntaxKind::AT_MATCH,
            " status {",
            "its value",
            "@match (status) {",
        ),
        (
            "@catch",
            SyntaxKind::AT_CATCH,
            " err, ctx {",
            "its parameters",
            "@catch (err, ctx) {",
        ),
        // One name is the failure's, so the fix adds the context's.
        (
            "@catch",
            SyntaxKind::AT_CATCH,
            " failure {",
            "its parameters",
            "@catch (failure, ctx) {",
        ),
        // With nothing of the person's own to write, the fix writes an example.
        (
            "@catch",
            SyntaxKind::AT_CATCH,
            " {",
            "its parameters",
            "@catch (err, ctx) {",
        ),
    ] {
        let input = format!("{keyword}{header} x }}");
        let rest = format!("{header} x }}");
        let (items, errors) = lex_all_in_mode(Mode::Content, &input);
        assert_eq!(
            items,
            [tok(kind, keyword, false), text(&rest)],
            "of {input:?}"
        );
        let quoted = format!("{keyword}{header}");
        assert_eq!(
            lex_diags(&input, &errors),
            [no_construct(&input, keyword, &quoted, needs, written)],
            "of {input:?}"
        );
    }
}

/// With no `{` on its line it's most likely a word of a sentence: an error still, and the text
/// goes on after it.
#[test]
fn an_at_keyword_before_words_with_no_brace_is_text_and_one_error() {
    for (keyword, needs, written) in [
        ("@if", "its condition", "@if (x) {"),
        ("@for", "its header", "@for (T x of xs; key x.id) {"),
        ("@match", "its value", "@match (x) {"),
        ("@catch", "its parameters", "@catch (err, ctx) {"),
    ] {
        let input = format!("use {keyword} when needed\nand {{");
        let (items, errors) = lex_all_in_mode(Mode::Content, &input);
        assert_eq!(
            items,
            [text("use "), text(keyword), text(" when needed\nand {")],
            "of {input:?}"
        );
        let quoted = format!("{keyword} when needed");
        assert_eq!(
            lex_diags(&input, &errors),
            [no_construct(&input, keyword, &quoted, needs, written)],
            "of {input:?}"
        );
    }
}

#[test]
fn an_at_keyword_that_is_part_of_a_word_or_ends_a_sentence_is_text() {
    for input in [
        "bob@match.com",
        "me@format.io",
        "@iffy @if-only @if_ @if1 @if.",
        "@elsewhere @else.",
        "@if",
        "@if ",
        "@if\n",
        "@if, @for! @match: @catch;",
        "@IF (a) @ if (a)",
        "else { x } if (a) for (b)",
    ] {
        let (items, errors) = lex_all_in_mode(Mode::Content, input);
        assert_eq!(items, [text(input)], "of {input:?}");
        assert_eq!(lex_diags(input, &errors), [], "of {input:?}");
    }
}

#[test]
fn two_at_signs_before_a_keyword_or_a_brace_write_one() {
    let input = "@@if (a) { @@{b} @@else { @@catch x {";
    let (items, errors) = lex_all_in_mode(Mode::Content, input);
    assert_eq!(
        items,
        [
            text("@@"),
            text("if (a) { "),
            text("@@"),
            text("{b} "),
            text("@@"),
            text("else { "),
            text("@@"),
            text("catch x {"),
        ]
    );
    assert_eq!(lex_diags(input, &errors), []);
}

#[test]
fn comment_marks_of_javascript_are_text_in_an_element() {
    let input = "see https://a.b/c /* d */ // e\n<!-- f -->g";
    let (items, errors) = lex_all_in_mode(Mode::Content, input);
    assert_eq!(
        items,
        [
            text("see https://a.b/c /* d */ // e\n"),
            triv(SyntaxKind::COMMENT, "<!-- f -->"),
            text("g"),
        ]
    );
    assert_eq!(lex_diags(input, &errors), []);
}
