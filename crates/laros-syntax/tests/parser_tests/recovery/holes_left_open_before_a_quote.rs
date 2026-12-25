//! A string's `@{` whose `}` is forgotten. "A hole left open ends before the quote of the text around it.
//! No string starts right after a finished value: a name, a literal, a `)`, a `]` or a `}`. So when a
//! `@{ }` or an `@{ }` isn't closed on its line, the first quote after one belongs to the text around the
//! hole. The one error is at the `@{` or the `@{`, and what follows the quote reads as usual" (Language
//! specification → Lexical structure → Literals → Strings, rule 5).

use laros_diagnostics::Code;

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The error at the `opener` at byte `start`, which no `}` closes.
fn left_open(start: usize, opener: &str) -> Diag {
    diag(
        Code::S021,
        start..start + opener.len(),
        opener,
        &format!("this `{opener}` is never closed"),
        "Close it with `}` where its code ends.",
    )
}

/// Code that ends with a finished value, for a hole.
const VALUES: [&str; 21] = [
    "x",
    "x.y",
    "x?.y",
    "f(x)",
    "f(\"x\")",
    "f(\"x\", y)",
    "f(\"x\") + y",
    "xs[0]",
    "m[\"k\"]",
    "f({ a: 1 })",
    "[\"a\"]",
    "1",
    "1.5",
    "5s",
    "true",
    "null",
    "\"a\"",
    "x ?? \"a\"",
    "x == \"a\"",
    "x is A",
    "if (x) \"a\" else \"b\"",
];

/// Places with `§` for a string that has a hole.
const PLACES: [(Entry, &str); 21] = [
    (Entry::Body, "x = §\ny = \"a\"\n"),
    (Entry::Body, "x = §; y = \"a\"\n"),
    (Entry::Body, "x = §"),
    (Entry::Body, "x = § + \"b\"\ny = \"a\"\n"),
    (Entry::Body, "f(§)\ny = \"a\"\n"),
    (Entry::Body, "f(§, 1, \"b\")\ny = \"a\"\n"),
    (Entry::Body, "f(a, b: §).g(\"b\")\ny = \"a\"\n"),
    (Entry::Body, "x = [§, \"b\"]\ny = \"a\"\n"),
    (
        Entry::Body,
        "x = [\n  \"b\",\n  §,\n  \"c\",\n]\ny = \"a\"\n",
    ),
    (Entry::Body, "x = m[§]\ny = \"a\"\n"),
    (Entry::Body, "x = (§)\ny = \"a\"\n"),
    (
        Entry::Body,
        "x = match (a) {\n  A => §\n  B => \"b\"\n}\ny = \"a\"\n",
    ),
    (
        Entry::Body,
        "x = match (§) {\n  \"b\" => 1\n  _ => 2\n}\ny = \"a\"\n",
    ),
    (Entry::Body, "if (a == §) {\n  f()\n}\ny = \"a\"\n"),
    (
        Entry::Body,
        "if (a == §) { f() } else { g(\"a\") }\ny = \"a\"\n",
    ),
    (Entry::Body, "x = if (a) § else \"b\"\ny = \"a\"\n"),
    (
        Entry::Body,
        "for (string s of f(§)) {\n  f()\n}\ny = \"a\"\n",
    ),
    (Entry::Body, "while (a != §) { f() }\ny = \"a\"\n"),
    (Entry::Body, "return §\n"),
    (Entry::File, "string a = §\nstring b = \"a\"\n"),
    (
        Entry::File,
        "@title(§)\npage P() {\n  <p>x</p>\n}\nstring b = \"a\"\n",
    ),
];

/// Places whose `}` stands on the line of the string, behind it.
const BEFORE_A_BRACE: [(Entry, &str); 3] = [
    (Entry::Body, "x = { a: §, b: \"b\" }\ny = \"a\"\n"),
    (
        Entry::Body,
        "x = match (a) { A => §; B => \"b\" }\ny = \"a\"\n",
    ),
    (
        Entry::File,
        "component C(string x) {\n  <p title=@{§} id=\"a\">x</p>\n  <b>y</b>\n}\nstring b = \"a\"\n",
    ),
];

#[test]
fn the_text_around_a_string_whose_hole_is_left_open_reads_as_with_the_hole_closed() {
    let mut wrong = Vec::new();
    for place in PLACES.into_iter().chain(BEFORE_A_BRACE) {
        for value in VALUES {
            for before in ["", "hi ", "@{a} and "] {
                let left = format!("\"{before}@{{{value}\"");
                let closed = format!("\"{before}@{{{value}}}\"");
                wrong.extend(differs(place, &left, &closed, |start| {
                    left_open(start + "\"".len() + before.len(), "@{")
                }));
            }
        }
    }
    let places = PLACES.len() + BEFORE_A_BRACE.len();
    assert_none(&wrong, places * VALUES.len() * 3);
}

/// The hole of the string within ends before the quote of that string, and the one around it goes on.
#[test]
fn a_hole_left_open_in_a_string_within_another_ones_hole_ends_with_the_inner_string() {
    let mut wrong = Vec::new();
    for place in PLACES.into_iter().chain(BEFORE_A_BRACE) {
        let left = "\"a @{f(\"b @{c\")} d\"";
        let closed = "\"a @{f(\"b @{c}\")} d\"";
        wrong.extend(differs(place, left, closed, |start| {
            left_open(start + left.rfind("@{").expect("the inner hole"), "@{")
        }));
    }
    assert_none(&wrong, PLACES.len() + BEFORE_A_BRACE.len());
}

#[test]
fn the_tree_of_strings_with_a_hole_left_open_in_a_call_and_in_a_list() {
    let input = "f(\"hi @{x.y\", 1)\nx = [\"@{a} b @{c\", \"d\"]\n";
    assert_parse(
        "holes_left_open_in_strings_of_a_call_and_a_list",
        Entry::Body,
        input,
        &[
            left_open(at(input, "@{", 0).start, "@{"),
            left_open(at(input, "@{", 2).start, "@{"),
        ],
    );
}

/// "After an operator, a `(` or a `,`, a quote starts a string, and a hole that's closed on its line reads
/// as it's written, a tagged string in it too."
#[test]
fn a_hole_closed_on_its_line_reads_as_written() {
    let mut all = 0;
    for hole in [
        "sql\"x\"",
        "f(\"x\")",
        "a + \"x\"",
        "f(a, \"x\")",
        "[\"x\"]",
        "{ a: \"x\" }",
        "a ?? \"x\"",
    ] {
        for (entry, input) in [
            (
                Entry::Body,
                format!("x = \"hi @{{{hole}}} there\"\ny = \"a\"\n"),
            ),
            (
                Entry::Content,
                format!("<p class=\"a @{{{hole}}} b\" id=\"c\">x</p>\n"),
            ),
        ] {
            assert_eq!(check(entry, &input).diags, [], "{input}");
            all += 1;
        }
    }
    assert_eq!(all, 14);
}

/// "After an operator, a `(` or a `,`, a quote starts a string", so there the code of the hole isn't
/// finished before the quote of the text around it. The mistake is still the hole's, and "the one error is at
/// the `@{` or the `@{`, and what follows the quote reads as usual".
#[test]
fn a_hole_left_open_after_an_operator_or_an_opening_bracket_is_the_one_error() {
    let mut all = 0;
    for hole in ["a + ", "f(", "f(a, ", "a == ", "a ?? ", ""] {
        for (entry, before, opener, after) in [
            (Entry::Body, "x = \"hi ", "@{", "\"\ny = \"b\"\n"),
            (Entry::Body, "f(\"hi ", "@{", "\")\ny = \"b\"\n"),
            (
                Entry::Content,
                "<p class=\"a ",
                "@{",
                "\">x</p>\n<b id=\"c\">y</b>\n",
            ),
        ] {
            let input = format!("{before}{opener}{hole}{after}");
            let error = left_open(before.len(), opener);
            assert_eq!(check(entry, &input).diags, [error], "{input}");
            all += 1;
        }
    }
    assert_eq!(all, 18);
}
