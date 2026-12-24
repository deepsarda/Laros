//! An `@{ }` in an attribute's quoted value: "`Insertion = "@{" { ConstDecl end } Expression "}"`"
//! (Language specification → Markup → Attributes), so constants may stand before what it gives.

use super::{PLAIN, all_values, inside};
use crate::around::{around, assert_none};
use crate::{Entry, assert_parse, check};

/// What stands before the value in the hole.
pub(super) const CONSTANTS: [&str; 9] = [
    "",
    "string x = \"H\"; ",
    "string x = \"\"; ",
    "string x=\"H\"; ",
    "string x = \"H\"; string y = \"G\"; ",
    "string? x = b.first; ",
    "List<string> x = [\"H\", \"G\"]; ",
    "boolean x = b < \"H\"; ",
    "string x = \"H ${f(\"G\")}\"; number y = 1; ",
];

/// The same, with an element in it.
const CONSTANT_WITH_AN_ELEMENT: &str = "Markup x = <i name=\"H\">G</i>; ";

/// What stands behind the hole, up to the end of its element: nothing, more text, another hole, or
/// another attribute.
pub(super) const BEHIND: [&str; 14] = [
    "\">w</p>",
    " k\">w</p>",
    "k\">w</p>",
    " > k\">w</p>",
    "; color: red\">w</p>",
    " it's k\">w</p>",
    "@{c}\">w</p>",
    " @{c}\">w</p>",
    "@{f(\"c\")}\">w</p>",
    " @{gql\"c\"} l\">w</p>",
    "\" id=\"d\">w</p>",
    "\" id=\"\" class=@{e}>\"w\"</p>",
    " k\" id=\"d @{e}\">w</p>",
    "\"\n  id=\"d\"\n>w</p>",
];

/// Markup with `§` for the hole and what stands behind it. The hole is the first thing in its value, or
/// stands after others, on the line of the value's quote or on one below.
const PLACES: [(Entry, &str); 7] = [
    (Entry::Content, "<p title=\"§\n<i>below</i>\n"),
    (Entry::Content, "<p title=\"j §\n<i>below</i>\n"),
    (
        Entry::Content,
        "<p lang=\"g\" title=\"@{a} §\n<i>below</i>\n",
    ),
    (Entry::Content, "<p title=\"@{f(\"a\")}§\n<i>below</i>\n"),
    (
        Entry::Content,
        "<p title=\"\n  j @{a}\n  §\n<i id=\"h\">below</i>\n",
    ),
    (Entry::Body, "z = <p title=\"§\ny = \"a\"\n"),
    (
        Entry::File,
        "component C(string b) {\n  <p title=\"§\n  <i>below</i>\n}\nstring s = \"a\"\n",
    ),
];

/// What's wrong with a hole of each of `codes` before each text, in the `§` of `place`.
fn wrong_in((entry, text): (Entry, &str), codes: &[String]) -> Vec<String> {
    let start = text.find('§').expect("a place for the hole");
    let mut wrong = Vec::new();
    let read_alone: Vec<Vec<String>> = codes.iter().map(|code| read_in_text(code)).collect();
    for behind in BEHIND {
        let with = |hole: &str| text.replace('§', &format!("{hole}{behind}"));
        let plain = format!("@{{{PLAIN}}}");
        let whole = check(entry, &with(&plain));
        assert_eq!(whole.diags, [], "{behind:?} in {text:?}");
        let whole = around(&whole.root(), &(start..start + plain.len()));
        for (code, alone) in codes.iter().zip(&read_alone) {
            let hole = format!("@{{{code}}}");
            let input = with(&hole);
            let range = start..start + hole.len();
            let checked = check(entry, &input);
            let root = checked.root();
            let same = inside(&root, &range) == *alone && around(&root, &range) == whole;
            if !checked.diags.is_empty() || !same {
                wrong.push(format!(
                    "{input:?}, same tree: {same}\n  {:?}",
                    checked.diags
                ));
            }
        }
    }
    wrong
}

/// How a hole of `code` is read in a page's text, with no quotes around it.
pub(super) fn read_in_text(code: &str) -> Vec<String> {
    let hole = format!("@{{{code}}}");
    let input = format!("<p>j {hole} k</p>\n");
    let checked = check(Entry::Content, &input);
    assert_eq!(checked.diags, [], "{input:?}");
    let start = "<p>j ".len();
    inside(&checked.root(), &(start..start + hole.len()))
}

#[test]
fn a_closed_hole_with_constants_before_any_value_has_no_error_before_any_text() {
    let mut codes = Vec::new();
    for constants in CONSTANTS.into_iter().chain([CONSTANT_WITH_AN_ELEMENT]) {
        for value in all_values() {
            codes.push(format!("{constants}{value}"));
        }
    }
    let wrong = wrong_in(PLACES[0], &codes);
    assert_none(&wrong, codes.len() * BEHIND.len());
}

#[test]
fn a_closed_hole_has_no_error_wherever_it_stands_in_a_value() {
    let mut codes = Vec::new();
    for value in all_values() {
        codes.push(format!(" {value} "));
        codes.push(format!(" string x = \"H\"; {value} "));
    }
    let wrong: Vec<String> = PLACES
        .iter()
        .flat_map(|&place| wrong_in(place, &codes))
        .collect();
    assert_none(&wrong, codes.len() * BEHIND.len() * PLACES.len());
}

#[test]
fn the_trees_of_closed_holes_with_quotes_and_tags_in_quoted_values() {
    assert_parse(
        "closed_holes_with_quotes_and_tags_in_quoted_values",
        Entry::Content,
        concat!(
            "<p title=\"@{ string x = \"H\"; <b name=\"n\"> <br></b> }\">x</p>\n",
            "<svg id=\"@{if (gql\"x\" ?? a) \"$\" else <meta>}\" title=\"b\">x</svg>\n",
            "<p title=\"\n  j @{List<string> x = [\"H\"]; \"k ${f(\"l\")}\"} @{c}\n\" id=\"d\">w</p>\n",
        ),
        &[],
    );
}
