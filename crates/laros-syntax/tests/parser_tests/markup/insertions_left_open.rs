//! An `@{` that no `}` closes, in content and in an attribute's value. "A string or a hole ends at
//! its line" (Compiler → 10. The front end → The parser → Recovery, rule 3), and a closing tag ends
//! it before that. The one error is at the hole or at the string it stands in, and what its line
//! holds, the brackets and the tags the hole swallowed, has none of its own.

use laros_diagnostics::{
    NoteId,
    messages::{S007, S010, S043, S046, S125},
};

use super::{left_open, quoted_value_left_open};
use crate::around::{assert_none, differs};
use crate::reads_as::without_trivia;
use crate::recovery::assert_the_first_is_shown;
use crate::{Checked, Diag, Entry, assert_parse, at, check, diag};

const BELOW: &str = "<i>below</i>\n";

/// The error at the first `@{` of `input`, which no `}` closes.
fn hole_left_open(input: &str) -> Diag {
    left_open(input, "@{", 0, NoteId::CloseHole)
}

/// The error at the first `@{` of `input`, in a quoted value that its line cuts off.
fn cut_off(input: &str) -> Diag {
    diag(S046 { sign: "@{" }, at(input, "@{", 0), "@{")
}

/// Asserts that `line` above an element is the one error of its hole.
#[track_caller]
fn assert_only_the_hole(name: &str, line: &str) {
    let input = format!("{line}\n{BELOW}");
    assert_parse(name, Entry::Content, &input, &[hole_left_open(&input)]);
}

/// The brace was typed after the closing tag. In code it's skipped with no error of its own, since
/// it's what the hole lacks, and the component's own brace still closes the component.
#[test]
fn a_brace_after_the_closing_tag_in_a_component_is_part_of_the_holes_error() {
    let input = "component C() { <p>@{a</p>} }\nrecord R { string s }\n";
    assert_parse(
        "a_holes_brace_after_the_closing_tag_in_a_component",
        Entry::File,
        input,
        &[hole_left_open(input)],
    );
}

/// So it is when the closing tag stands on the line below the hole's, whatever the code lacks.
#[test]
fn a_brace_after_the_closing_tag_on_the_line_below_is_part_of_the_holes_error() {
    let input = "x = <p>@{a\n</p>}\ny = 1\n";
    assert_parse(
        "a_holes_brace_after_the_closing_tag_on_the_line_below",
        Entry::Body,
        input,
        &[hole_left_open(input)],
    );
    let codes = [
        "",
        "a",
        "a +",
        "a.",
        "a ? ",
        "g(a",
        "g(a, ",
        "g(\"a",
        "[a",
        "{",
        "() => ",
        "if (a",
        "if (a) ",
        "if (a) {",
        "match (a) {",
        "string s = ",
        "T t",
    ];
    for code in codes {
        for (entry, before, after) in [
            (Entry::Body, "x = ", "y = 1\n"),
            (Entry::Body, "x = ", "<b>c</b>\n"),
            (
                Entry::File,
                "component C() {\n  ",
                "}\nrecord R { string s }\n",
            ),
        ] {
            for blank in ["", "  ", "\n"] {
                let input = format!("{before}<p>@{{{code}\n{blank}</p>}}\n{after}");
                let checked = check(entry, &input);
                assert_eq!(checked.diags, [hole_left_open(&input)], "{input:?}");
                let whole = check(entry, &format!("{before}<p>a</p>\n{after}"));
                assert_eq!(whole.diags, [], "{after:?}");
                let below = |checked: &Checked| {
                    let last = checked.root().last_child();
                    last.map(|node| without_trivia(&node))
                };
                assert_eq!(below(&checked), below(&whole), "below {input:?}");
            }
        }
    }
}

/// The one brace after the closing tag is the component's: the hole has none.
#[test]
fn a_hole_left_open_before_the_brace_of_its_component_is_one_error() {
    for (name, code) in [
        ("a_hole_left_open_before_the_brace_of_its_component", "x "),
        (
            "a_call_in_a_hole_left_open_before_the_brace_of_its_component",
            "save(",
        ),
    ] {
        let input = format!("component C() {{ <p>@{{{code}</p>}}\nrecord R {{ string s }}\n");
        assert_parse(name, Entry::File, &input, &[hole_left_open(&input)]);
    }
}

/// In content a `}` is text.
#[test]
fn a_brace_after_the_closing_tag_in_content_is_text() {
    assert_only_the_hole("a_holes_brace_after_the_closing_tag", "<p>@{x </p>}");
}

#[test]
fn a_call_left_open_in_the_hole_is_part_of_its_error() {
    assert_only_the_hole("a_call_left_open_in_a_hole_left_open", "<p>@{save(</p>}");
}

#[test]
fn a_hole_ends_with_its_line_and_the_text_below_it_is_text() {
    assert_only_the_hole(
        "text_below_a_hole_left_open",
        "<p>Hello @{name\n  and more</p>",
    );
}

/// The `}` of a string's own hole there closes nothing, nor does one in that hole's string.
#[test]
fn words_below_a_hole_left_open_are_text_whatever_strings_they_hold() {
    let codes = [
        "name",
        "count + 1",
        "f(\"one two\")",
        "f(\"@{\"b\"} @{c}\")",
        "raise a",
    ];
    let words = [
        "Hello",
        "Hello there, and more",
        "see \"@{b}\" there",
        "see \"@{f(\"}\")}\" there",
        "a quote \" alone",
    ];
    let mut wrong = Vec::new();
    for code in codes {
        for words in words {
            let text = format!("<p>§\n  {words}</p>\n{BELOW}");
            let (open, closed) = (format!("@{{{code}"), format!("@{{{code}}}"));
            let error = |_| hole_left_open(&text.replace('§', &open));
            wrong.extend(differs((Entry::Content, &text), &open, &closed, error));
        }
    }
    assert_none(&wrong, codes.len() * words.len());
}

/// Its code may stand on lines of its own, so there the closing tag ends it.
#[test]
fn a_hole_with_its_code_on_the_next_line_ends_at_the_closing_tag() {
    assert_only_the_hole(
        "a_hole_left_open_with_its_code_on_the_next_line",
        "<p>@{\n    x\n  </p>",
    );
}

/// The `/>` is the tag's own, and no division and comparison in the hole.
#[test]
fn a_hole_left_open_before_the_slash_of_a_tag_is_the_tags_one_error() {
    assert_only_the_hole(
        "a_hole_left_open_before_the_slash_of_a_tag",
        "<img src=@{url/>",
    );
}

/// The hole takes the rest of the line, the value's quote with it, so the quote and the tags
/// aren't missing too.
#[test]
fn a_hole_left_open_in_a_quoted_value_with_no_quote_after_it_is_one_error() {
    let input = format!("<a href=\"/@{{id>home</a>\n{BELOW}");
    assert_parse(
        "a_hole_left_open_in_a_quoted_value_with_no_quote_after_it",
        Entry::Content,
        &input,
        &[cut_off(&input)],
    );
}

/// Markup in the hole, whole or itself cut off, is part of what the line cuts off.
#[test]
fn a_hole_left_open_in_a_quoted_value_with_a_tag_in_it_is_one_error() {
    for (name, code) in [
        (
            "an_element_in_a_hole_left_open_in_a_quoted_value",
            "<b>a</b>",
        ),
        (
            "a_tag_being_typed_in_a_hole_left_open_in_a_quoted_value",
            "<b",
        ),
        (
            "a_tag_and_an_if_in_a_hole_left_open_in_a_quoted_value",
            "<p@if { b }",
        ),
    ] {
        let input = format!("<p title=\"@{{{code}\n{BELOW}");
        assert_parse(name, Entry::Content, &input, &[cut_off(&input)]);
    }
}

/// A value whose quote is missing, and an empty hole in it: two mistakes on one line, which shows the
/// first.
#[test]
fn a_quoted_value_left_open_is_shown_before_the_empty_hole_in_it() {
    let input = format!("<p class=\"a @{{}}>x</p>\n{BELOW}");
    let errors = [
        quoted_value_left_open(&input, 0),
        diag(S125 {}, at(&input, "@{}", 0), "@{}"),
    ];
    assert_the_first_is_shown(
        "an_empty_hole_in_a_quoted_value_left_open",
        Entry::Content,
        &input,
        &errors,
    );
}

/// The same before a mistake in the hole's own code, which closes: `1a` is no number.
#[test]
fn a_quoted_value_left_open_is_shown_before_the_mistake_in_its_hole() {
    let input = format!("<p class=\"@{{1a}} b>x</p>\n{BELOW}");
    let errors = [
        quoted_value_left_open(&input, 0),
        diag(
            S010 {
                found: "1a",
                digits: "1",
                rest: "a",
            },
            at(&input, "1a", 0),
            "1a",
        ),
    ];
    assert_the_first_is_shown(
        "a_quoted_value_left_open_after_a_hole_with_a_mistake",
        Entry::Content,
        &input,
        &errors,
    );
}

/// "What a broken string swallowed ends at that line too": the hole, the value, the tag and the
/// brackets around the string. A `{` in the string's text would have opened a block, so the `}`
/// below it is part of the one error. The first of these once kept the parser from finishing.
#[test]
fn a_string_left_open_in_a_quoted_values_hole_is_one_error_with_the_brace_below_it() {
    let quote = "Todo a = <s l=\"@{if (a) { b(\") } else if (b) {\n}\n";
    let backtick = "Todo a = <s l=\"@{b(`){\n}\n";
    let open_string = diag(
        S007 {},
        at(quote, "\")", 0).start..at(quote, "\")", 0).start + 1,
        "\"",
    );
    let in_backticks = diag(
        S043 {
            found: "`){",
            words: NoteId::Backticks,
            or: NoteId::OrBetweenTripleQuotes,
        },
        at(backtick, "`){", 0),
        "`){",
    );
    for (name, input, error) in [
        (
            "a_quote_that_swallows_a_brace_in_a_quoted_values_hole",
            quote,
            open_string,
        ),
        (
            "a_backtick_that_swallows_a_brace_in_a_quoted_values_hole",
            backtick,
            in_backticks,
        ),
    ] {
        assert_parse(name, Entry::File, input, &[error]);
    }
}
