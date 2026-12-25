//! A misspelled `else` after the block or the value of an `if`, like `if (a) { b() } esle { c() }`, is
//! one error that names it, and what follows it reads as it does after the `else` (Language
//! specification → Statements → Statements of other languages: "a misspelled keyword … is one compile
//! error too, which names the keyword"; `IfStmt` and `IfExpr`). No name can stand right after a `}` or
//! a value, but one can start the next line, so there it's a misspelling only before a `{`, an `if` or
//! a value.

use laros_diagnostics::Code;
use laros_syntax::{SyntaxKind, SyntaxNode};

use super::misspelled_keywords::misspelled;
use crate::around::{assert_none, differs};
use crate::{Entry, assert_parse, at, check, diag};

/// One edit from `else` each, and in other letter cases, which no name of one word has there.
const WORDS: [&str; 9] = [
    "esle", "eles", "lese", "els", "ele", "elsee", "elze", "Else", "ELSE",
];

/// Asserts that each word in the `§` of each text is the one error that names `else`.
#[track_caller]
fn assert_one_error(texts: &[(Entry, &str)]) {
    let mut wrong = Vec::new();
    for &text in texts {
        for word in WORDS {
            wrong.extend(differs(text, word, "else", |start| {
                misspelled(start, word, "else")
            }));
        }
    }
    assert_none(&wrong, texts.len() * WORDS.len());
}

#[test]
fn a_misspelled_else_of_a_statement_is_one_error_that_names_it() {
    assert_one_error(&[
        (Entry::Body, "if (a) { b() } § { c() }\nz = 1\n"),
        (Entry::Body, "if (a) {\n  b()\n} § {\n  c()\n}\nz = 1\n"),
        (
            Entry::Body,
            "if (a) { b() } else if (c) { d() } § { e() }\nz = 1\n",
        ),
        (
            Entry::Body,
            "if (a) {\n  if (b) { c() } § { d() }\n} else { e() }\nz = 1\n",
        ),
        (
            Entry::Body,
            "f(() => {\n  if (a) { b() } § { c() }\n}, 1)\nz = 1\n",
        ),
        (
            Entry::File,
            "function void f() {\n  if (a) { b() } § { c() }\n  g()\n}\nrecord Below { string s }\n",
        ),
    ]);
}

#[test]
fn a_misspelled_else_before_an_if_is_one_error_and_the_chain_goes_on() {
    assert_one_error(&[
        (Entry::Body, "if (a) { b() } § if (c) { d() }\nz = 1\n"),
        (
            Entry::Body,
            "if (a) { b() } § if (c) { d() } else { e() }\nz = 1\n",
        ),
        (
            Entry::Body,
            "if (a) {\n  b()\n} § if (c) {\n  d()\n} else if (e) {\n  f()\n}\nz = 1\n",
        ),
        (Entry::Body, "x = if (a) b § if (c) d else e\nz = 1\n"),
    ]);
}

/// An `else` may start the line below the block, as in "`}`, then `else {`".
#[test]
fn a_misspelled_else_on_the_line_below_the_block_is_one_error_that_names_it() {
    assert_one_error(&[
        (Entry::Body, "if (a) { b() }\n§ { c() }\nz = 1\n"),
        (Entry::Body, "if (a) {\n  b()\n}\n§ {\n  c()\n}\nz = 1\n"),
        (
            Entry::Body,
            "if (a) {\n  b()\n}\n§ if (c) {\n  d()\n}\nz = 1\n",
        ),
        (
            Entry::Body,
            "if (a) {\n  b()\n}\n\n<!-- or -->\n§ {\n  c()\n}\nz = 1\n",
        ),
        (Entry::Body, "x = if (a) b\n  § c\nz = 1\n"),
        (Entry::Body, "x = if (a) b\n§ c\nz = 1\n"),
        (Entry::Body, "x = if (a) { b }\n§ { c }\nz = 1\n"),
    ]);
}

#[test]
fn a_misspelled_else_of_a_value_is_one_error_that_names_it() {
    assert_one_error(&[
        (Entry::Body, "x = if (a) b § c\nz = 1\n"),
        (Entry::Body, "x = if (a) b § (c)\nz = 1\n"),
        (Entry::Body, "x = if (a) \"b\" § \"c\"\nz = 1\n"),
        (Entry::Body, "x = if (a) 1 § 2\nz = 1\n"),
        (Entry::Body, "x = if (a) b § !c\nz = 1\n"),
        (Entry::Body, "x = if (a) { b } § { c }\nz = 1\n"),
        (Entry::Body, "return if (a) b § c\n"),
        (Entry::Body, "f(if (a) b § c, 1)\nz = 1\n"),
        (Entry::Body, "x = [if (a) b § c]\nz = 1\n"),
        (Entry::Content, "<p>@{if (a) b § c}</p>\n<i>z</i>\n"),
        (
            Entry::Content,
            "<p class=@{if (a) \"b\" § \"c\"}>x</p>\n<i>z</i>\n",
        ),
        (
            Entry::Content,
            "<p>@{if (a) <b>x</b> § <i>y</i>}</p>\n<i>z</i>\n",
        ),
    ]);
}

/// A body's `if` shows markup with no `@`: "outside a tag's content you're in code already" (Markup →
/// Modes → Back to code with @, rule 6).
#[test]
fn a_misspelled_else_between_blocks_of_markup_is_one_error_that_names_it() {
    assert_one_error(&[
        (
            Entry::File,
            "component A() {\n  if (a) { <b>x</b> } § { <i>y</i> }\n}\nnumber n = 1\n",
        ),
        (
            Entry::File,
            "component A() {\n  if (a) {\n    <b>x</b>\n  }\n  § {\n    <i>y</i>\n  }\n  <p>z</p>\n}\nnumber n = 1\n",
        ),
        (
            Entry::File,
            "page A() {\n  if (a) { <b>x</b> } § if (b) { <i>y</i> } else { <u>z</u> }\n}\nnumber n = 1\n",
        ),
    ]);
}

/// Every line but the last is whole with the name, so no `else` is meant.
#[test]
fn names_like_a_misspelled_else_are_no_error_where_a_name_may_stand() {
    let checked = assert_parse(
        "names_like_a_misspelled_else",
        Entry::Body,
        concat!(
            "if (a) { b() }\n",
            "els = 1\n",
            "if (a) { b() }\n",
            "els.push(1)\n",
            "if (a) { b() }\n",
            "els()\n",
            "if (a) { b() }\n",
            "els (c)\n",
            "if (a) { b() }\n",
            "els\n",
            "x = if (els) els else esle\n",
            "els[0] = 1\n",
            "x = if (a) { b } else { c }\n",
            "els(1)\n",
            "match (a) {\n",
            "  1 => { if (b) { c() } }\n",
            "  els => d\n",
            "}\n",
            "for (string el of els) { f(el) }\n",
        ),
        &[],
    );
    assert_eq!(checked.count(SyntaxKind::IF_STMT), 6);
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 2);
}

/// On the block's own line, a name that goes on as one is another statement, which lacks its line.
#[test]
fn a_name_like_else_that_goes_on_as_one_after_a_block_is_told_the_line_it_lacks() {
    for (rest, shown) in [("els()", "els()"), ("els.push(1)", "els.push(1)")] {
        let input = format!("if (a) {{ b() }} {rest}\nz = 1\n");
        let expected = [diag(
            Code::S067,
            at(&input, rest, 0),
            rest,
            &format!(
                "`{shown}` starts another statement on this line, and nothing ends the one before \
                 it: a line break or a `;` does"
            ),
            &format!("Put `{shown}` on a line of its own, or write `;` before it."),
        )];
        assert_eq!(check(Entry::Body, &input).diags, expected, "{input:?}");
    }
}

/// "What follows the word reads as it does after the keyword": the block is no literal of an object.
/// That an `else` needs an `if` before it is told once the word is right.
#[test]
fn a_misspelled_else_after_no_if_is_one_error_that_names_it() {
    let input = concat!(
        "g()\n",
        "esle { b() }\n",
        "for (Todo t of l) { a(t) } eles { c() }\n",
        "z = 1\n",
    );
    let error = |word: &str| misspelled(at(input, word, 0).start, word, "else");
    assert_parse(
        "misspelled_else_after_no_if",
        Entry::Body,
        input,
        &[error("esle"), error("eles")],
    );
}

/// A call on the line below a value is one of the person's own functions, so the `if` lacks its `else`,
/// which is told at its word.
#[test]
fn a_call_like_a_misspelled_else_below_an_if_that_is_a_value_is_a_call() {
    for call in ["els(c)", "els (c)", "esle(c, d)"] {
        let input = format!("x = if (a) b\n{call}\nz = 1\n");
        let checked = check(Entry::Body, &input);
        let expected = diag(
            Code::S094,
            at(&input, "if", 0),
            "if",
            "this `if` is a value, so it needs an `else`",
            "Add the `else`, like: else \"\".",
        );
        assert_eq!(checked.diags, [expected], "{input:?}");
        let meant = check(Entry::Body, &input.replace("if (a) b", "if (a) b else b"));
        assert_eq!(meant.diags, [], "{input:?}");
        let of_the_call = |root: SyntaxNode| {
            let statement = root.children().nth(1).expect("the call");
            format!("{:?} {:?}", statement.kind(), statement.text().to_string())
        };
        assert_eq!(of_the_call(checked.root()), of_the_call(meant.root()));
        assert_eq!(checked.root().children().count(), 3, "{input:?}");
    }
}

#[test]
fn the_trees_of_a_misspelled_else() {
    let input = concat!(
        "if (a) {\n",
        "  b()\n",
        "} esle if (c) {\n",
        "  d()\n",
        "}\n",
        "els {\n",
        "  e()\n",
        "}\n",
        "x = if (a) b eles c\n",
        "z = 1\n",
    );
    let error = |word: &str| misspelled(at(input, word, 0).start, word, "else");
    let checked = assert_parse(
        "misspelled_else",
        Entry::Body,
        input,
        &[error("esle"), error("els"), error("eles")],
    );
    assert_eq!(checked.count(SyntaxKind::ELSE_BRANCH), 3);
    assert_eq!(checked.root().children().count(), 3);
}
