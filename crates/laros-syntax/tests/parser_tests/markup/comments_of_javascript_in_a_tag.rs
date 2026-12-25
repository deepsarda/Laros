//! `/* */` and `//` in two places of a tag that `recovery::comments_of_javascript_in_every_place`
//! leaves out: before an attribute's value, and in braces, as JSX's comments are. Each is an error,
//! and a comment all the same: "a comment counts as a space, or as a line break when it spans lines,
//! so it can stand anywhere a space can: between two tokens" (Language specification → Lexical
//! structure → Comments, rules 1 and 4). Braces are no attribute, so what's in them is part of their
//! one error (Markup → Attributes), whatever it swallows of its line.

use laros_diagnostics::Code;

use super::bad_value;
use super::start_tags_with_a_slip::no_attribute;
use crate::around::{around, assert_none, differs};
use crate::reads_as::without_trivia;
use crate::recovery::{mistakes, one_for_each_line};
use crate::{Diag, Entry, check, diag};

/// Tags with `¶` for what stands between a `=` and its value.
const VALUES: [(Entry, &str); 6] = [
    (Entry::Content, "<p a=¶\"y\">z</p>\n<i>w</i>\n"),
    (Entry::Content, "<p a=¶@{y} b=\"c\">z</p>\n<i>w</i>\n"),
    (
        Entry::Content,
        "<Card id=\"d\" a=¶\"y @{x}\" />\n<i>w</i>\n",
    ),
    (Entry::Content, "<Card on:save=¶@{() => f(1)}/>\n<i>w</i>\n"),
    (
        Entry::File,
        "component C() {\n  <p a=¶\"y\" b=@{c}>z</p>\n  <i>w</i>\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "x = <Card a=¶@{y} open />\ny = 1\n"),
];

/// Comments of JavaScript, with the white space around them.
const COMMENTS: [&str; 13] = [
    "/* x */",
    " /* x */",
    "/* x */ ",
    " /* x */ ",
    "/* x */\n  ",
    "\n  /* x */ ",
    "\n  /* x */\n  ",
    "/* x\n  y */ ",
    "/* x */ /* y */ ",
    // What a comment holds is no value, no attribute and no end of the tag.
    "/* \"q\" */ ",
    "/* b=\"c\" */",
    "/* it's 5\" */ ",
    "/* a > b /> */ ",
];

/// The errors over the comments of `input`, whose fixes write each as Laros's.
fn refused(input: &str) -> Vec<Diag> {
    input
        .match_indices("/*")
        .map(|(start, _)| {
            let len = input[start..].find("*/").expect("a closed comment") + "*/".len();
            let written = &input[start..start + len];
            diag(
                Code::S003,
                start..start + len,
                written,
                "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
                "Put the text between <!-- and -->. `laros fix` does this.",
            )
            .safe(&as_laros(written))
        })
        .collect()
}

fn as_laros(comments: &str) -> String {
    comments.replace("/*", "<!--").replace("*/", "-->")
}

/// Where no value follows, the comment is what stands in the value's place: see
/// `a_javascript_comment_as_a_value` in `attribute_values`.
#[test]
fn a_javascript_comment_before_an_attributes_value_is_its_own_error_and_the_value_is_read() {
    let mut wrong = Vec::new();
    for (entry, tag) in VALUES {
        for comment in COMMENTS {
            let input = tag.replace('¶', comment);
            let meant = check(entry, &tag.replace('¶', &as_laros(comment)));
            assert_eq!(meant.diags, [], "{comment:?} in {tag:?}");
            let checked = check(entry, &input);
            let same = without_trivia(&checked.root()) == without_trivia(&meant.root());
            let errors = refused(&input);
            let to_show = one_for_each_line(&input, errors.clone());
            if mistakes(&checked) != errors || checked.diags != to_show || !same {
                wrong.push(format!(
                    "{input:?}, same tree: {same}\n  found {:?}\n  shown {:?}",
                    mistakes(&checked),
                    checked.diags
                ));
            }
        }
    }
    assert_none(&wrong, VALUES.len() * COMMENTS.len());
}

/// A `/*` never closed ends before the tag's `>`, or at its line's end, so the tag and what follows
/// read on (the lexer's `a_slash_star_left_open_in_a_tag_ends_at_its_line`). The value is lost in it,
/// so the comment is what stands in the value's place. With nothing in it, `/*` may be a path.
#[test]
fn a_slash_star_left_open_before_a_value_is_one_error_and_the_tag_keeps_its_end() {
    let tags = [
        (Entry::Content, "<p §>z</p>\n<i>w</i>\n"),
        (Entry::Content, "<p id=\"d\" §>z</p>\n<i>w</i>\n"),
        (Entry::Content, "<p §\n  b=\"c\">z</p>\n<i>w</i>\n"),
        (
            Entry::File,
            "component C() {\n  <p §>z</p>\n  <i>w</i>\n}\nrecord R { string s }\n",
        ),
        (Entry::Body, "x = <p §>z</p>\ny = 1\n"),
    ];
    let left_open = [
        ("a=", "/* x \"y\"", "a=\"…\""),
        ("a=", "/* \"y\"", "a=\"…\""),
        ("a= ", "/* x \"y\"", "a=\"…\""),
        ("a=", "/* x @{y}", "a=\"…\""),
        ("a=", "/* x", "a=\"…\""),
        ("a=", "/*", "a=\"/*\""),
    ];
    let mut wrong = Vec::new();
    for tag in tags {
        for (name, comment, fix) in left_open {
            let written = format!("{name}{comment}");
            wrong.extend(differs(tag, &written, "a=\"y\"", |start| {
                let start = start + name.len();
                Diag {
                    at: start..start + comment.len(),
                    ..bad_value(comment, comment, fix)
                }
            }));
        }
    }
    assert_none(&wrong, tags.len() * left_open.len());
}

/// "An ordinary string sits on one line, and so does the code inside a `${ }`" (Language specification →
/// Lexical structure → Strings), so there the comment ends with the line, and takes the hole's `}` with
/// it: the one error is the hole's. A `*/` below isn't the comment's.
#[test]
fn a_slash_star_left_open_before_a_value_in_a_strings_hole_is_the_holes_one_error() {
    let tags = [
        "<p a=/* b",
        "<p a= /* b",
        "<p a=/*",
        "<p a=/* b }",
        "<p id=\"d\" a=/* b",
        "<Card a= /* b",
    ];
    let below = ["y = 1", "y = 1 <!-- */ -->", "f(\"*/\")"];
    let mut wrong = Vec::new();
    for tag in tags {
        for below in below {
            let line = format!("string s = \"a ${{{tag}\"");
            let input = format!("{line}\n{below}\n");
            let checked = check(Entry::Body, &input);
            let hole = line.find("${").expect("the hole");
            let cut = diag(
                Code::S046,
                hole..hole + 2,
                "${",
                "this `${` isn't closed on its line",
                "Put the expression on one line, or compute it into a constant first.",
            );
            let statements: Vec<String> = checked
                .root()
                .children()
                .map(|statement| statement.text().to_string())
                .collect();
            let apart = statements.len() == 2 && statements[0] == line;
            if checked.diags != [cut] || !apart {
                wrong.push(format!(
                    "{input:?}\n  {:?}\n  {statements:?}",
                    checked.diags
                ));
            }
        }
    }
    assert_none(&wrong, tags.len() * below.len());
}

/// Tags with `§` among their attributes.
const TAGS: [(Entry, &str); 6] = [
    (Entry::Content, "<b §>x</b>\n<i>w</i>\n"),
    (Entry::Content, "<b c=\"d\" § e=@{f}>x</b>\n<i>w</i>\n"),
    (Entry::Content, "<Card § />\n<i>w</i>\n"),
    (Entry::Content, "<p>a <b §>x</b> c</p>\n<i>w</i>\n"),
    (
        Entry::File,
        "component C() {\n  <b §>x</b>\n  <i>w</i>\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "x = <b §>x</b>\ny = 1\n"),
];

/// "Quoted code is printed from the tree with its trivia left out" (Compiler → 12. Diagnostics → How a
/// message's text is put together, rule 1), so the message has the braces without the comment.
#[test]
fn braces_with_a_comment_in_a_tag_are_one_error_over_them_and_the_tag_goes_on() {
    let braces = [
        ("{ /* a */ }", "{ }"),
        ("{/* a */}", "{}"),
        ("{/* a */ x}", "{ x}"),
        ("{ x /* a */ }", "{ x }"),
        ("{ /* a */ x /* b */ }", "{ x }"),
        ("{f(/* a */ x)}", "{f( x)}"),
        ("{f(x, /* a */ y)}", "{f(x, y)}"),
        ("{ <!-- a --> x }", "{ x }"),
        ("{f(<!-- a --> x)}", "{f( x)}"),
        // What the comment holds closes nothing.
        ("{ /* } */ x }", "{ x }"),
        ("{f(/* ) } */ x)}", "{f( x)}"),
        ("{ <!-- } --> x }", "{ x }"),
    ];
    let mut wrong = Vec::new();
    for tag in TAGS {
        for (written, quoted) in braces {
            wrong.extend(differs(tag, written, "", |start| Diag {
                at: start..start + written.len(),
                text: written.to_owned(),
                ..no_attribute(quoted, quoted)
            }));
        }
    }
    assert_none(&wrong, TAGS.len() * braces.len());
}

/// Braces whose comment takes the rest of their line, their own `}` where they have one, and what
/// they stand in: among the attributes, and as a value.
const LEFT_OPEN: [&str; 14] = [
    "{ // x",
    "{ // x }",
    "{// x}",
    "{ y // x }",
    "{ /* x",
    "{ /* x }",
    "{/* x}",
    "{ y /* x }",
    "{f( // x",
    "{f( // x)}",
    "{f( /* x",
    "{f( /* x)}",
    // The braces close on the line below, or don't.
    "{ /* x\n    y }",
    "{ /* x\n    y",
];

/// "What a broken string swallowed ends at that line too, with no error of its own … a start tag, its
/// element" (Compiler → 10. The front end → The parser → Recovery, rule 3), and so does what a comment
/// took. So the one error is the braces', up to the end of their line, and the lines below read as they
/// do below a whole tag. The comment never ends, so it's quoted as the text it is.
#[test]
fn braces_whose_comment_takes_the_rest_of_the_line_are_one_error_and_the_lines_below_read_on() {
    let lines = [
        (Entry::Content, "", ">c</b>\n", "<i>w</i>\n@{y}\n"),
        (Entry::Content, "", " />\n", "<i>w</i>\n@{y}\n"),
        (Entry::Content, "<p>a ", ">c</b></p>\n", "<i>w</i>\n@{y}\n"),
        (
            Entry::File,
            "component C() {\n  ",
            ">c</b>\n",
            "  <i>w</i>\n}\nrecord R { string s }\n",
        ),
        (Entry::Body, "x = ", ">c</b>\n", "y = 1\nf(y)\n"),
    ];
    let mut wrong = Vec::new();
    let mut all = 0;
    for (entry, before, rest, below) in lines {
        for name in ["", "a="] {
            for braces in LEFT_OPEN {
                all += 1;
                let head = format!("{before}<b {name}");
                let line = format!("{head}{braces}{rest}");
                let input = format!("{line}{below}");
                let checked = check(entry, &input);
                let taken = line[head.len()..].lines().next().unwrap_or_default();
                let error = if name.is_empty() {
                    no_attribute(taken, taken)
                } else {
                    bad_value(taken, taken, "a=@{…}")
                };
                let expected = Diag {
                    at: head.len()..head.len() + taken.len(),
                    ..error
                };

                let whole = format!("{before}<b{rest}");
                let meant = check(entry, &format!("{whole}{below}"));
                assert_eq!(meant.diags, [], "{whole:?}");
                let same = around(&checked.root(), &(line_start(entry, before)..line.len()))
                    == around(&meant.root(), &(line_start(entry, before)..whole.len()));
                if checked.diags != [expected] || !same {
                    wrong.push(format!(
                        "{input:?}, same below: {same}\n  {:?}",
                        checked.diags
                    ));
                }
            }
        }
    }
    assert_none(&wrong, all);
}

/// Where the line's own part of the tree starts: a component's name and brace aren't in it.
fn line_start(entry: Entry, before: &str) -> usize {
    if matches!(entry, Entry::File) {
        before.len()
    } else {
        0
    }
}
