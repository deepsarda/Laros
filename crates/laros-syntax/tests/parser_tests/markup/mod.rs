//! Markup: `@if` and its `else`, `@for`, `@catch`, `head` and `style` placement, `@{ }` blocks,
//! tags and their attributes, text, void elements, and names outside ASCII.

mod addresses_in_a_style_block;
mod addresses_in_url;
mod attribute_advice;
mod attribute_advice_for_lists_and_maps;
mod attribute_names;
mod attribute_values;
mod attributes;
pub(crate) mod braces_in_text;
mod brackets_in_text_beside_code;
mod carriage_returns_in_text;
mod casts_in_a_return;
mod catch;
mod closed_holes_with_attributes_in_their_code;
mod closing_tags;
mod closing_tags_with_a_slip;
mod code_around_markup;
mod comments_after_quoted_values;
mod comments_behind_keywords;
mod comments_of_javascript_in_a_tag;
mod control_flow;
mod correct_children_side_by_side;
mod correct_quoted_values_with_holes;
mod declarations_of_other_languages_in_insertions;
mod else_after_an_if;
mod else_if_as_one_word;
mod empty_insertions;
mod for_keys;
mod for_without_parentheses;
mod head_style_placement;
mod headers_that_hold_strings;
mod headers_without_their_parentheses;
mod holes_left_open_before_another_attribute;
mod holes_left_open_in_quoted_values;
mod insertion_blocks;
mod insertions_holding_types;
mod insertions_left_open;
mod keys_with_another_word;
mod long_runs;
mod loops_taken_apart;
mod loops_with_track_and_index;
mod non_ascii_names;
mod operators_of_other_languages_beside_markup;
mod quoted_values_left_open;
mod quoted_values_over_lines;
mod react_fragments;
mod repeated_attributes;
mod start_tags_being_typed;
mod start_tags_with_a_slip;
mod strings_left_open_in_a_catch;
mod strings_left_open_in_a_tag;
mod style_blocks_with_comments_and_line_endings;
mod style_blocks_with_escapes;
mod tag_names;
mod tags_in_a_row;
mod tags_named_after_words;
mod void_elements;
mod words_of_other_template_languages;

pub(crate) use braces_in_text::bare;

use laros_diagnostics::Code;

use crate::{Diag, Entry, at, diag};

/// "A value written any other way is one error, over the whole value": the error over the first
/// `value` of `input`, whose fix writes `fix` (Language specification → Markup → Attributes).
fn bad_value(input: &str, value: &str, fix: &str) -> Diag {
    diag(
        Code::S120,
        at(input, value, 0),
        value,
        "an attribute's value goes in double quotes, or in @{ } when it's code",
        &format!("Write `{fix}`."),
    )
}

/// The error at the `nth` closing tag `</name>` of `input`, which no open element matches.
fn closes_nothing(input: &str, name: &str, nth: usize) -> Diag {
    let tag = format!("</{name}>");
    diag(
        Code::S061,
        at(input, &tag, nth),
        &tag,
        &format!("{tag} closes nothing: no <{name}> is open here"),
        &format!("Remove it, or add the <{name}> it was meant to close."),
    )
}

/// The error at the `nth` `opener` of `input`, whose closer is never written.
fn left_open(input: &str, opener: &str, nth: usize, closer: &str) -> Diag {
    diag(
        Code::S021,
        at(input, opener, nth),
        opener,
        &format!("this `{opener}` is never closed"),
        &format!("Close it with {closer}."),
    )
}

/// Broken code with one error each, and `§` for a tag in what it skips, "to the next `,`" or to its
/// own bracket's close (Compiler → 10. The front end → The parser → Recovery, rule 1). A tag there
/// is still a tag: brackets and quotes in its values and its text are no code.
const SKIPPED_TAGS: [(Entry, &str); 7] = [
    (Entry::Body, "f(a b ?? §, 1)\ny = 1\n"),
    (Entry::Body, "x = [a b ?? §, 1]\ny = 1\n"),
    (Entry::Body, "x = { \"a\": b c ?? §, \"d\": 1 }\ny = 1\n"),
    (Entry::Body, "if (a b ?? §) {\n  g()\n}\ny = 1\n"),
    (
        Entry::Body,
        "match (a) {\n  1 => b c ?? §\n  _ => 2\n}\ny = 1\n",
    ),
    (Entry::Content, "<p a={b ?? §}>c</p>\n<i>z</i>\n"),
    (
        Entry::File,
        "component C(a b, c d ?? §) {\n  <p>x</p>\n}\nrecord Below { string s }\n",
    ),
];

/// The error at the quote of an attribute's value that nothing closes, `nth` of `input`.
fn quoted_value_left_open(input: &str, nth: usize) -> Diag {
    diag(
        Code::S047,
        at(input, "\"", nth),
        "\"",
        "this attribute value is never closed",
        "Close it with `\"`.",
    )
}
