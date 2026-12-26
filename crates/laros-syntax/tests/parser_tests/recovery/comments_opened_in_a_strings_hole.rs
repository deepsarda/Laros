//! A comment opened in a string's `@{ }` and never closed there. "An ordinary string sits on one
//! line, and so does the code inside a `@{ }`" (Language specification → Lexical structure →
//! Strings), so the hole ends at its line, and a mistake below it is an error of its own: "one
//! mistake gives one message" (Compiler → 12. Diagnostics), and two give two.

use laros_diagnostics::{
    NoteId,
    messages::{S003, S046, S065},
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_tree, at, diag};

/// The error at the `@{` of `input`, whose `}` the comment holds.
fn hole_left_open(input: &str) -> Diag {
    diag(S046 { sign: "@{" }, at(input, "@{", 0), "@{")
}

/// The error after the `=` of `number x =`.
fn no_value(input: &str) -> Diag {
    let end = at(input, "number x =", 0).end;
    diag(
        S065 {
            sign: "=",
            what: NoteId::MissingValue,
        },
        end..end,
        "",
    )
}

#[test]
fn a_value_missing_below_a_comment_opened_in_a_strings_hole_is_an_error_beside_the_holes() {
    for comment in ["/*", "<!--", "//"] {
        let input = format!("string s = \"@{{{comment} }}\"\nnumber x =\ny = 1\n");
        let expected = [hole_left_open(&input), no_value(&input)];
        let checked = assert_errors(Entry::Body, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 1, "{input:?}");
    }
}

/// The `*/` many lines down is another comment's, so nothing between the two is one.
#[test]
fn a_comments_end_many_lines_below_a_strings_hole_does_not_hide_the_lines_between() {
    let input = concat!(
        "string s = \"@{/* }\"\n",
        "number x =\n",
        "y = 1\n",
        "a()\nb()\nc()\nd()\ne()\nf()\ng()\nh()\n",
        "z = 1 /* i */\n",
        "j()\n",
    );
    let checked = assert_errors(
        Entry::Body,
        input,
        &[
            hole_left_open(input),
            no_value(input),
            diag(
                S003 {
                    sign: "/*",
                    fix: NoteId::PutInCommentMarks,
                },
                at(input, "/* i */", 0),
                "/* i */",
            )
            .safe("<!-- i -->"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::EXPR_STMT), 9);
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_comments_opened_in_a_strings_hole() {
    assert_tree(
        "a_missing_value_below_a_block_comment_in_a_hole",
        Entry::Body,
        "string s = \"@{/* }\"\nnumber x =\ny = 1\n",
    );
}
