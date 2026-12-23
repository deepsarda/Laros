//! A carriage return with no line feed after it is an error only where it would be a character
//! no token takes: in code. In a comment, in markup text and in a quoted attribute value it is a
//! character of the text, with no error, and the token around it keeps it (Language
//! specification → Lexical structure → Source text: "outside a string, a comment and markup
//! text"). It is never a line break there either: a line break is a line feed, or a carriage
//! return and a line feed (Lexical structure → Statements and line breaks).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, at, diag};

/// The text of every token of `kind`, in order.
fn texts_of(checked: &crate::Checked, kind: SyntaxKind) -> Vec<String> {
    checked
        .root()
        .descendants_with_tokens()
        .filter_map(|e| e.into_token())
        .filter(|t| t.kind() == kind)
        .map(|t| t.text().to_owned())
        .collect()
}

#[test]
fn a_lone_carriage_return_in_a_comment_in_code_is_comment_text() {
    let input = "x = 1 <!-- a\rb -->\ny = 2\n";
    let checked = assert_parse("lone_cr_in_a_code_comment", Entry::Body, input, &[]);
    assert_eq!(texts_of(&checked, SyntaxKind::COMMENT), ["<!-- a\rb -->"]);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 2);
}

#[test]
fn a_lone_carriage_return_in_a_comment_at_a_files_top_level_is_comment_text() {
    let input = "<!-- a\rb -->\nnumber b = 2\n";
    let checked = assert_parse("lone_cr_in_a_top_level_comment", Entry::File, input, &[]);
    assert_eq!(texts_of(&checked, SyntaxKind::COMMENT), ["<!-- a\rb -->"]);
}

#[test]
fn a_lone_carriage_return_in_markup_text_is_text() {
    let input = "<p>a\rb</p>\n";
    let checked = assert_parse("lone_cr_in_markup_text", Entry::Content, input, &[]);
    // The second text is the line feed after `</p>`, at the content's top level.
    assert_eq!(texts_of(&checked, SyntaxKind::MARKUP_TEXT), ["a\rb", "\n"]);
}

#[test]
fn a_lone_carriage_return_in_a_comment_in_markup_is_comment_text() {
    let input = "<p>a<!-- b\rc -->d</p>\n";
    let checked = assert_parse("lone_cr_in_a_markup_comment", Entry::Content, input, &[]);
    assert_eq!(texts_of(&checked, SyntaxKind::COMMENT), ["<!-- b\rc -->"]);
}

#[test]
fn a_lone_carriage_return_in_a_quoted_attribute_value_is_text() {
    let input = "<p class=\"a\rb\">x</p>\n";
    let checked = assert_parse("lone_cr_in_attribute_text", Entry::Content, input, &[]);
    assert_eq!(texts_of(&checked, SyntaxKind::ATTR_TEXT), ["a\rb"]);
}

/// The contrast: in code the same character is one error, skipped as trivia.
#[test]
fn a_lone_carriage_return_in_code_is_one_error() {
    let input = "x = 1\ry = 2\n";
    assert_parse(
        "lone_cr_in_code",
        Entry::Body,
        input,
        &[diag(
            Code::S040,
            at(input, "\r", 0),
            "\r",
            "U+000D, a lone carriage return, can't stand in code",
            "Use LF (`\\n`) or CRLF (`\\r\\n`) line endings.",
        )],
    );
}
