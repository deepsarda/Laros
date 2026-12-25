//! The `@` keywords in the text of an element (Language specification → Markup → Modes → Back to
//! code with @, rule 3): each switches to code when its construct follows, or its header without the
//! parentheses, is an error when other words stand after it on its line, and is text in every other
//! case.

use laros_diagnostics::{Arg, NoteId, messages::S025};
use laros_syntax::{Mode, SyntaxKind};

use crate::{LexDiag, StreamItem, at, ldiag, lex_all_in_mode, lex_diags, tok, triv};

fn text(text: &str) -> StreamItem<'_> {
    tok(SyntaxKind::MARKUP_TEXT, text, false)
}

/// The error at the first `keyword` of `input`, which reads as "an @if", or as "a @for" and "a"
/// each other one: `quoted` is the person's own text from the `@`,
/// `needs` what stands in the parentheses it lacks, and `written` the construct in full.
fn no_construct(
    input: &str,
    keyword: &str,
    quoted: &str,
    needs: impl Into<Arg>,
    written: &str,
) -> LexDiag {
    let article = if keyword == "@if" { "an" } else { "a" };
    ldiag(
        S025 {
            found: quoted,
            word: format!("{article} {keyword}"),
            missing: needs,
            fix: NoteId::WriteIt.with([written]),
            text: keyword,
            escaped: format!("\\{keyword}"),
        },
        at(input, keyword, 0),
        keyword,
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

/// It's the keyword here too, and the error is the parser's, which reads the header
/// (`parser_tests/markup/headers_without_their_parentheses.rs`).
#[test]
fn an_at_keyword_before_a_header_with_no_parentheses_is_the_keyword() {
    for (keyword, kind, header) in [
        ("@if", SyntaxKind::AT_IF, " a && b {"),
        ("@for", SyntaxKind::AT_FOR, " Todo t of todos; key t.id {"),
        ("@match", SyntaxKind::AT_MATCH, " status {"),
        ("@catch", SyntaxKind::AT_CATCH, " err, ctx {"),
        ("@catch", SyntaxKind::AT_CATCH, " failure {"),
        ("@catch", SyntaxKind::AT_CATCH, " {"),
    ] {
        let input = format!("{keyword}{header} x }}");
        let rest = format!("{header} x }}");
        let (items, errors) = lex_all_in_mode(Mode::Content, &input);
        assert_eq!(
            items,
            [tok(kind, keyword, false), text(&rest)],
            "of {input:?}"
        );
        assert_eq!(lex_diags(&input, &errors), [], "of {input:?}");
    }
}

/// With no `{` on its line it's most likely a word of a sentence: an error still, and the text
/// goes on after it.
#[test]
fn an_at_keyword_before_words_with_no_brace_is_text_and_one_error() {
    for (keyword, needs, written) in [
        ("@if", Arg::from(NoteId::ParensAroundCondition), "@if (x) {"),
        (
            "@for",
            Arg::from(NoteId::ParensAroundHeader),
            "@for (T x of xs; key x.id) {",
        ),
        (
            "@match",
            Arg::from(NoteId::ParensAroundValue),
            "@match (x) {",
        ),
        (
            "@catch",
            Arg::from(NoteId::ParensAroundParameters),
            "@catch (err, ctx) {",
        ),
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
fn a_backslash_before_an_at_sign_makes_a_keyword_or_an_insertion_text() {
    let input = "\\@if (a) { \\@{b} \\@else { \\@catch x {";
    let (items, errors) = lex_all_in_mode(Mode::Content, input);
    assert_eq!(
        items,
        [
            text("\\@"),
            text("if (a) { "),
            text("\\@"),
            text("{b} "),
            text("\\@"),
            text("else { "),
            text("\\@"),
            text("catch x {"),
        ]
    );
    assert_eq!(lex_diags(input, &errors), []);
}

/// "`@@` is two signs", and "two `\` in front of a sign write one, and the sign then does what it always
/// does" (Language specification → Markup → Modes → Back to code with @, rule 8).
#[test]
fn a_keyword_behind_another_at_sign_or_an_even_row_of_backslashes_is_one() {
    let input = "@@if (a) { \\\\@for (b) { \\\\\\@match (c) {";
    let (items, errors) = lex_all_in_mode(Mode::Content, input);
    assert_eq!(
        items,
        [
            text("@"),
            tok(SyntaxKind::AT_IF, "@if", false),
            text(" (a) { "),
            text("\\\\"),
            tok(SyntaxKind::AT_FOR, "@for", false),
            text(" (b) { "),
            text("\\\\\\@"),
            text("match (c) {"),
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
