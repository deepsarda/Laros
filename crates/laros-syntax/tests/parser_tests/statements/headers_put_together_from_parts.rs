//! "On a token it can't use, it reports one error, then leaves a token of the set to the parent, or
//! wraps tokens in one error node" (Compiler → 10. The front end → The parser → Recovery, rule 1). So
//! a tree that holds an error node has an error, which [`check_as_written`] asserts on every text.
//! These texts are headers of loops and conditions put together from the parts that other languages write
//! there, in and out of parentheses, right or wrong. Most are code that nobody writes, so their quick
//! fixes aren't checked.

use crate::{Entry, check_as_written};

/// The words that a header follows in code, and in markup.
const IN_CODE: [&str; 9] = [
    "for", "foreach", "if", "else if", "elif", "unless", "while", "until", "match",
];
const IN_MARKUP: [&str; 7] = [
    "@for", "@foreach", "@if", "@unless", "@while", "@match", "@switch",
];

/// What a header may start with.
#[rustfmt::skip]
const FIRST: [&str; 12] = [
    "()", "(a)", "(Todo a)", "(let a)", "(a, b)", "([a, b])", "({ a, b })", "(a in xs)", "(a or b)",
    "a", "a, b", "",
];

/// What may follow that.
#[rustfmt::skip]
const THEN: [&str; 12] = [
    "", "in xs", "of xs", ": xs", ":= range xs", "as xs", "and b", "&& b", ".b", "(b)", "in xs and b",
    "of xs; key a.id",
];

/// What stands behind the header: a block, or one that is indented below a `:`.
const BLOCKS: [&str; 2] = [" { g(1) }", ":\n    g(1)"];

#[test]
fn a_header_with_an_error_node_in_its_tree_has_an_error() {
    for first in FIRST {
        for then in THEN {
            for block in BLOCKS {
                let header = format!("{first} {then}{block}");
                for word in IN_CODE {
                    let line = format!("{word} {header}");
                    check_as_written(Entry::Body, &format!("if (z) {{ h() }} {line}\ny = 2\n"));
                    let component = format!("component C() {{\n  {line}\n  <p>x</p>\n}}\n");
                    check_as_written(Entry::File, &component);
                }
                for word in IN_MARKUP {
                    let text = format!("<p>{word} {header}</p>\n<i>z</i>\n");
                    check_as_written(Entry::Content, &text);
                }
            }
        }
    }
}
