//! Markup: `@if` and its `else`, `@for`, `@catch`, `head` and `style` placement, `@{ }` blocks,
//! tags and their attributes, text, void elements, and names outside ASCII.

mod attribute_values;
mod attributes;
mod carriage_returns_in_text;
mod catch;
mod closing_tags;
mod closing_tags_with_a_slip;
mod code_around_markup;
mod control_flow;
mod else_after_an_if;
mod empty_insertions;
mod for_keys;
mod for_without_parentheses;
mod head_style_placement;
mod insertion_blocks;
mod insertions_holding_types;
mod insertions_left_open;
mod long_runs;
mod loops_taken_apart;
mod non_ascii_names;
mod repeated_attributes;
mod start_tags_being_typed;
mod start_tags_with_a_slip;
mod strings_left_open_in_a_catch;
mod strings_left_open_in_a_tag;
mod tag_names;
mod tags_in_a_row;
mod void_elements;

use laros_diagnostics::Code;

use crate::{Diag, at, diag};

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

/// The error at the quote of an attribute's string that its line ends, `nth` of `input`.
fn quoted_value_left_open(input: &str, nth: usize) -> Diag {
    diag(
        Code::S047,
        at(input, "\"", nth),
        "\"",
        "this attribute value isn't closed before the end of its line",
        "Close it with `\"` on the same line.",
    )
}
