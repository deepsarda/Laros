//! Comments opened in a hole and left open there: `/*`, `//` and `<!--`, with a second hole after them
//! on the line, or the comment's close on the line below.
//!
//! A hole in quotes is on one line (Language specification → Lexical structure → Strings), so a
//! comment ends there with it, and costs the line below nothing. A hole in a text may go on below its
//! line, and so may a comment in it: "a comment never closed" is "a comment to the end of the file,
//! with one error at its `<!--`" (Compiler → 10. The front end → The lexers → Errors the lexer finds).

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, check, diag};

use super::holes_open_above_a_bracket::{BELOW, CODE, assert_each_apart};
use super::{assert_the_first_is_shown, behind_the_token_before, mistakes};

/// Code with a comment that nothing closes, cut in two where the comment starts: after nothing, after
/// a value, and where a value is missing.
const LEFT_OPEN: &[(&str, &str)] = &[
    ("", "/*"),
    ("a ", "/*"),
    ("a ", "/* b"),
    ("f(a, ", "/* b"),
    ("{ a: ", "/*"),
    ("a + ", "/* b"),
    ("/* a */ ", "/* b"),
    ("a ", "/* <!-- b"),
    ("", "<!--"),
    ("a ", "<!--"),
    ("a ", "<!-- b"),
    ("f(a, ", "<!-- b"),
    ("{ a: ", "<!--"),
    ("a + ", "<!-- b"),
    ("<!-- a --> ", "<!-- b"),
    ("a ", "<!-- /* b"),
];

/// Comments in a tag that's cut short in the hole, and in the element's text.
const IN_AN_ELEMENT: &[&str] = &[
    "<p /* b",
    "<p a /* b",
    "<p a=/* b",
    "<p a= /* b",
    "<p a=\"b\" /* c",
    "<p <!-- b",
    "<p a=\"b\" <!-- c",
    "<p>a <!-- b",
    "<p>@{a /* b",
    "<p>@if (a /* b",
    "<p>a</p /* b",
    "a </p /* b",
];

/// JavaScript's comment for the rest of a line, which needs no close.
const TO_THE_LINES_END: &[&str] = &["//", "a //", "a // b", "f(a, // b", "a // /*"];

/// The same where a value is missing.
const TO_THE_LINES_END_FOR_A_VALUE: &[&str] = &["{ a: // b", "a + // b"];

/// Lines below with a comment's close that isn't first, and one whose comment is its own.
const CLOSES_OF_COMMENTS: &[&str] = &[
    "c */ below(1)",
    "--> below(1)",
    "below(1) /* c */",
    "below(1) <!-- c -->",
];

/// A line below that starts with the close. Its `*` goes on with the statement above.
const CLOSE_BELOW: &str = "*/ below(1)";

/// Statements with a one-line hole for `§`, some with a second hole after it.
pub(super) const ONE_LINE: &[&str] = &[
    "string s = \"@{§\"",
    "string s = \"text @{§ text\"",
    "string s = <p title=\"@{§\">text</p>",
    "string s = <p style=\"color: @{§\">text</p>",
];

/// Statements with a one-line hole for `§` and a second hole after it: closed, left open, and with a
/// brace of its own left open.
pub(super) const WITH_A_SECOND_HOLE: &[&str] = &[
    "string s = \"@{§ @{b}\"",
    "f(\"@{§\", \"@{b}\")",
    "f(\"@{§\", \"@{b\")",
    "f(\"@{§\", \"@{{\"\")",
    "f(\"@{§\", \"@{/* b\")",
    "string s = <p title=\"@{§\" id=\"@{b}\">text</p>",
    "string s = <p title=\"@{§\" id=\"@{b\">text</p>",
    "string s = <p title=\"@{§\">@{b}</p>",
];

/// The same in an insertion, itself closed or left open.
pub(super) const IN_AN_INSERTION: &[&str] = &[
    "string s = <p>@{f(\"@{§\", \"@{b}\")}</p>",
    "string s = <p>@{f(\"@{§\", \"@{b\")}</p>",
    "string s = <p>@{f(\"@{§\",\"@{{\"\")}</p>",
    "string s = <p>@{f(\"@{§\",\"@{{\"\")</p>",
    "string s = <p title=@{f(\"@{§\", \"@{b}\")}>text</p>",
    "string s = <p>@{\"@{§\"} @{\"@{b\"}</p>",
];

/// Statements with a hole for `§` that may go on below its line, and a second one after it in some.
pub(super) const OVER_LINES: &[&str] = &[
    "string s = <p>@{§</p>",
    "string s = <p title=@{§>text</p>",
    "string s = <Card title=@{§>text</Card>",
    "string s = <p>@{§ @{b}</p>",
    "string s = <p>@{§</p><p>@{b</p>",
    "string s = <p title=@{§ id=\"@{b}\">text</p>",
];

/// Reads the statement `line` with each comment for its `§`, above every line below.
fn assert_comments_apart(line: &str) {
    println!("{line}");
    let below = [BELOW, CLOSES_OF_COMMENTS].concat();
    let left_open: Vec<String> = LEFT_OPEN.iter().map(|&(a, b)| format!("{a}{b}")).collect();
    let left_open: Vec<&str> = left_open.iter().map(String::as_str).collect();
    let codes = [&left_open, TO_THE_LINES_END, TO_THE_LINES_END_FOR_A_VALUE].concat();
    assert_each_apart(line, &codes, &below, &[]);
}

/// The errors of [`CLOSE_BELOW`] on its own, below a line of `above` bytes.
fn errors_of_the_close(above: usize) -> Vec<Diag> {
    let mut errors = check(Entry::Body, &format!("f()\n{CLOSE_BELOW}")).diags;
    for error in &mut errors {
        let from = "f()".len();
        error.at = error.at.start - from + above..error.at.end - from + above;
    }
    errors
}

/// The error over `/* a */` at byte `start`.
fn closed_comment(start: usize) -> Diag {
    diag(
        Code::S003,
        start..start + 7,
        "/* a */",
        "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        "Put the text between <!-- and -->. `laros fix` does this.",
    )
    .safe("<!-- a -->")
}

/// The error at the `nth` `@{` of `input`, which its line cuts off.
fn hole_cut(input: &str, nth: usize) -> Diag {
    diag(
        Code::S046,
        at(input, "@{", nth),
        "@{",
        "this `@{` isn't closed on its line",
        "Put the expression on one line, or compute it into a constant first.",
    )
}

/// The error over the comment that starts at `start` and runs to the end of `input`.
fn comment_to_the_end(input: &str, start: usize) -> Diag {
    if input[start..].starts_with("<!--") {
        return diag(
            Code::S004,
            start..start + 4,
            "<!--",
            "this <!-- is never closed, so the comment runs to the end of the file",
            "Close it with -->. A <!-- inside a comment opens another one, which needs its own -->.",
        );
    }
    diag(
        Code::S041,
        start..input.len(),
        &input[start..],
        "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        "Put the text between <!-- and -->, and close it with --> where the comment ends.",
    )
}

#[test]
fn a_comment_open_in_a_one_line_hole_ends_with_the_line() {
    ONE_LINE.iter().for_each(|line| assert_comments_apart(line));
}

/// Wherever the code breaks off before the comment, the comment isn't what it lacks.
#[test]
fn a_comment_open_after_any_code_in_a_one_line_hole_ends_with_the_line() {
    let commented = CODE
        .iter()
        .flat_map(|code| ["/* b", "<!-- b"].map(|comment| format!("{code} {comment}")));
    let commented: Vec<String> = commented.collect();
    let commented: Vec<&str> = commented.iter().map(String::as_str).collect();
    let codes = [&commented, IN_AN_ELEMENT].concat();
    for line in ONE_LINE {
        println!("{line}");
        assert_each_apart(
            line,
            &codes,
            &["below(1)", "{ below: 1 }", "c */ below(1)"],
            &[],
        );
    }
}

/// A tag or an element's text takes a comment too, and one left open there ends with the hole's line
/// all the same. The one error is the hole's, and the string's own quote closes the string.
#[test]
fn a_comment_open_in_an_element_cut_short_in_a_one_line_hole_is_no_error_of_its_own() {
    let in_a_tag = [
        "<p /* b",
        "<p a /* b",
        "<p a= /* b",
        "<p a=\"b\" /* c",
        "<p>a</p /* b",
        "<p <!-- b",
        "<p a=\"b\" <!-- c",
        "<p>a</p <!-- b",
        "<p>a <!-- b",
        "<p>@{a <!-- b",
        "<p>@if (a <!-- b",
    ];
    // In a `"""` string, these cost it its close as well.
    let in_its_code = ["<p>@{a /* b", "<p>@if (a /* b"];
    for quote in ["\"", "\"\"\""] {
        let in_its_code = in_its_code.iter().filter(|_| quote == "\"");
        for code in in_a_tag.iter().chain(in_its_code) {
            let input = format!("x = {quote}a @{{{code}{quote}\ny = 1\n");
            let checked = check(Entry::Body, &input);
            assert_eq!(checked.diags, [hole_cut(&input, 0)], "{input:?}");
            let statements: Vec<String> = checked
                .root()
                .children()
                .map(|statement| statement.text().to_string())
                .collect();
            let line = input.lines().next().unwrap_or_default();
            assert_eq!(statements, [line, "y = 1"], "{input:?}");
        }
    }
    let input = concat!(
        "x = \"@{<p /* b\"\n",
        "x = \"@{<p a=\"b\" <!-- c\"\n",
        "x = \"@{<p>a <!-- b\"\n",
        "x = \"\"\"a @{<p>a</p /* b\"\"\"\n",
        "y = 1\n",
    );
    assert_parse(
        "comments_open_in_elements_cut_short_in_holes",
        Entry::Body,
        input,
        &[0, 1, 2, 3].map(|nth| hole_cut(input, nth)),
    );
}

#[test]
fn a_comment_open_in_a_one_line_hole_before_a_second_hole_ends_with_the_line() {
    WITH_A_SECOND_HOLE
        .iter()
        .for_each(|line| assert_comments_apart(line));
}

#[test]
fn a_comment_open_in_a_one_line_hole_in_an_insertion_ends_with_the_line() {
    IN_AN_INSERTION
        .iter()
        .for_each(|line| assert_comments_apart(line));
}

#[test]
fn any_code_open_in_a_one_line_hole_before_a_second_hole_ends_with_the_line() {
    for line in WITH_A_SECOND_HOLE {
        println!("{line}");
        assert_each_apart(line, CODE, BELOW, &[]);
    }
}

#[test]
fn a_comment_to_the_lines_end_in_a_hole_over_lines_ends_with_the_line() {
    let below = [BELOW, CLOSES_OF_COMMENTS].concat();
    for line in OVER_LINES {
        println!("{line}");
        assert_each_apart(line, TO_THE_LINES_END, &below, &[]);
    }
}

#[test]
fn a_comments_close_below_a_one_line_hole_is_not_the_comments_in_it() {
    let mut wrong = Vec::new();
    for line in [ONE_LINE, WITH_A_SECOND_HOLE].concat() {
        for (before, comment) in LEFT_OPEN {
            let line = line.replace('§', &format!("{before}{comment}"));
            let mut expected = check(Entry::Body, &line).diags;
            expected.extend(errors_of_the_close(line.len()));
            let input = format!("{line}\n{CLOSE_BELOW}");
            let checked = check(Entry::Body, &input);
            if checked.diags != expected {
                wrong.push(format!("{input:?}\n  {:?}", checked.diags));
            }
        }
    }
    let lines = ONE_LINE.len() + WITH_A_SECOND_HOLE.len();
    assert_none(&wrong, lines * LEFT_OPEN.len());
}

/// The `/*` ends with the line of a hole that's never closed, as a `//` does.
#[test]
fn a_comments_close_below_a_hole_never_closed_is_not_the_comments_in_it() {
    let mut wrong = Vec::new();
    for line in OVER_LINES {
        for before in ["", "a ", "f(a, ", "/* a */ "] {
            for text in ["", " b", " <!-- b"] {
                let [input, meant] = ["/*", "//"].map(|comment| {
                    let line = line.replace('§', &format!("{before}{comment}{text}"));
                    format!("{line}\n{CLOSE_BELOW}")
                });
                let checked = check(Entry::Body, &input);
                let expected = check(Entry::Body, &meant).diags;
                if checked.diags != expected {
                    wrong.push(format!("{input:?}\n  {:?}\n  {expected:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, OVER_LINES.len() * 4 * 3);
}

#[test]
fn a_comment_never_closed_in_a_hole_over_lines_is_the_one_error_and_hides_what_is_below() {
    let mut wrong = Vec::new();
    for line in OVER_LINES {
        for (before, comment) in LEFT_OPEN {
            for below in BELOW {
                let line_with = line.replace('§', &format!("{before}{comment}"));
                let input = format!("{line_with}\n{below}");
                let start = line.find('§').expect("each line has a hole") + before.len();
                let checked = check(Entry::Body, &input);
                let mut expected = vec![comment_to_the_end(&input, start)];
                if before.starts_with("/*") {
                    expected.insert(0, closed_comment(start - before.len()));
                }
                let last = checked.root().last_token();
                let is_to_the_end = last.is_some_and(|token| {
                    token.kind() == SyntaxKind::COMMENT && token.text() == &input[start..]
                });
                let is_right = mistakes(&checked) == expected && checked.diags == expected[..1];
                if !is_right || !is_to_the_end {
                    wrong.push(format!("{input:?}\n  {:?}", checked.diags));
                }
            }
        }
    }
    assert_none(&wrong, OVER_LINES.len() * LEFT_OPEN.len() * BELOW.len());
}

/// Two strings in one call, and the second one's hole opens a brace that nothing closes. All of it
/// stands on one line, which shows the first mistake.
#[test]
fn a_comment_open_in_the_first_of_two_strings_in_an_insertion_leaves_the_second_as_it_is() {
    for (name, comment) in [
        ("a_block_comment_before_a_second_hole", "/*"),
        ("a_line_comment_before_a_second_hole", "//"),
        ("a_markup_comment_before_a_second_hole", "<!--"),
    ] {
        let input = format!("@{{f(\"@{{{comment}\",\"@{{{{\"\")");
        let expected = [
            // The one behind the insertion's own.
            hole_cut(&input, 1),
            diag(
                Code::S065,
                at(&input, "@{", 1).end..at(&input, "@{", 1).end,
                "",
                "a value is missing after `@{`",
                "Write the value, or remove the `@{`.",
            ),
            hole_cut(&input, 2),
            diag(
                Code::S021,
                at(&input, "{", 3),
                "{",
                "this `{` is never closed",
                "Close it with `}`.",
            ),
            diag(
                Code::S020,
                behind_the_token_before(&input, ")", 0),
                "",
                "expected `:`, found `)`",
                "Add `:` here.",
            ),
        ];
        assert_the_first_is_shown(name, Entry::Content, &input, &expected);
    }
}
