//! "A string uses `@{ }` like markup", so JavaScript's `${` in one is an error, in a string on one line as in
//! one of several, and the hole is read as an `@{`.

use laros_diagnostics::{Code, messages::S021};

use super::{Sentence, assert_read_as_with_the_right_signs};
use crate::correct_holes::left_open::assert_an_error;
use crate::recovery::mistakes;
use crate::{Entry, assert_errors, at, check, diag};

/// Strings with `§{` for the wrong sign.
const CLOSED: [&str; 44] = [
    "\"Hello §{x}\"",
    "\"§{x}\"",
    "\"§{x}§{y}\"",
    "\"§{x} and @{y}\"",
    "\"@{x} and §{y}\"",
    "\"§{x.y}\"",
    "\"§{x?.y}\"",
    "\"§{xs[0]}\"",
    "\"§{ x }\"",
    "\"§{x + 1}\"",
    "\"§{() => f()}\"",
    // Quotes and braces in the hole belong to its code.
    "\"§{\"x\"}\"",
    "\"§{f(\"x\")} b\"",
    "\"§{m[\"k\"]}\"",
    "\"§{f(\"}\")}\"",
    "\"§{f({ a: \"}\" })}\"",
    "\"§{x ?? \"a\"}\"",
    "\"§{if (x) \"a\" else \"b\"}\"",
    "\"§{match (x) { A => \"a\"; _ => \"b\" }}\"",
    // A string in a hole, of the right sign or of the wrong one.
    "\"a @{f(\"b §{c}\")} d\"",
    "\"a §{f(\"b @{c}\")} d\"",
    "\"a §{f(\"b §{c}\")} d\"",
    "\"§{\"§{\"§{x}\"}\"}\"",
    // Right behind a sign that's text, or an escape.
    "\"$§{x}\"",
    "\"$$§{x}\"",
    "\"me@§{x}\"",
    "\"me@@§{x}\"",
    "\"\\\\§{x}\"",
    "\"\\@§{x}\"",
    "\"\\{§{x}\\}\"",
    "\"\\@{x} §{y}\"",
    "\"$\\{x\\} §{y}\"",
    // Beside braces, which are text in a string.
    "\"{§{x}}\"",
    "\"{x} §{y}\"",
    "\"§{x}}\"",
    // Strings that a function reads.
    "sql\"a = §{x}\"",
    "css\".a { width: §{x}px }\"",
    "regex(\"^§{x}$\")",
    "f(\"§{x}\", \"b\")",
    // A `"` is text in a string of several lines.
    "\"\"\"\n  Hello §{x}\n  \"and\" §{f(\"y\")}!\n  \"\"\"",
    "\"\"\"\n  @media (width > 1px) {\n    .a { color: §{x}; }\n  }\n  \"\"\"",
    "\"\"\"\n  {\"a\": \"§{x}\", \"b\": \"@{y}\"}\n  \"\"\"",
    "\"\"\"\n  echo $HOME $(ls) $5\n  echo §{x}\n  \"\"\"",
    "sql\"\"\"\n  select a from b\n  where c = §{x}\n  \"\"\"",
];

/// Places with `§` for a string. The strings behind it would be read inside out if it closed too late.
pub(super) const PLACES: [(Entry, &str); 14] = [
    (Entry::Body, "x = §\ny = \"a\"\n"),
    (Entry::Body, "x = §"),
    (Entry::Body, "f(§, \"b\")\ny = \"a\"\n"),
    (Entry::Body, "x = [§, \"b\"]\ny = \"a\"\n"),
    (Entry::Body, "x = { a: §, b: \"b\" }\ny = \"a\"\n"),
    (
        Entry::Body,
        "x = match (a) {\n  A => §\n  B => \"b\"\n}\ny = \"a\"\n",
    ),
    (
        Entry::Body,
        "if (a == §) { f() } else { g(\"a\") }\ny = \"a\"\n",
    ),
    (Entry::Body, "return §\n"),
    (Entry::Body, "raise §\n"),
    (Entry::File, "string a = §\nstring b = \"a\"\n"),
    (Entry::Content, "<p>@{§} \"b\"</p>\n<i>below</i>\n"),
    (
        Entry::Content,
        "<p title=@{§} id=\"a\">x</p>\n<i>below</i>\n",
    ),
    (
        Entry::Content,
        "@if (a == §) {\n  <p id=\"a\">x</p>\n}\n<i>below</i>\n",
    ),
    (
        Entry::File,
        "page Home() {\n  head { title: § }\n  <p id=\"a\">x</p>\n}\nstring b = \"a\"\n",
    ),
];

/// A place for a string on one line: the hole of a quoted value stays on its line.
const IN_A_QUOTED_VALUE: (Entry, &str) = (
    Entry::Content,
    "<p title=\"a @{§} b\" id=\"a\">x</p>\n<i>below</i>\n",
);

/// Each of `strings` in every place it can stand in.
fn in_every_place(strings: &[&str]) -> Vec<(Entry, String)> {
    let mut texts = Vec::new();
    for string in strings {
        let quoted = (!string.contains('\n')).then_some(IN_A_QUOTED_VALUE);
        for (entry, text) in PLACES.into_iter().chain(quoted) {
            texts.push((entry, text.replace('§', string)));
        }
    }
    texts
}

#[test]
fn a_dollar_sign_before_a_hole_is_one_error_and_the_hole_is_read_as_with_an_at_sign() {
    let texts = in_every_place(&CLOSED);
    assert_read_as_with_the_right_signs(&texts, Sentence::DollarSign, 0);
}

#[test]
fn the_errors_of_strings_with_the_wrong_sign() {
    let input = concat!(
        "x = \"Hi ${f(\"a}\")}, $\\{b\\} @{c} $5\"\n",
        "y = \"\"\"\n",
        "  \"${d}\" and @{e}\n",
        "  \"\"\"\n",
        "z = sql\"a = ${g}\"\n",
    );
    let sign = |nth| Sentence::DollarSign.at(at(input, "${", nth).start);
    assert_errors(Entry::Body, input, &[sign(0), sign(1), sign(2)]);
}

/// Strings with `§{` for a wrong sign whose hole is never closed on its line.
const LEFT_OPEN: [&str; 11] = [
    "\"a §{x\"",
    "\"a §{x \"",
    "\"a §{x.y\"",
    "\"a §{f(x)\"",
    "\"a §{f(\"x\")\"",
    "\"§{x} and §{y\"",
    "\"@{x} and §{y\"",
    "\"\\@{x} §{y\"",
    "\"\"\"\n  a §{x\n  b\n  \"\"\"",
    "\"\"\"\n  §{\n    x}\n  \"\"\"",
    "\"\"\"\n  §{x\n  \"\"\"",
];

/// "It has had its error, so a missing `}` gives no second one" (Compiler → 10. The front end → The parser
/// → Recovery): both are found at the sign, and its line shows the sign's. With the right sign, the missing
/// `}` is the one error.
#[test]
fn a_hole_with_the_wrong_sign_that_is_left_open_shows_the_error_of_its_sign_alone() {
    let in_place = |(entry, text): (Entry, &str), string| (entry, text.replace('§', string));
    let texts: Vec<_> = LEFT_OPEN
        .into_iter()
        .flat_map(|string| PLACES.map(|place| in_place(place, string)))
        .collect();
    assert_read_as_with_the_right_signs(&texts, Sentence::DollarSign, 1);
    // In the hole of a quoted value two holes are left open, and the line shows the outer one's error.
    for string in LEFT_OPEN
        .into_iter()
        .filter(|string| !string.contains('\n'))
    {
        let (entry, text) = in_place(IN_A_QUOTED_VALUE, string);
        assert_an_error(entry, &text.replace('§', "$"));
    }
}

#[test]
fn the_errors_of_holes_with_the_wrong_sign_that_are_left_open() {
    let input = "f(\"a ${b.c\", \"d\")\nx = \"\"\"\n  ${e\n  f\n  \"\"\"\ny = \"${g\nz = 1\n";
    let sign = |nth| Sentence::DollarSign.at(at(input, "${", nth).start);
    assert_errors(Entry::Body, input, &[sign(0), sign(1), sign(2)]);
}

/// The text `@{` written without its `\` opens a hole with nothing in it, and one that ends behind an
/// operator has no value there. The error is about the hole that isn't closed, and nothing about the rest.
/// The value that's missing is recorded behind it, and not shown. With JavaScript's sign, the sign has its
/// own there too.
#[test]
fn a_hole_that_is_left_open_before_its_value_is_one_error() {
    let texts = [
        (Entry::Body, "x = \"§{\"\ny = \"a\"\n"),
        (Entry::Body, "f(\"write §{\", \"b\")\ny = \"a\"\n"),
        (Entry::Body, "x = [\"§{\", \"b\"]\ny = \"a\"\n"),
        (Entry::File, "string a = \"§{\"\nstring b = \"a\"\n"),
        (Entry::Body, "x = \"a §{x + \"\ny = \"a\"\n"),
        (Entry::Body, "f(\"a §{x + \", \"b\")\ny = \"a\"\n"),
        (Entry::File, "string a = \"a §{x + \"\nstring b = \"a\"\n"),
        (Entry::Body, "x = f(\"§{\" + \"b\")\ny = \"a\"\n"),
    ]
    .map(|(entry, marked)| (entry, marked.to_owned()));
    for (entry, marked) in &texts {
        let start = marked.find('§').expect("a sign");
        let right = marked.replace('§', "@");
        let left_open =
            diag(S021::Value {}, start..start + 2, "@{").not_safe_over(start..start, "\\");
        assert_eq!(check(*entry, &right).diags, [left_open], "{right:?}");
    }
    assert_read_as_with_the_right_signs(&texts, Sentence::DollarSign, 1);
}

/// A mistake in the string or in its value is one of its own: it's there with the right sign too.
#[test]
fn a_mistake_beside_the_wrong_sign_keeps_its_own_error() {
    let texts: Vec<(Entry, String)> = [
        "\"a\\q §{x}\"",
        "\"§{x} \\$5\"",
        "\"§{x + }\"",
        "\"§{x ? \"a\" : \"b\"}\"",
        "\"§{'a'}\"",
        // The quote is missing.
        "\"a §{x}",
    ]
    .into_iter()
    .map(|string| (Entry::Body, format!("x = {string}\ny = \"a\"\n")))
    .collect();
    for (entry, marked) in &texts {
        let right = marked.replace('§', "@");
        assert_eq!(mistakes(&check(*entry, &right)).len(), 1, "{right:?}");
    }
    assert_read_as_with_the_right_signs(&texts, Sentence::DollarSign, 0);
}

/// In a string `\$` is no escape, and the error of that says how to write the text. So the `${` it's a part
/// of has none of its own.
#[test]
fn a_dollar_sign_with_a_backslash_is_an_unknown_escape_and_has_no_second_error() {
    for string in [
        "\"\\${x}\"",
        "\"a \\${x} b\"",
        "\"\\\\\\${x}\"",
        "sql\"\\${x}\"",
        "\"\"\"\n  \\${x}\n  \"\"\"",
    ] {
        let found = mistakes(&check(Entry::Body, &format!("x = {string}\n")));
        let told: Vec<(Code, &str)> = found
            .iter()
            .map(|error| (error.code, error.text.as_str()))
            .collect();
        assert_eq!(told, [(Code::S009, "\\$")], "{string:?}");
    }
}
