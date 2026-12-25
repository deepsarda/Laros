//! JavaScript's comments that `laros fix` leaves alone, since "only you know where they end: a `/*`
//! that's never closed; … inside a hole, a `//` that takes the quote which closes the text around the
//! hole, …; and, in a tag, a `//` that ends in a path or an address right before the tag's `>`"
//! (Language specification → Lexical structure → Comments, rule 4). Each is one error with no edit,
//! whose advice is to close the comment where it ends, and what stands around it reads as it does
//! around `<!-- -->`. A comment whose end is known keeps its edit, whatever is in it.

use laros_diagnostics::Code;

use super::mistakes;
use crate::around::{around, assert_none, differs};
use crate::reads_as::without_trivia;
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error over `written`, a comment that opens with `sign` at byte `start`, with `fix` as its advice.
fn refused(code: Code, sign: &str, start: usize, written: &str, fix: &str) -> Diag {
    diag(
        code,
        start..start + written.len(),
        written,
        &format!(
            "`{sign}` doesn't start a comment. A comment is written <!-- -->, in code, markup and \
             styles alike"
        ),
        fix,
    )
}

/// The error of a comment that `laros fix` leaves alone.
fn left_alone(code: Code, sign: &str, start: usize, written: &str) -> Diag {
    let fix = "Put the text between <!-- and -->, and close it with --> where the comment ends.";
    refused(code, sign, start, written, fix)
}

/// Tags with `§` where a `/*` ends with no `*/`: before the tag's `>` or `/>`, and with its line.
const TAGS: [(Entry, &str); 12] = [
    (Entry::Content, "<p §>x</p>\n<i>w</i>\n"),
    (Entry::Content, "<p id=\"d\" §>x</p>\n<i>w</i>\n"),
    (
        Entry::Content,
        "<p on:click=@{() => f(1)} §>x</p>\n<i>w</i>\n",
    ),
    (Entry::Content, "<p>x</p §>\n<i>w</i>\n"),
    (Entry::Content, "<p §\n  class=\"a\">x</p>\n<i>w</i>\n"),
    (Entry::Content, "<Card id=\"d\" §\n/>\n<i>w</i>\n"),
    (Entry::Content, "<Card §/>\n<i>w</i>\n"),
    (Entry::Content, "<br id=\"d\" §/>\n<i>w</i>\n"),
    (Entry::Body, "x = <Card §/>\ny = 1\n"),
    (
        Entry::File,
        "component C() {\n  <p §>x</p>\n  <i>w</i>\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "x = <p §>z</p>\ny = 1\n"),
    (Entry::Body, "string s = \"a ${<p §>x</p>}\"\ny = 1\n"),
];

#[test]
fn a_slash_star_never_closed_in_a_tag_is_one_error_with_no_edit_and_the_tag_reads_on() {
    let comments = ["/*", "/* b", "/* b ", "/* say \"b\"", "/* c=\"d\""];
    let mut wrong = Vec::new();
    for tag in TAGS {
        for comment in comments {
            wrong.extend(differs(tag, comment, "<!-- b -->", |start| {
                left_alone(Code::S041, "/*", start, comment)
            }));
        }
    }
    assert_none(&wrong, TAGS.len() * comments.len());
}

/// A `/*` ends the one before it, so each is a mistake of its own, and their line shows the first.
#[test]
fn of_two_slash_stars_never_closed_in_a_tag_the_first_is_shown_with_no_edit() {
    let mut wrong = Vec::new();
    for (entry, tag) in TAGS {
        let start = tag.find('§').expect("a place for the comments");
        let (first, second) = ("/* b ", "/* c");
        let written = format!("{first}{second}");
        let right = "<!-- b --><!-- c -->";
        let input = tag.replace('§', &written);
        let checked = check(entry, &input);
        let meant = check(entry, &tag.replace('§', right));
        assert_eq!(meant.diags, [], "{tag:?}");
        let expected = [
            left_alone(Code::S041, "/*", start, first),
            left_alone(Code::S041, "/*", start + first.len(), second),
        ];
        let same = around(&checked.root(), &(start..start + written.len()))
            == around(&meant.root(), &(start..start + right.len()));
        if mistakes(&checked) != expected || checked.diags != expected[..1] || !same {
            wrong.push(format!(
                "{input:?}, same tree: {same}\n  {:?}",
                checked.diags
            ));
        }
    }
    assert_none(&wrong, TAGS.len());
}

/// Both are on one line, which shows the first. The edit of the closed one writes a `<!--` there, which
/// ends the open one as the `/*` did.
#[test]
fn a_slash_star_never_closed_before_a_closed_comment_leaves_that_ones_edit_safe() {
    let right = "<!-- c -->";
    for closed in ["/* c */", right] {
        let input = format!("<p /* b {closed} class=\"a\">x</p>\n<i>w</i>\n");
        let mut expected = vec![left_alone(Code::S041, "/*", 3, "/* b ")];
        if closed != right {
            let fix = "Put the text between <!-- and -->. `laros fix` does this.";
            expected.push(refused(Code::S003, "/*", 8, closed, fix).safe(right));
        }
        let checked = check(Entry::Content, &input);
        let meant = check(
            Entry::Content,
            &format!("<p <!-- b --> {right} class=\"a\">x</p>\n<i>w</i>\n"),
        );
        assert_eq!(meant.diags, []);
        assert_eq!(mistakes(&checked), expected, "{input:?}");
        assert_eq!(checked.diags, expected[..1], "{input:?}");
        assert_eq!(
            without_trivia(&checked.root()),
            without_trivia(&meant.root()),
            "{input:?}"
        );
    }
}

/// Its last `/` could be the address's or the tag's. The tag reads on as one with children.
#[test]
fn a_comment_that_ends_in_an_address_right_before_the_tags_end_is_one_error_with_no_edit() {
    let texts = [
        (Entry::Content, "<a §>t</a>\n<i>w</i>\n"),
        (Entry::Content, "<a href=\"/b\" §>t</a>\n<i>w</i>\n"),
        (Entry::Body, "x = <a §>t</a>\ny = 1\n"),
    ];
    let comments = [
        (Code::S003, "// see https://example.com/"),
        (Code::S003, "// https://example.com/a/b/"),
        (Code::S003, "// see docs/css/"),
        (Code::S041, "/* see https://example.com/"),
    ];
    let mut wrong = Vec::new();
    for text in texts {
        for (code, comment) in comments {
            wrong.extend(differs(text, comment, "<!-- b -->", |start| {
                left_alone(code, &comment[..2], start, comment)
            }));
        }
    }
    assert_none(&wrong, texts.len() * comments.len());
}

/// "A comment that holds a `<!--` or a `-->`" is left alone too (rule 4). The `>` of the `-->` in it ends
/// no tag, so it runs to its own `*/`, on whichever line that is.
#[test]
fn a_closed_comment_in_a_tag_that_holds_a_laros_comment_is_one_error_up_to_its_own_end() {
    let texts = [
        (Entry::Content, "<p § class=\"d\">x</p>\n<i>w</i>\n"),
        (Entry::Content, "<p>x</p §>\n<i>w</i>\n"),
        (Entry::Body, "x = <Card §/>\ny = 1\n"),
    ];
    let comments = [
        "/* a <!-- b --> c */",
        "/* a <!-- b -->\n  c */",
        "/* a <!-- b\n  --> c */",
    ];
    let fix = "Put the text between <!-- and -->, without the <!-- or --> it holds: inside a \
               comment, those open or end one.";
    let mut wrong = Vec::new();
    for text in texts {
        for comment in comments {
            wrong.extend(differs(text, comment, "<!-- b -->", |start| {
                refused(Code::S042, "/*", start, comment, fix)
            }));
        }
    }
    assert_none(&wrong, texts.len() * comments.len());
}

/// The code before a `//` in a tag in a hole, what the comment takes of the line, and what's left.
const QUOTE_TAKEN: [(&str, &str, &str); 9] = [
    ("string s = <p title=\"@{<p ", "// b\"", ">text</p>"),
    (
        "string s = <p title=\"a @{<p id=\"c\" ",
        "// b\"",
        ">text</p>",
    ),
    ("string s = \"a ${<p ", "// c}\"", ""),
    ("string s = \"a ${<p ", "// c\"", ""),
    ("string s = \"a ${<p id=\"b\" ", "// c}\"", ""),
    ("f(\"a ${<p ", "// c\")", ""),
    ("x = f(a, \"b ${<p ", "// c}\")", ""),
    // The `}` after it is in another string.
    ("string s = \"a ${<p ", "// c\" + \"d}\"", ""),
    ("string s = <p>@{f(\"a ${<b ", "// c\")}</p", ">"),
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
        let expected = [left_alone(Code::S003, "//", before.len(), comment)];
        if checked.diags != expected || statements != [first, "y = 1"] {
            wrong.push(format!(
                "{input:?}\n  {:?}\n  {statements:?}",
                checked.diags
            ));
        }
    }
    assert_none(&wrong, QUOTE_TAKEN.len());
}

#[test]
fn the_trees_of_line_comments_that_take_the_quote_around_their_hole() {
    let input = concat!(
        "string s = <p title=\"@{<p // b\">text</p>\n",
        "string t = \"a ${<p // c}\"\n",
        "f(\"a ${<p // d\")\n",
        "y = 1\n",
    );
    let error = |written: &str| left_alone(Code::S003, "//", at(input, written, 0).start, written);
    assert_parse(
        "line_comments_that_take_the_quote_around_their_hole",
        Entry::Body,
        input,
        &[error("// b\""), error("// c}\""), error("// d\")")],
    );
}

/// The quote around the hole is still there, or there's no text around it, and the `/` before the
/// tag's `>` is the tag's.
#[test]
fn a_comment_whose_end_is_known_keeps_its_edit_whatever_quotes_it_holds() {
    let rows = [
        (
            "string s = \"a ${<p §>x</p>}\"",
            "// say \"hi\"",
            "<!-- say \"hi\" -->",
        ),
        ("string s = \"a ${<p §>x</p>}\"", "// b", "<!-- b -->"),
        (
            "string s = \"a ${<p §>x</p>}\" + \"d\"",
            "// b",
            "<!-- b -->",
        ),
        (
            "string s = \"a ${<p §>x</p>}\"",
            "/* say \"hi\" */",
            "<!-- say \"hi\" -->",
        ),
        ("string s = \"a ${b §}\"", "/* c */", "<!-- c -->"),
        (
            "string s = <p title=\"@{<b §>x</b>}\">text</p>",
            "// c \"d\"",
            "<!-- c \"d\" -->",
        ),
        (
            "string s = <p title=\"@{<b §>x</b>}\">text</p>",
            "/* c */",
            "<!-- c -->",
        ),
        ("string s = <p>@{<b §>x</b>}</p>", "// c\"", "<!-- c\" -->"),
        ("string s = <p §>text</p>", "// c\"", "<!-- c\" -->"),
        ("x = <Card §/>", "// b", "<!-- b -->"),
        ("x = <Card §/>", "// b ", "<!-- b -->"),
        ("x = <br id=\"d\" §/>", "// b ", "<!-- b -->"),
        (
            "x = <br §/>",
            "// see https://example.com/ ",
            "<!-- see https://example.com/ -->",
        ),
        (
            "x = <a §>t</a>",
            "// see https://example.com",
            "<!-- see https://example.com -->",
        ),
        (
            "x = <a §>t</a>",
            "// see a/b href=\"x\"",
            "<!-- see a/b href=\"x\" -->",
        ),
        ("x = f(a, §\n  b)", "// say \"c\"", "<!-- say \"c\" -->"),
        ("x = a §", "// it's c\"", "<!-- it's c\" -->"),
    ];
    let mut wrong = Vec::new();
    for (line, comment, right) in rows {
        let text = format!("{line}\ny = 1\n");
        wrong.extend(differs((Entry::Body, &text), comment, right, |start| {
            let fix = "Put the text between <!-- and -->. `laros fix` does this.";
            refused(Code::S003, &comment[..2], start, comment, fix).safe(right)
        }));
    }
    assert_none(&wrong, rows.len());
}
