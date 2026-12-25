//! Correct strings that look most like one whose `@{` hole is left open: they have no error. A hole that's
//! closed right before the quote, or holds strings of its own, "reads as it's written, a tagged string in
//! it too", and a `$`, a `{` or an `@` that opens no hole is text (Language specification → Lexical
//! structure → Literals → Strings).

use crate::around::assert_none;
use crate::{Entry, assert_parse, check};

const CORRECT: [&str; 45] = [
    "\"@{x}\"",
    "\"hi @{x}\"",
    "\"@{x}@{y}\"",
    "\"@{x} and @{y}\"",
    "\"@{x.y}\"",
    "\"@{x?.y}\"",
    "\"@{xs[0]}\"",
    "\"@{m[\"k\"]}\"",
    "\"@{f(\"x\")}\"",
    "\"@{f(\"x\", y)}\"",
    "\"@{f({ a: 1 })}\"",
    "\"@{1}\"",
    "\"@{\"a\"}\"",
    "\"@{\"@{x}\"}\"",
    "\"a @{f(\"b @{c}\")} d\"",
    "\"@{sql\"a\"}\"",
    "\"@{sql\"a @{b}\"}\"",
    "\"@{x ?? \"a\"}\"",
    "\"@{if (x) \"a\" else \"b\"}\"",
    "\"@{match (x) { A => \"a\"; _ => \"b\" }}\"",
    "\"@{ x }\"",
    "\"@{x }\"",
    // No hole opens in these.
    "\"$\\{x\"",
    "\"$\\{x\\}\"",
    "\"$\"",
    "\"$5\"",
    "\"$x\"",
    "\"$ {x\"",
    "\"{x\"",
    "\"x}\"",
    "\"@ {x\"",
    "\"\\\"@{x}\\\"\"",
    // "Any other `$` is text": a price, a shell's variable, a query's parameter and the end of a regular
    // expression.
    "\"$@{x}\"",
    "\"US$@{x} or $5.99\"",
    "\"$$\"",
    "\"x$\"",
    "\"$@\"",
    "\"echo $HOME && ls $(pwd)\"",
    "sql\"select a from b where c = $1\"",
    "regex(\"^[a-z]+$\")",
    "regex(\"\\\\$\\\\{x\")",
    // A `"` is text in a string of several lines.
    "\"\"\"\n  say \"@{x}\"\n  \"\"\"",
    "\"\"\"\n  \"x\" @{f(\"y\")} \"z\"\n  \"\"\"",
    "\"\"\"\n  const a = `b $\\{c\\}`;\n  $(\"#d\").text(\"$5\");\n  \"\"\"",
    "\"\"\"\n  for f in *; do echo $f; done\n  \"\"\"",
];

/// Places with `§` for a string. The strings behind it would be read inside out if it closed too late.
const PLACES: [(Entry, &str); 12] = [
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
        "x = match (§) { \"b\" => 1; _ => 2 }\ny = \"a\"\n",
    ),
    (
        Entry::Body,
        "if (a == §) { f() } else { g(\"a\") }\ny = \"a\"\n",
    ),
    (
        Entry::Body,
        "for (string s of f(§)) { g(\"a\") }\ny = \"a\"\n",
    ),
    (Entry::Body, "return §\n"),
    (Entry::File, "string a = §\nstring b = \"a\"\n"),
    (
        Entry::File,
        "component C(string x) {\n  <p title=@{§} id=\"a\">x</p>\n  <b>y</b>\n}\nstring b = \"a\"\n",
    ),
];

#[test]
fn a_correct_string_with_a_hole_or_the_signs_of_one_has_no_error() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for correct in CORRECT {
            let input = text.replace('§', correct);
            let found = check(entry, &input).diags;
            if !found.is_empty() {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, PLACES.len() * CORRECT.len());
}

#[test]
fn the_tree_of_correct_strings_with_holes() {
    assert_parse(
        "correct_strings_with_holes",
        Entry::Body,
        concat!(
            "x = [\"hi @{x.y}\", \"@{sql\"a\"}@{b}\", \"c\"]\n",
            "f(\"a @{g(\"b @{c}\")}\", \"$\\{d\", \"$ {e}\")\n",
        ),
        &[],
    );
}
