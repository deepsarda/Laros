//! A string's `@{` whose `}` is forgotten. "A hole left open ends before the quote of the text around it.
//! No string starts right after a finished value: a name, a literal, a `)`, a `]` or a `}`. So when an
//! `@{ }` isn't closed on its line, the first quote after one belongs to the text around the hole. The one
//! error is at the `@{`, and what follows the quote reads as usual" (Language specification → Lexical
//! structure → Literals → Strings, rule 5).

use laros_diagnostics::messages::{S021, S108};

use crate::around::{assert_none, differs};
use crate::correct_holes::left_open::never_closed;
use crate::{Entry, assert_errors, at, check, diag};

use super::mistakes;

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
                    never_closed(start + "\"".len() + before.len(), "@{")
                }));
            }
        }
    }
    let places = PLACES.len() + BEFORE_A_BRACE.len();
    assert_none(&wrong, places * VALUES.len() * 3);
}

#[test]
fn the_errors_of_strings_with_a_hole_left_open_in_a_call_and_in_a_list() {
    let input = "f(\"hi @{x.y\", 1)\nx = [\"@{a} b @{c\", \"d\"]\n";
    assert_errors(
        Entry::Body,
        input,
        &[
            diag(S021::Value {}, at(input, "@{", 0), "@{").not_safe_over(6..6, "\\"),
            diag(S021::Value {}, at(input, "@{", 2), "@{").not_safe_over(30..30, "\\"),
        ],
    );
}

/// The string is in the hole of another one, and that's in a parameter's braces, whose end is looked for before
/// they're read. "What follows the quote reads as usual" there too, so the end is found, and the braces have
/// their own error. It's the one that people see, as the first on its line.
#[test]
fn the_end_of_a_parameters_braces_is_found_behind_a_hole_left_open_in_their_default() {
    let parameter = "{ title = \"@{if (a) \"b @{c\" else \"d\"}\" }";
    let input =
        &format!("component A(boolean a, string c) {{\n  xs.map(({parameter}) => title)\n}}\n");
    let open = at(input, "@{", 1);
    let errors = [
        diag(
            S108::ParameterWithBraces {},
            at(input, parameter, 0),
            parameter,
        ),
        diag(S021::Value {}, open.clone(), "@{").not_safe_over(open.start..open.start, "\\"),
    ];
    let checked = assert_errors(Entry::File, input, &errors[..1]);
    assert_eq!(mistakes(&checked), errors);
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
/// the `@{`, and what follows the quote reads as usual".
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
            let error = never_closed(before.len(), opener);
            assert_eq!(check(entry, &input).diags, [error], "{input}");
            all += 1;
        }
    }
    assert_eq!(all, 18);
}
