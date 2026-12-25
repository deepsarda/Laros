//! "`${` in the quotes is an error": it's how a string writes a value. The hole is read as an `@{`
//! (Language specification → Markup → Attributes).

use super::{Sentence, differs};
use crate::around::assert_none;
use crate::recovery::assert_the_first_is_shown;
use crate::{Entry, assert_parse, at, check};

/// Quoted values with `§{` for the wrong sign.
const CLOSED: [&str; 30] = [
    "\"/blog/§{x}\"",
    "\"§{x}\"",
    "\"§{x}§{y}\"",
    "\"a §{x} @{y}\"",
    "\"a @{x} §{y}\"",
    "\"/§{x.y}/§{xs[0]}?a=§{y}&amp;b=1\"",
    "\"width: §{x}px\"",
    "\"§{ x }\"",
    "\" §{x} \"",
    "\"§{() => f()}\"",
    // Quotes and braces in the hole belong to its code.
    "\"§{\"x\"}\"",
    "\"§{f(\"x\")} b\"",
    "\"§{m[\"k\"]}\"",
    "\"§{f(\"}\")}\"",
    "\"§{x ?? \"a\"} b\"",
    "\"§{if (x) \"a\" else \"b\"}\"",
    // A string in the hole has the sign of a string.
    "\"§{\"a ${x}\"}\"",
    // Right behind text that isn't a sign.
    "\"$§{x}\"",
    "\"&amp;§{x}\"",
    "\"{§{x}}\"",
    // An `@` in front is text, one or more of them, and so is what an escape writes.
    "\"@§{x}\"",
    "\"/@§{x}\"",
    "\"a@@§{x}\"",
    "\"\\@§{x}\"",
    "\"\\{§{x}\\}\"",
    "\"\\@{y}§{x}\"",
    // A value may go on below its line.
    "\"a\n  §{x}\n  b\"",
    "\"a\n  §{f(\"x\")} b\"",
    "\"a §{x}\n  b @{y}\"",
    "\"§{x}\n  §{y}\"",
];

/// Places with `§` for a quoted value. What stands after it is read as usual: the attributes, the end of
/// the tag, the text and the closing tag.
const PLACES: [(Entry, &str); 9] = [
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
    (Entry::Content, "<Card on:save=§ />\n<i>below</i>\n"),
    (
        Entry::Content,
        "<p\n  class=§\n  id=\"c\"\n>\n  x\n</p>\n<i>below</i>\n",
    ),
    (
        Entry::Content,
        "<div><p class=§>x</p><b>y</b></div>\n<i>below</i>\n",
    ),
    (Entry::Body, "x = <p class=§>x</p>\ny = \"a\"\n"),
    (
        Entry::File,
        "component C(string x) {\n  if (x) {\n    <p class=§>x</p>\n  }\n}\nstring s = \"a\"\n",
    ),
];

#[test]
fn a_dollar_sign_before_a_hole_is_one_error_and_the_hole_is_read_as_markups() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for value in CLOSED {
            let marked = text.replace('§', value);
            let sentence = Sentence::DollarSignInAnAttribute;
            wrong.extend(differs(entry, &marked, sentence, 0));
        }
    }
    assert_none(&wrong, PLACES.len() * CLOSED.len());
}

#[test]
fn the_tree_of_values_with_a_strings_sign() {
    let input = concat!(
        "<a href=\"/blog/${slug}\" title=\"${f(\"}\")} $5\n",
        "  @{b}\" class=\"$@{c}\">$@{d}</a>\n",
    );
    assert_the_first_is_shown(
        "values_with_a_strings_sign",
        Entry::Content,
        input,
        &[
            Sentence::DollarSignInAnAttribute.at(at(input, "${", 0).start),
            Sentence::DollarSignInAnAttribute.at(at(input, "${", 1).start),
        ],
    );
}

/// Quoted values with `§{` for a wrong sign whose hole is never closed.
const LEFT_OPEN: [&str; 10] = [
    "\"a §{\"",
    "\"a §{x\"",
    "\"a §{x.y\"",
    "\"/§{f(x)\"",
    "\"/§{f(\"x\")\"",
    "\"a §{x[\"k\"]\"",
    "\"§{x} and §{y\"",
    "\"@{x} and §{y\"",
    "\"$§{x\"",
    "\"a §{x\n  b\"",
];

/// "It has had its error, so a missing `}` gives no second one" (Compiler → 10. The front end → The parser
/// → Recovery): both are found at the sign, and its line shows the sign's. With the right sign, the missing
/// `}` is the one error.
#[test]
fn a_hole_with_a_strings_sign_that_is_left_open_shows_the_error_of_its_sign_alone() {
    let mut wrong = Vec::new();
    for (entry, text) in PLACES {
        for value in LEFT_OPEN {
            let marked = text.replace('§', value);
            let sentence = Sentence::DollarSignInAnAttribute;
            wrong.extend(differs(entry, &marked, sentence, 1));
        }
    }
    assert_none(&wrong, PLACES.len() * LEFT_OPEN.len());
}

#[test]
fn the_tree_of_values_with_a_strings_sign_that_are_left_open() {
    let input = "<a href=\"/${b\" id=\"c\">x</a>\n<a title=\"d ${e\n  f\" id=\"g\">x</a>\n";
    assert_parse(
        "values_with_a_strings_sign_left_open",
        Entry::Content,
        input,
        &[
            Sentence::DollarSignInAnAttribute.at(at(input, "${", 0).start),
            Sentence::DollarSignInAnAttribute.at(at(input, "${", 1).start),
        ],
    );
}

/// A string takes `${`, wherever it stands, and in a comment the sign means nothing.
#[test]
fn a_strings_sign_is_right_in_a_string_and_no_error_in_a_comment() {
    for input in [
        "<a title=@{\"${a}\"} id=\"@{f(\"${b}\")}\">@{\"${c}\"}</a>\n",
        "<!-- title=\"${b}\" -->\n<p>c</p>\n",
        "<style>\n  @media (width > 1px) { .a { content: \"${b}\"; } }\n</style>\n",
    ] {
        assert_eq!(check(Entry::Content, input).diags, [], "{input:?}");
    }
}
