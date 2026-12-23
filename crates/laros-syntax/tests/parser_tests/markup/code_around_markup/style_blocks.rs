//! A `style` block, or a rule in it, whose `}` is missing. "Brackets are never swallowed", and an
//! unclosed one is reported at itself (Compiler → 10. The front end → The parser → Recovery,
//! rules 2 and 4): the lines' indentation says which `}` closes what, so the component around the
//! block still closes at its own. A `/*` never closed runs to the end of the file, and what it
//! hides is no mistake of its own, as with a `<!--`. "With two `style` blocks the first is the
//! error, and the last one is right" (Language specification → Declarations → The body, rule 2's
//! errors).

use laros_diagnostics::Code;

use super::super::left_open;
use crate::{Diag, Entry, assert_parse, at, diag};

const CSS_ENDS: &str = "`}` where its CSS ends";
const BLOCK_ENDS: &str = "`}` where its block ends";

#[test]
fn a_style_block_with_no_closing_brace_is_one_error_at_its_brace() {
    let input = "component C() {\n  <p>x</p>\n  style {\n    p { color: red }\n}\n";
    assert_parse(
        "style_block_left_open_in_a_component",
        Entry::File,
        input,
        &[left_open(input, "{", 1, CSS_ENDS)],
    );
}

#[test]
fn a_style_block_left_open_leaves_the_components_around_its_own_whole() {
    let input = concat!(
        "component C() {\n",
        "  <p>x</p>\n",
        "  style {\n",
        "    p { color: red }\n",
        "  }\n",
        "}\n",
        "component D() {\n",
        "  <p>x</p>\n",
        "  style { p { color: red }\n",
        "}\n",
        "component E() { <b>1</b> }\n",
    );
    assert_parse(
        "style_block_left_open_between_components",
        Entry::File,
        input,
        &[left_open(input, "{", 4, CSS_ENDS)],
    );
}

/// The `}` at the `style`'s own indentation is the block's, so the rule is the one left open.
#[test]
fn a_rule_with_no_closing_brace_is_one_error_at_its_brace() {
    let input = "component C() {\n  <p>x</p>\n  style {\n    p { color: red\n  }\n}\n";
    assert_parse(
        "css_rule_left_open",
        Entry::File,
        input,
        &[left_open(input, "{", 2, BLOCK_ENDS)],
    );
}

#[test]
fn a_rule_left_open_in_a_media_query_is_one_error_and_the_rules_below_stay() {
    let input = concat!(
        "component C() {\n",
        "  <p>x</p>\n",
        "  style {\n",
        "    @media (width > 1px) {\n",
        "      p { color: red\n",
        "    }\n",
        "    b { margin: 0 }\n",
        "  }\n",
        "}\n",
    );
    // At one of the two: the block's lines can't tell which `}` closes what inside it.
    assert_parse(
        "css_rule_left_open_in_a_media_query",
        Entry::File,
        input,
        &[left_open(input, "{", 2, BLOCK_ENDS)],
    );
}

fn comment_left_open(input: &str) -> Diag {
    let start = at(input, "/*", 0).start;
    diag(
        Code::S041,
        start..input.len(),
        &input[start..],
        "`/*` doesn't start a comment. A comment is written <!-- -->, in code, markup and styles alike",
        "Put the text between <!-- and -->, and close it with --> where the comment ends.",
    )
}

#[test]
fn a_comment_left_open_is_the_one_error_and_what_it_hides_is_none() {
    for (name, input) in [
        (
            "slash_star_left_open_after_a_rule",
            "component C() {\n  <p>x</p>\n  style {\n    p { color: red }\n    /* hi\n  }\n}\n",
        ),
        (
            "slash_star_left_open_in_a_rule",
            "component C() {\n  <p>x</p>\n  style {\n    p { color: red; /* hi\n    }\n  }\n}\n",
        ),
        (
            "slash_star_left_open_in_a_component",
            "component C() {\n  <p>x</p>\n  /* hi\n}\ncomponent D() { <p>1</p> }\n",
        ),
    ] {
        assert_parse(name, Entry::File, input, &[comment_left_open(input)]);
    }
}

fn not_last(input: &str, nth: usize) -> Diag {
    diag(
        Code::S028,
        at(input, "style", nth),
        "style",
        "style must come last in a body, and here something stands below it",
        "Move style { … } to the end of the body, and keep one style block per body.",
    )
}

#[test]
fn every_style_block_but_the_last_is_an_error() {
    let input = concat!(
        "component C() {\n",
        "  <p>x</p>\n",
        "  style { p { margin: 0 } }\n",
        "  style { b { margin: 0 } }\n",
        "  style { i { margin: 0 } }\n",
        "}\n",
    );
    assert_parse(
        "three_style_blocks",
        Entry::File,
        input,
        &[not_last(input, 0), not_last(input, 1)],
    );
}

#[test]
fn a_style_block_above_markup_and_one_at_the_end_is_one_error_at_the_first() {
    let input = concat!(
        "component C() {\n",
        "  style { p { margin: 0 } }\n",
        "  <p>x</p>\n",
        "  style { b { margin: 0 } }\n",
        "}\n",
    );
    assert_parse(
        "style_blocks_around_markup",
        Entry::File,
        input,
        &[not_last(input, 0)],
    );
}

/// Braces that match, wherever they stand on their lines, and a `}` in a string.
#[test]
fn a_style_block_whose_braces_match_is_clean() {
    assert_parse(
        "style_block_with_braces_anywhere",
        Entry::File,
        concat!(
            "component C() {\n",
            "  <p>x</p>\n",
            "  style {\n",
            "  @media (width > 1px) {\n",
            "      p { color: red\n",
            "  } }\n",
            "    b::before { content: \"}\" }\n",
            "  }\n",
            "}\n",
        ),
        &[],
    );
}
