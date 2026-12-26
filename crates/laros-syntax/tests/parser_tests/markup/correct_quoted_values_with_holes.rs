//! Correct quoted values that look most like one whose `@{` hole is left open: they have no error. "`@{}`
//! inside the quotes inserts values", "any other `$` is text" (Language specification → Markup →
//! Attributes), and "`@@` is two signs" (Modes → Back to code with @, rule 8).

use crate::around::assert_none;
use crate::{Entry, assert_parse, check};

const CORRECT: [&str; 51] = [
    "\"@{b}\"",
    "\"a @{b}\"",
    "\"it's @{b}\"",
    "\"@{b}@{c}\"",
    "\"@{b} @{c} d\"",
    "\"/blog/@{b.c}\"",
    "\"/?a=@{b}&amp;c=@{d}#e\"",
    "\"@{f(\"x\")}\"",
    "\"@{m[\"k\"]}\"",
    "\"@{sql\"x\"}\"",
    "\"@{\"x\"}\"",
    "\"@{\"x @{b}\"}\"",
    "\"@{if (b) \"c\" else \"d\"}\"",
    "\"@{b == \"c\"}\"",
    "\"@{ b }\"",
    "\"width: @{b}; color: red\"",
    "@{b}",
    "@{\"b\"}",
    "@{f(\"b\")}",
    "@{sql\"b\"}",
    "@{\"a @{b}\"}",
    // No hole opens in these.
    "\"\"",
    "\"a@b.com\"",
    "\"@ b\"",
    "\"a {0}\"",
    "\"a \\{b\\}\"",
    "\"a \\@{b}\"",
    "\"a \\@{b\"",
    "\"$5\"",
    "\"it's > 1\"",
    "\"$\"",
    "\"a $\"",
    "\"@\"",
    "\"a @\"",
    "\"@$\"",
    "\"$@\"",
    "\"@@\"",
    "\"$ {0}\"",
    "\"$\\{b\\}\"",
    "\"$b\"",
    // Text right in front of a hole.
    "\"$@{b}\"",
    "\"mailto:@{b}\"",
    "\"/@@{b}\"",
    "\"a@@@{b}\"",
    "\"\\@@{b}\"",
    "\"C:\\\\@{b}\"",
    // Values that hold JSON: braces are text here.
    "\"{'a': 1, 'b': {'c': 2}}\"",
    "\"{&quot;a&quot;:{&quot;b&quot;:1}}\"",
    // A string writes the text `@{` too.
    "@{\"$\\{b\\}\"}",
    "@{\"a $\\{b\\} @{c}\"}",
    "\"@{\"\\@{b}\"}\"",
];

const PLACES: [(Entry, &str); 7] = [
    (Entry::Content, "<p class=§>x</p>\n<i>below</i>\n"),
    (
        Entry::Content,
        "<p class=§ id=\"c\" title=@{d} lang=\"@{e}\">x</p>\n<i>below</i>\n",
    ),
    (
        Entry::Content,
        "<p id=\"c\" class=§>it's \"x\" @{d}\"</p>\n<i>below</i>\n",
    ),
    (Entry::Content, "<img src=§/>\n<i>below</i>\n"),
    (
        Entry::Content,
        "<p\n  class=§\n  id=\"c\"\n>\n  x\n</p>\n<i>below</i>\n",
    ),
    (Entry::Body, "x = <p class=§>x</p>\ny = \"a\"\n"),
    (
        Entry::File,
        "component C(string b) {\n  if (b) {\n    <p class=§>x</p>\n  }\n}\nstring s = \"a\"\n",
    ),
];

#[test]
fn a_correct_value_with_a_hole_or_the_signs_of_one_has_no_error() {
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
fn the_tree_of_correct_values_with_holes() {
    assert_parse(
        "correct_values_with_holes",
        Entry::Content,
        "<a href=\"/@{b}\" title=\"@{f(\"x\")} @{sql\"y\"}\" class=\"a@b\">\"@{c}\"</a>\n",
        &[],
    );
}
