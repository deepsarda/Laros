//! Code mode: the token stream, comments, numbers, what code refuses, and
//! two colons between names.

mod escapes_of_javascript_strings;
mod numbers;
mod python_strings;
mod refused;
mod two_colons;

use laros_diagnostics::Code;
use laros_syntax::{Mode, SyntaxKind};

use crate::{at, ldiag, lex_all_in_mode, lex_diags, tok, triv};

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
            ldiag(
                Code::S003,
                at(input, "// line", 0),
                "// line",
                "`//` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
                "Put the text between <!-- and -->. `laros fix` does this.",
            )
            .safe("<!-- line -->"),
            ldiag(
                Code::S003,
                at(input, "/* block */", 0),
                "/* block */",
                "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
                "Put the text between <!-- and -->. `laros fix` does this.",
            )
            .safe("<!-- block -->"),
            ldiag(
                Code::S005,
                66..69,
                "-->",
                "--> ends a comment, and no comment is open here",
                "Remove it, or add the <!-- it was meant to close.",
            ),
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
    assert_eq!(
        lex_diags(input, &errors),
        [ldiag(
            Code::S004,
            2..6,
            "<!--",
            "this <!-- is never closed, so the comment runs to the end of the file",
            "Close it with -->. A <!-- inside a comment opens another one, which needs its own -->.",
        )]
    );
}

/// A comment holding `-->` or `<!--` can't be rewritten as one: those would end it early or
/// open another. The fix line says so, and no safe replacement is offered.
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
    let fix = "Put the text between <!-- and -->, without the <!-- or --> it holds: inside a comment, those open or end one.";
    assert_eq!(
        lex_diags(input, &errors),
        [
            ldiag(
                Code::S042,
                0..10,
                "// a --> b",
                "`//` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
                fix
            ),
            ldiag(
                Code::S042,
                11..21,
                "/* <!-- */",
                "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
                fix
            ),
        ]
    );
}
