//! Markup: `@if` and its `else`, `@for`, `@catch`, `head` and `style` placement, `@{ }` blocks,
//! tags and their attributes, text, void elements, and names outside ASCII.

mod addresses_in_a_style_block;
mod addresses_in_url;
mod at_signs_in_sentences;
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
mod head_style_placement;
mod headers_that_hold_strings;
mod headers_without_their_parentheses;
mod holes_left_open_before_another_attribute;
mod holes_left_open_in_quoted_values;
mod insertion_blocks;
mod insertions_holding_types;
mod insertions_left_open;
mod jsx_braces_in_a_body;
mod long_runs;
mod non_ascii_names;
mod operators_of_other_languages_beside_markup;
mod quoted_values_left_open;
mod quoted_values_over_lines;
mod react_fragments;
mod repeated_attributes;
mod slips_in_a_tag_over_lines;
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

pub(crate) use braces_in_text::{bare, borrowed};

use laros_diagnostics::{
    Message,
    messages::{S021, S025, S061, S083, S123, S194},
};

use crate::{Diag, Entry, at, diag};

/// "A value written any other way is one error, over the whole value" (Language specification → Markup →
/// Attributes): the error over the first `value` of `input`, which says `message`, one of those of `S120`.
fn refused_value(input: &str, value: &str, message: impl Into<Message>) -> Diag {
    diag(message, at(input, value, 0), value)
}

/// What the error of a `keyword`, `@if`, `@for`, `@match` or `@catch`, says where it lacks its parentheses,
/// its braces or both.
pub(crate) fn not_complete(keyword: &str) -> Message {
    let example = match keyword {
        "@if" => "@if (open) { <p>Open</p> }",
        "@for" => "@for (Todo todo of todos; key todo.id) { <li>@{todo.title}</li> }",
        "@match" => "@match (plan) { Free => <p>Free</p>; Pro => <p>Pro</p> }",
        "@catch" => "@catch (error, ctx) { <p>Something broke.</p> }",
        _ => panic!("{keyword} is no keyword of page text"),
    };
    S025 {
        word: &keyword[1..],
        example,
    }
    .into()
}

/// The error at the first `keyword` of `input`, which isn't complete.
pub(crate) fn incomplete(input: &str, keyword: &str) -> Diag {
    diag(not_complete(keyword), at(input, keyword, 0), keyword)
}

/// The error right behind the first `header` of `input`, which ends a construct's header or is its `else`, and
/// has a block without braces. `word` is the word that the message names.
pub(crate) fn no_braces(input: &str, header: &str, word: &str) -> Diag {
    let example = match word {
        "@if" => "@if (count > 1) { <p>many</p> }",
        "@for" => "@for (Todo todo of todos; key todo.id) { <li>@{todo.title}</li> }",
        "else" => "else { <p>one</p> }",
        "if" => "else if (count > 1) { <p>many</p> }",
        _ => panic!("no block follows {word:?}"),
    };
    let behind = at(input, header, 0).end;
    diag(
        S194::BracesAroundABlock { word, example },
        behind..behind,
        "",
    )
}

/// [`no_braces`] where the block is the element `body`, the last thing on its line or in its element: the quick
/// fix writes them.
pub(crate) fn no_braces_around(input: &str, header: &str, word: &str, body: &str) -> Diag {
    let error = no_braces(input, header, word);
    let start = error.at.end + at(&input[error.at.end..], body, 0).start;
    error.safe_over(start..start + body.len(), &format!("{{ {body} }}"))
}

/// The same as [`incomplete`] where only the parentheses around the `header` behind it are missing, which the quick fix
/// writes.
pub(crate) fn without_parentheses(input: &str, keyword: &str, header: &str) -> Diag {
    let behind = at(input, keyword, 0).end;
    let there = at(&input[behind..], header, 0);
    incomplete(input, keyword).not_safe_over(
        behind + there.start..behind + there.end,
        &format!("({header})"),
    )
}

/// The error at the `nth` closing tag `</name>` of `input`, which no open element matches.
fn closes_nothing(input: &str, name: &str, nth: usize) -> Diag {
    let tag = format!("</{name}>");
    diag(S061::Named { name }, at(input, &tag, nth), &tag).not_safe("")
}

/// The error at the first `closing` tag of `input`, which ends the element around the still open `<name>`.
fn still_open(input: &str, name: &str, closing: &str) -> Diag {
    let outer = closing.trim_matches(['<', '/', '>', '\n']);
    let range = at(input, closing, 0);
    let start = range.start;
    diag(S083::StillOpen { name, outer }, range, closing)
        .not_safe_over(start..start, &format!("</{name}>"))
}

/// The error at the first `</br>` of `input`, which people write for a line break.
fn closed_line_break(input: &str) -> Diag {
    diag(S123::LineBreak {}, at(input, "</br>", 0), "</br>").safe("<br>")
}

/// The error at the `nth` `@{` of `input`, whose `}` is never written. The quick fix writes a `\` in front, so that
/// it's text. Where the whole value of an attribute goes, that would be no value.
pub(crate) fn hole_left_open(input: &str, nth: usize) -> Diag {
    let hole = at(input, "@{", nth);
    let start = hole.start;
    let error = diag(S021::Value {}, hole, "@{");
    if input[..start].ends_with('=') {
        error
    } else {
        error.not_safe_over(start..start, "\\")
    }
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
    diag(S021::Attribute {}, at(input, "\"", nth), "\"")
}
