//! JavaScript's comments that `laros fix` leaves alone, "because only you know where they end: a `/*` that's
//! never closed; a comment that holds a `<!--` or a `-->`; and, in a tag, one with the tag's `>` or `/>`
//! behind it on its line" (Language specification → Lexical structure → Comments, rule 4). Each is one error
//! with no edit, and what stands around it reads as it does around `<!-- -->`. A comment whose end is known
//! keeps its edit, whatever is in it.

use crate::around::{assert_none, differs};
use crate::correct_holes::left_open::assert_an_error;
use crate::{Entry, mended_comment, refused_comment};

/// Tags with `§` for a comment.
const TAGS: [(Entry, &str); 5] = [
    (Entry::Content, "<p id=\"d\" §>x</p>\n<i>w</i>\n"),
    (Entry::Content, "<p §\n  class=\"a\">x</p>\n<i>w</i>\n"),
    (Entry::Content, "<p>x</p §>\n<i>w</i>\n"),
    (Entry::Body, "x = <Card §/>\ny = 1\n"),
    (Entry::Body, "string s = \"a @{<p §>x</p>}\"\ny = 1\n"),
];

/// One that's never closed, and one that holds a comment of Laros. A `//` ends before the `>` on its line,
/// which could be the comment's.
#[test]
fn a_comment_in_a_tag_whose_end_is_a_guess_is_one_error_with_no_edit() {
    let mut wrong = Vec::new();
    let comments = ["/* b", "/* say \"b\"", "/* a <!-- b --> c */"];
    for tag in TAGS {
        for comment in comments {
            wrong.extend(differs(tag, comment, "<!-- b -->", |start| {
                refused_comment(start, comment)
            }));
        }
    }
    let comment = "// say \"b\"";
    let tag = (Entry::Content, "<a href=\"/b\" §>t</a>\n<i>w</i>\n");
    wrong.extend(differs(tag, comment, "<!-- b -->", |start| {
        refused_comment(start, comment)
    }));
    assert_none(&wrong, TAGS.len() * comments.len() + 1);
}

/// Nobody writes one, so only the error is asserted.
#[test]
fn a_line_comment_that_takes_the_quote_around_its_hole_has_an_error() {
    for line in [
        "string s = <p title=\"@{<p // b\">text</p>",
        "string s = \"a @{<p // c}\"",
        "f(\"a @{<p // c\")",
    ] {
        assert_an_error(Entry::Body, &format!("{line}\ny = 1\n"));
    }
}

/// The quote around the hole is still there, or there's no text around it, and the `/` before the
/// tag's `>` is the tag's. The `>` of a `=>` is a handler's, and ends no tag.
#[test]
fn a_comment_whose_end_is_known_keeps_its_edit_whatever_it_holds() {
    let rows = [
        (
            "string s = \"a @{<p §>x</p>}\"",
            "/* say \"hi\" */",
            "<!-- say \"hi\" -->",
        ),
        ("string s = \"a @{b §}\"", "/* c */", "<!-- c -->"),
        ("x = <Card §/>", "/* b */", "<!-- b -->"),
        (
            "x = <a §>t</a>",
            "/* see https://example.com/ */",
            "<!-- see https://example.com/ -->",
        ),
        (
            "x = <button §\n  class=\"b\">t</button>",
            "// onClick={() => save()}",
            "<!-- onClick={() => save()} -->",
        ),
        ("x = f(a, §\n  b)", "// say \"c\"", "<!-- say \"c\" -->"),
        ("x = a §", "// it's c\"", "<!-- it's c\" -->"),
    ];
    let mut wrong = Vec::new();
    for (line, comment, right) in rows {
        let text = format!("{line}\ny = 1\n");
        wrong.extend(differs((Entry::Body, &text), comment, right, |start| {
            mended_comment(start, comment, right)
        }));
    }
    assert_none(&wrong, rows.len());
}
