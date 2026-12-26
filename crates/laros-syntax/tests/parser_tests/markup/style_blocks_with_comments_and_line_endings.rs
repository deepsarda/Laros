//! What stands between the words of a `style` block's CSS. "Comments are `<!-- -->`, as in code and
//! markup. They're taken out before any CSS tool reads the block, so CSS never sees one" (Language
//! specification → Styles → Syntax, rule 4), and "line endings may be `\n` or `\r\n`" (Lexical
//! structure → Source text). So neither a comment nor a line ending is ever part of a CSS token,
//! wherever it touches one.

use laros_diagnostics::messages::S022;
use laros_syntax::{SyntaxKind, SyntaxNode};

use crate::{Checked, Entry, assert_errors, assert_parse, at, check, diag};

/// A component whose `style` block holds `css`.
fn component_with(css: &str) -> String {
    format!("component C() {{\n  <p>x</p>\n  style {{\n    {css}\n  }}\n}}\n")
}

/// Every token of the one `style` block under `root`, trivia too.
fn tokens_of_style(root: &SyntaxNode) -> Vec<(SyntaxKind, String)> {
    let mut blocks = root
        .descendants()
        .filter(|node| node.kind() == SyntaxKind::STYLE_BLOCK);
    let block = blocks.next().expect("a style block");
    assert!(blocks.next().is_none(), "one style block");
    block
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .map(|token| (token.kind(), token.text().to_owned()))
        .collect()
}

/// The tokens of a `style` block that holds `css`, with no error: the CSS, then the comments.
fn css_and_comments(css: &str) -> (Vec<(SyntaxKind, String)>, Vec<String>) {
    let input = component_with(css);
    let checked = check(Entry::File, &input);
    assert_eq!(checked.diags, [], "{input:?}");
    let (trivia, css): (Vec<_>, Vec<_>) = tokens_of_style(&checked.root())
        .into_iter()
        .partition(|(kind, _)| kind.is_trivia());
    let comments = trivia
        .into_iter()
        .filter(|(kind, _)| *kind == SyntaxKind::COMMENT)
        .map(|(_, text)| text)
        .collect();
    (css, comments)
}

/// The `§` is where the comment stands. What it holds is no CSS: a brace or a quote in it opens and
/// closes nothing.
#[test]
fn a_comment_that_touches_css_is_a_comment_and_the_css_reads_as_with_a_blank_there() {
    for css in [
        "p { margin: 0§ auto; }",
        "p { margin: 0 §auto; }",
        "p { margin:§ 0 auto; }",
        "p { margin§ : 0 auto; }",
        "p { margin: 0 auto;§ }",
        "p { margin: 0 auto§; }",
        "p {§ margin: 0 auto; }",
        "p§ { margin: 0 auto; }",
        "p { margin: 0 auto; }§ b { margin: 0 }",
        "p { content: \"a\"§ \"b\"; }",
        "p { background: url(a.png)§ red; }",
        "@media§ (max-width: 600px) { p { margin: 0 } }",
    ] {
        for comment in [
            "<!-- top -->",
            "<!---->",
            "<!-- } -->",
            "<!-- it's \"one -->",
            "<!-- a\n  b -->",
        ] {
            let input = css.replace('§', comment);
            let (tokens, comments) = css_and_comments(&input);
            assert_eq!(comments, [comment], "{input:?}");
            let (with_a_blank, _) = css_and_comments(&css.replace('§', " "));
            assert_eq!(tokens, with_a_blank, "{input:?}");
        }
    }
}

/// A `-->` with no `<!--` is an error, and still a comment: the CSS around it reads as if it weren't there.
#[test]
fn a_comment_close_too_many_in_a_style_block_is_one_error_and_no_css() {
    let (close, open) = ("-->", "<!--");
    for css in [
        "p { margin: 0§ auto; }",
        "p { margin: 0 auto; § }",
        "p { margin: 0 auto; } §",
        "<!-- a -->§ p { margin: 0 auto; }",
    ] {
        let input = component_with(&css.replace('§', close));
        let nth = css.matches(close).count();
        let error = diag(S022 { close, open }, at(&input, close, nth), close).not_safe("");
        let checked = assert_errors(Entry::File, &input, &[error]);
        let mut found = tokens_of_style(&checked.root());
        found.retain(|(kind, _)| !kind.is_trivia());
        let (with_a_blank, _) = css_and_comments(&css.replace('§', " "));
        assert_eq!(found, with_a_blank, "{input:?}");
    }
}

#[test]
fn the_tree_of_a_comment_right_after_a_styles_value() {
    let input = component_with("p { margin: 0<!-- top --> auto; }");
    assert_parse(
        "style_value_with_a_comment_right_after_it",
        Entry::File,
        &input,
        &[],
    );
}

/// CSS whose lines end after each kind of token there is, and after a comment.
const LINES: &str = concat!(
    "component C() {\n",
    "  <p>x</p>\n",
    "  style {\n",
    "\n",
    "    p,\n",
    "    .a\n",
    "    {\n",
    "      margin: 0\n",
    "        auto;\n",
    "      content: \"a\"\n",
    "        \"b\";\n",
    "      background: url(a.png)\n",
    "        red;   <!-- a note -->\n",
    "      <!-- a note\n",
    "        over lines -->\n",
    "    }\n",
    "    @media (max-width: 600px) {\n",
    "      .b { c: d\\\n",
    "      }\n",
    "    }\n",
    "  }\n",
    "}\n",
);

#[test]
fn a_windows_line_ending_in_a_style_block_is_a_line_break_and_never_css() {
    let read = |input: &str| -> Checked {
        let checked = check(Entry::File, input);
        assert_eq!(checked.diags, [], "{input:?}");
        checked
    };
    let on_windows = LINES.replace('\n', "\r\n");
    let tokens = tokens_of_style(&read(&on_windows).root());
    let misread: Vec<_> = tokens
        .iter()
        .filter(|(kind, _)| *kind != SyntaxKind::COMMENT)
        .filter(|(kind, text)| text.contains('\r') != (*kind == SyntaxKind::NEWLINE))
        .collect();
    assert!(
        misread.is_empty(),
        "every `\\r` is part of a line break, and every line break has one, but not in {misread:?}"
    );
    let meant: Vec<_> = tokens_of_style(&read(LINES).root())
        .into_iter()
        .map(|(kind, text)| (kind, text.replace('\n', "\r\n")))
        .collect();
    assert_eq!(tokens, meant);
}

#[test]
fn the_tree_of_a_style_block_with_windows_line_endings() {
    let input =
        component_with("p {\n      margin: 0;\n      color: red\n    }").replace('\n', "\r\n");
    assert_parse(
        "style_block_with_windows_line_endings",
        Entry::File,
        &input,
        &[],
    );
}
