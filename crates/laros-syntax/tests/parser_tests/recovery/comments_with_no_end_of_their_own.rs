//! JavaScript's comments that `laros fix` leaves alone, "because only you know where they end: a `/*` that's
//! never closed; a comment that holds a `<!--` or a `-->`; inside a hole, a `//` that takes the quote which
//! closes the text around the hole, …; and, in a tag, one with the tag's `>` or `/>` behind it on its line"
//! (Language specification → Lexical structure → Comments, rule 4). Each is one error with no edit, and what
//! stands around it reads as it does around `<!-- -->`. A comment whose end is known keeps its edit, whatever
//! is in it.

use crate::around::{assert_none, differs};
use crate::{Entry, check, mended_comment, refused_comment};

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

/// The code before a `//` in a tag in a hole, what the comment takes of the line, and what's left.
const QUOTE_TAKEN: [(&str, &str, &str); 3] = [
    ("string s = <p title=\"@{<p ", "// b\"", ">text</p>"),
    ("string s = \"a @{<p ", "// c}\"", ""),
    ("f(\"a @{<p ", "// c\")", ""),
];

#[test]
fn a_line_comment_that_takes_the_quote_around_its_hole_is_one_error_with_no_edit() {
    let mut wrong = Vec::new();
    for (before, comment, after) in QUOTE_TAKEN {
        let line = format!("{before}{comment}{after}");
        let input = format!("{line}\ny = 1\n");
        let checked = check(Entry::Body, &input);
        let statements: Vec<String> = checked
            .root()
            .children()
            .map(|statement| statement.text().to_string())
            .collect();
        // A comment at the end of a line stands behind the statement.
        let first = if after.is_empty() {
            before.trim_end()
        } else {
            &line
        };
        let expected = [refused_comment(before.len(), comment)];
        if checked.diags != expected || statements != [first, "y = 1"] {
            wrong.push(format!(
                "{input:?}\n  {:?}\n  {statements:?}",
                checked.diags
            ));
        }
    }
    assert_none(&wrong, QUOTE_TAKEN.len());
}

/// The quote around the hole is still there, or there's no text around it, and the `/` before the
/// tag's `>` is the tag's.
#[test]
fn a_comment_whose_end_is_known_keeps_its_edit_whatever_quotes_it_holds() {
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
