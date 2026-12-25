//! Parentheses behind an `else` that are right. `IfExpr = "if" "(" Expression ")" Branch "else" Branch`
//! (Language specification → Expressions), so in an `if` that's a value they may hold the branch, and a
//! block that stands behind such a value belongs to what's around it. Below a whole `if`, a line that
//! starts with a `(` or with a name like `else` is a statement of its own.

use laros_syntax::SyntaxKind;

use crate::around::assert_none;
use crate::markup::bare;
use crate::{Entry, assert_parse, at, check};

/// Asserts that each of `texts` has no error, and as many `else`s as it says.
#[track_caller]
fn assert_no_error(texts: &[(Entry, &str, usize)]) {
    let mut wrong = Vec::new();
    for &(entry, text, elses) in texts {
        for text in [text.to_owned(), text.replace('\n', "\r\n")] {
            let checked = check(entry, &text);
            let found = checked.count(SyntaxKind::ELSE_BRANCH);
            if !checked.diags.is_empty() || found != elses {
                wrong.push(format!("{text:?} has {found}\n  {:?}", checked.diags));
            }
        }
    }
    assert_none(&wrong, texts.len() * 2);
}

#[test]
fn a_value_whose_else_is_in_parentheses_has_no_error() {
    use Entry::{Body, Content, File};
    assert_no_error(&[
        (Body, "x = if (a) 1 else (b)\nz = 1\n", 1),
        (Body, "x = if (a) 1 else (b)", 1),
        (Body, "x = if (a) 1 else (b) + 2\nz = 1\n", 1),
        (Body, "x = if (a) { 1 } else (b)\nz = 1\n", 1),
        (Body, "x = if (a) { 1 } else (b).c\nz = 1\n", 1),
        (Body, "x = if (a) (1) else (b)\nz = 1\n", 1),
        (Body, "x = if (a) 1 else if (b) 2 else (c)\nz = 1\n", 2),
        (
            Body,
            "x = [if (a) 1 else (b), if (a) { 1 } else (b)]\nz = 1\n",
            2,
        ),
        (Body, "return if (a) 1 else (b)\n", 1),
        (Body, "g(if (a) 1 else (b), () => { h() })\nz = 1\n", 1),
        (
            Body,
            "x = { c: if (a) 1 else (b), d: { e: 1 } }\nz = 1\n",
            1,
        ),
        (
            Body,
            "string s = \"${if (a) \"x\" else (b)} {\"\nz = 1\n",
            1,
        ),
        (
            File,
            "number n = if (a) 1 else (b)\nrecord R { string s }\n",
            1,
        ),
        (Content, "<p>@{if (a) \"x\" else (b)} \\{ y \\}</p>\n", 1),
        (
            Content,
            "<p title=@{if (a) \"x\" else (b)}>\\{ y \\}</p>\n",
            1,
        ),
        (
            Content,
            "<p title=\"@{if (a) \"x\" else (b)} (c) { d; }\">c</p>\n",
            1,
        ),
    ]);
}

/// The insertion is whole, so braces in the text behind it are only bare ones.
#[test]
fn bare_braces_behind_such_a_value_in_an_insertion_are_their_own_mistake() {
    for input in [
        "<p>@{if (a) \"x\" else (b)} { y }</p>\n",
        "<p title=@{if (a) \"x\" else (b)}>{ y }</p>\n",
    ] {
        let expected = bare(input, at(input, "{ y }", 0)).not_safe("@{y}");
        assert_eq!(check(Entry::Content, input).diags, [expected], "{input}");
    }
}

/// The `{` behind it is the block of the header, or stands in the next arm or the statement below.
#[test]
fn a_block_behind_such_a_value_belongs_to_what_is_around_it() {
    use Entry::Body;
    assert_no_error(&[
        (Body, "if (if (a) b else (c)) { g() }\nz = 1\n", 1),
        (
            Body,
            "if (d) { f() } else if (if (a) b else (c)) { g() }\nz = 1\n",
            2,
        ),
        (Body, "while (if (a) b else (c)) { g() }\nz = 1\n", 1),
        (Body, "for (T t of if (a) b else (c)) { g() }\nz = 1\n", 1),
        (
            Body,
            "x = match (if (a) b else (c)) { One => 1; _ => 2 }\nz = 1\n",
            1,
        ),
        (
            Body,
            "x = match (z) { One => if (a) 1 else (b); _ => { g() } }\nz = 1\n",
            1,
        ),
        (
            Body,
            "x = match (z) {\n  One => if (a) 1 else (b)\n  _ => { g() }\n}\nz = 1\n",
            1,
        ),
        (Body, "x = if (a) 1 else (b)\nif (c) { g() }\nz = 1\n", 1),
        (
            Body,
            "x = if (a) 1 else (b)\nfor (T t of ts) { g() }\nz = 1\n",
            1,
        ),
    ]);
}

/// A lambda's parentheses hold its parameters, and its block stands behind an arrow.
#[test]
fn a_lambda_behind_an_else_has_no_error() {
    use Entry::Body;
    assert_no_error(&[
        (
            Body,
            "f = if (a) g else (number x) => { return x }\nz = 1\n",
            1,
        ),
        (
            Body,
            "f = if (a) g else (number x, string y) => { return x }\nz = 1\n",
            1,
        ),
        (Body, "f = if (a) g else () => { h() }\nz = 1\n", 1),
        (
            Body,
            "f = if (a) () => { g() } else () => { h() }\nz = 1\n",
            1,
        ),
    ]);
}

#[test]
fn a_statement_that_looks_like_such_an_else_has_no_error() {
    use Entry::Body;
    assert_no_error(&[
        (Body, "if (a) { g() } else { (b).c() }\nz = 1\n", 1),
        (
            Body,
            "if (a) { g() } else if (b) { h() } else { i() }\nz = 1\n",
            2,
        ),
        (Body, "if (a) { g() } else if ((b)) { h() }\nz = 1\n", 1),
        (Body, "if (a) { g() } else if (b)\n{\n  h()\n}\nz = 1\n", 1),
        (Body, "if (a) { g() } else { h() }\n(b)\nz = 1\n", 1),
        (Body, "if (a) { g() }\nelse_(b)\nz = 1\n", 0),
        (Body, "if (a) { g() }\nelsewhere(b)\nz = 1\n", 0),
        (Body, "if (a) { g() }\nease(b, () => { h() })\nz = 1\n", 0),
    ]);
}

#[test]
fn the_trees_of_correct_elses_with_parentheses() {
    assert_parse(
        "correct_elses_with_parentheses",
        Entry::Body,
        concat!(
            "x = if (a) 1 else (b)\n",
            "if (if (c) d else (e)) { g() } else if ((h)) { i() }\n",
            "f = if (a) g else (number n) => { return n }\n",
        ),
        &[],
    );
}
