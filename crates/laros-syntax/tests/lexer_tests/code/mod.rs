//! Code mode: the token stream, comments, numbers, what code refuses, and
//! two colons between names.

mod characters_nobody_can_see;
mod numbers;
mod patterns_between_slashes;
mod refused;
mod strings_in_other_quotes;
mod two_colons;

use laros_diagnostics::messages::{S004, S022};
use laros_syntax::{Mode, SyntaxKind};

use crate::{at, ldiag, lex_all_in_mode, lex_diags, mended_comment, refused_comment, tok, triv};

#[test]
fn generics_comments_and_a_break_before_after_a_multiline_comment() {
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
fn javascript_comments_and_a_stray_comment_close_are_errors_with_safe_rewrites() {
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
    assert_eq!(
        lex_diags(input, &errors),
        [
            mended_comment(at(input, "//", 0).start, "// line", "<!-- line -->"),
            mended_comment(at(input, "/*", 0).start, "/* block */", "<!-- block -->"),
            ldiag(
                S022 {
                    close: "-->",
                    open: "<!--"
                },
                66..69,
                "-->"
            )
            .not_safe(""),
        ]
    );
}

#[test]
fn an_unclosed_nested_comment_runs_to_the_end_of_the_file() {
    let input = "x <!-- <!-- inner -->";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(
        items,
        vec![
            tok(SyntaxKind::NAME, "x", false),
            triv(SyntaxKind::WHITESPACE, " "),
            triv(SyntaxKind::COMMENT, "<!-- <!-- inner -->"),
        ]
    );
    assert_eq!(lex_diags(input, &errors), [ldiag(S004 {}, 2..6, "<!--")]);
}

/// A comment holding `-->` or `<!--` can't be rewritten as one: those would end it early or
/// open another. So there's no replacement.
#[test]
fn a_javascript_comment_holding_comment_delimiters_gets_no_safe_rewrite() {
    let input = "// a --> b\n/* <!-- */";
    let (items, errors) = lex_all_in_mode(Mode::Code, input);
    assert_eq!(
        items,
        vec![
            triv(SyntaxKind::COMMENT, "// a --> b"),
            triv(SyntaxKind::NEWLINE, "\n"),
            triv(SyntaxKind::COMMENT, "/* <!-- */"),
        ]
    );
    assert_eq!(
        lex_diags(input, &errors),
        [
            refused_comment(0, "// a --> b"),
            refused_comment(11, "/* <!-- */"),
        ]
    );
}
