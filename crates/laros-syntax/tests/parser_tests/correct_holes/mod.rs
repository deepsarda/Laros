//! Correct holes, each closed on its line, in a text with quotes around it: "a hole that's closed on its
//! line reads as it's written, a tagged string in it too" (Language specification → Lexical structure →
//! Literals → Strings, rule 5). The code that finds where a hole left open ends reads ahead over the
//! quotes in the hole and behind it, and must leave a closed one alone, whatever the two hold. So every
//! code stands before every text here, as a table: a mistake there shows in few of the pairs.
//!
//! No error isn't enough. The hole's code has to be read as it's read with no quotes around it, and what
//! stands around the hole as it's read around a plain name.

mod in_quoted_values;
mod in_strings;
pub(crate) mod left_open;
mod over_several_lines;

use std::ops::Range;

use laros_syntax::{SyntaxElement, SyntaxNode};

/// What a hole gives, with quotes, tags, braces or signs of its own.
const VALUES: [&str; 38] = [
    "b",
    "b.c",
    "f(b)",
    "b + 1",
    // Strings, and strings in strings.
    "\"k\"",
    "\"\"",
    "\"$\"",
    "f(\"k\")",
    "f(\"\")",
    "b ?? \"\"",
    "b == \"\"",
    "b || \"\"",
    "f(\"\", \"\")",
    "b[\"k\"]",
    "\"k @{b} l\"",
    "\"@{b}\"",
    "\"k @{f(\"l\")}\"",
    "\"k @{if (b == \"l\") \"m\" else \"\"}\"",
    // Tagged strings.
    "gql\"k\"",
    "gql\"\"",
    "gql\"k @{b}\"",
    "gql\"k\" ?? b",
    "f(gql\"k\")",
    // Choices.
    "if (b == \"k\") \"l\" else \"m\"",
    "match (b) { \"k\" => \"l\"; _ => \"m\" }",
    // Lambdas, lists, maps and records.
    "() => f(\"k\")",
    "bs.map((T t) => t + \"k\").join(\" \")",
    "() => { f(\"k\"); return \"\" }",
    "[\"k\", \"\"]",
    "[]",
    "{ \"k\": \"l\" }",
    "R { k: \"l\"; m: b }",
    // Comparisons with the signs of tags.
    "b < c",
    "b > c",
    "b < \"k\"",
    "\"k\" > b",
    "b < c && d > \"\"",
    "gql\"\" < (b) && c > (d)",
];

/// The same, with an element in it.
const VALUES_WITH_AN_ELEMENT: [&str; 23] = [
    "<b>k</b>",
    "<b>/*</b>",
    "<b name=\"n\">k</b>",
    "<b name=\"\">k</b>",
    "<b id=\"m\" name=\"n\">k</b>",
    "<b title=@{b}>k</b>",
    "<b title=@{b} name=\"n\"></b>",
    "<b title=\"@{b}\" name=\"\">k</b>",
    "<b title=@{f(\"m\")}>k</b>",
    "<b name=\"n\"><br></b>",
    "<b name=\"n\"> <br></b>",
    "<b name=\"n\">k<br>l</b>",
    "<b title=@{b} name=\"n\"><input></b>",
    "<b name=\"n\"><input type=\"text\"> k</b>",
    "<b name=\"n\"><i>k</i> @{b} \"l\"</b>",
    "<br>",
    "<input type=\"text\">",
    "<a href=\"/\" />",
    "if (b) \"$\" else <meta>",
    "if (gql\"k\" ?? b) \"$\" else <meta>",
    "if (b) <b name=\"n\">k</b> else <br>",
    "if (b) { <i>k</i> } else { \"\" }",
    "match (b) { K => <b name=\"n\">k</b>; _ => null }",
];

/// Both lists.
fn all_values() -> impl Iterator<Item = &'static str> {
    VALUES.into_iter().chain(VALUES_WITH_AN_ELEMENT)
}

/// A plain name for a hole, which nothing around it can be taken for.
const PLAIN: &str = "v";

/// Every node and token that stands inside `range`, but trivia, one line each.
fn inside(root: &SyntaxNode, range: &Range<usize>) -> Vec<String> {
    let mut lines: Vec<(usize, String)> = Vec::new();
    for element in root.descendants_with_tokens() {
        let at = element.text_range();
        let is_inside =
            range.start <= usize::from(at.start()) && usize::from(at.end()) <= range.end;
        match element {
            _ if !is_inside => {}
            SyntaxElement::Node(node) => {
                lines.push((node.ancestors().count(), format!("{:?}", node.kind())));
            }
            SyntaxElement::Token(token) if token.kind().is_trivia() => {}
            SyntaxElement::Token(token) => {
                let depth = token.parent().map_or(0, |node| node.ancestors().count());
                lines.push((depth + 1, format!("{:?} {:?}", token.kind(), token.text())));
            }
        }
    }
    let least = lines.iter().map(|(depth, _)| *depth).min().unwrap_or(0);
    lines
        .into_iter()
        .map(|(depth, line)| format!("{:indent$}{line}", "", indent = depth - least))
        .collect()
}
