//! A comment opened in a string's `${ }` and never closed there. "An ordinary string sits on one
//! line, and so does the code inside a `${ }`" (Language specification → Lexical structure →
//! Strings), so the hole ends at its line, and a mistake below it is an error of its own: "one
//! mistake gives one message" (Compiler → 12. Diagnostics), and two give two.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at the `${` of `input`, whose `}` the comment holds.
fn hole_left_open(input: &str) -> Diag {
    diag(
        Code::S046,
        at(input, "${", 0),
        "${",
        "this `${` isn't closed on its line",
        "Put the expression on one line, or compute it into a constant first.",
    )
}

/// The error after the `=` of `number x =`.
fn no_value(input: &str) -> Diag {
    let end = at(input, "number x =", 0).end;
    diag(
        Code::S065,
        end..end,
        "",
        "a value is missing after `=`",
        "Write the value, or remove the `=`.",
    )
}

#[test]
fn a_value_missing_below_a_comment_opened_in_a_strings_hole_is_an_error_beside_the_holes() {
    for (name, comment) in [
        ("a_missing_value_below_a_block_comment_in_a_hole", "/*"),
        ("a_missing_value_below_a_markup_comment_in_a_hole", "<!--"),
        ("a_missing_value_below_a_line_comment_in_a_hole", "//"),
    ] {
        let input = format!("string s = \"${{{comment} }}\"\nnumber x =\ny = 1\n");
        let expected = [hole_left_open(&input), no_value(&input)];
        let checked = assert_parse(name, Entry::Body, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 2, "{input:?}");
        assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 1, "{input:?}");
    }
}

/// The `*/` many lines down is another comment's, so nothing between the two is one.
#[test]
fn a_comments_end_many_lines_below_a_strings_hole_does_not_hide_the_lines_between() {
    let input = concat!(
        "string s = \"${/* }\"\n",
        "number x =\n",
        "y = 1\n",
        "a()\nb()\nc()\nd()\ne()\nf()\ng()\nh()\n",
        "z = 1 /* i */\n",
        "j()\n",
    );
    let checked = assert_parse(
        "a_comments_end_many_lines_below_a_strings_hole",
        Entry::Body,
        input,
        &[
            hole_left_open(input),
            no_value(input),
            diag(
                Code::S003,
                at(input, "/* i */", 0),
                "/* i */",
                "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
                "Put the text between <!-- and -->. `laros fix` does this.",
            )
            .safe("<!-- i -->"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::EXPR_STMT), 9);
}
