//! One bracket too few or too many in a line someone is changing (Compiler → 10. The front end →
//! The parser → Recovery, item 2): "brackets are never swallowed", so each of the others still
//! closes its own, and the lines below stay.

use laros_diagnostics::{
    NoteId,
    messages::{S020, S021, S022, S028, S148},
};

use super::assert_the_first_is_shown;
use crate::{Entry, assert_errors, assert_parse, at, behind, diag};

#[test]
fn a_paren_too_many_in_a_blocks_last_call_leaves_the_block_its_brace() {
    let input = "if (a) { f(b))\n}\nd()\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S022 {
                close: ")",
                open: "(",
            },
            at(input, ")", 2),
            ")",
        )
        .not_safe("")],
    );
}

/// The hole's own `{ }` is between the extra `)` and the `(` that's open around the element, so
/// the `)` closes nothing, though one is open further out.
#[test]
fn a_paren_too_many_in_a_hole_never_closes_one_open_around_the_element() {
    let input = "Markup m = (<p>@{f(a))}</p>)\nb()\n";
    assert_parse(
        "paren_too_many_in_a_hole_in_parentheses",
        Entry::Body,
        input,
        &[diag(S148 { close: ")" }, at(input, ")", 1), ")").safe("")],
    );
}

#[test]
fn a_lambda_or_a_map_that_lost_its_opening_brace_is_one_error() {
    let input = "f(() => g(1) })\ng()\n";
    assert_parse(
        "lambda_without_its_opening_brace",
        Entry::Body,
        input,
        &[diag(
            S022 {
                close: "}",
                open: "{",
            },
            at(input, "}", 0),
            "}",
        )
        .not_safe_over(at(input, " }", 0), "")],
    );
    let input = "f(\"a\": \"abc\" })\nc()\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S020::Leftover {
                found: NoteId::Quoted.with([":"]),
            },
            at(input, ":", 0),
            ":",
        )],
    );
}

/// A `)` too many in a list, with no `(` open around it in the hole.
#[test]
fn a_paren_too_many_in_a_strings_hole_leaves_the_list_and_the_text_after_it() {
    let input = "s = \"a @{[1, 2)]} c\"\nd()\n";
    assert_parse(
        "paren_too_many_in_a_strings_hole",
        Entry::Body,
        input,
        &[diag(
            S022 {
                close: ")",
                open: "(",
            },
            at(input, ")", 0),
            ")",
        )
        .not_safe("")],
    );
}

/// The `)` has a `(` of its own kind open, so it closes that one, and the `[` is the one left.
#[test]
fn a_list_that_lost_its_bracket_in_a_call_over_lines_is_one_error_at_its_opening() {
    let input = "f(g(\"abc\",\n  b), [1, 2)\nc()\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S021::Bracket {
                open: "[",
                close: "]",
            },
            at(input, "[", 0),
            "[",
        )
        .safe_over(behind(input, "2", 0), "]")],
    );
}

#[test]
fn a_call_that_lost_its_paren_in_a_strings_hole_is_one_error_and_the_text_goes_on() {
    let input = "s = \"a @{f(b} c\"\nd()\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 0),
            "(",
        )
        .safe_over(behind(input, "b", 0), ")")],
    );
}

/// The element's closing tag stands on the hole's line, so the hole ends there.
#[test]
fn a_hole_that_lost_its_brace_is_one_error_and_its_element_closes() {
    let input = "<p>@{count items</p>\n<p>b</p>\n";
    assert_parse(
        "hole_without_its_brace",
        Entry::Content,
        input,
        &[diag(S021::Value {}, at(input, "@{", 0), "@{")
            .not_safe_over(behind(input, ">", 0), "\\")],
    );
}

#[test]
fn an_if_without_its_paren_in_a_hole_is_one_error_and_the_hole_closes() {
    let input = "<p>@{if(}</p>\n<p>b</p>\n";
    assert_errors(
        Entry::Content,
        input,
        &[diag(
            S021::Bracket {
                open: "(",
                close: ")",
            },
            at(input, "(", 0),
            "(",
        )],
    );
}

/// "In the second parse, a suspect ends at the first line below it whose first token stands at or
/// left of its opening line's indentation" (Recovery, item 4).
#[test]
fn a_block_that_lost_its_closing_brace_ends_where_the_indentation_says() {
    let input = "x = match (k) {\n  1 => if (b) { 2\n  _ => 1\n}\nc()\n";
    assert_errors(
        Entry::Body,
        input,
        &[diag(S021::Brace {}, at(input, "{", 1), "{")],
    );
}

/// Two mistakes on one line, which shows the first: that "`style { }` comes last in a body", and the
/// `}`.
#[test]
fn a_style_block_that_lost_its_closing_brace_above_a_tag_ends_before_the_tag() {
    let input = "component C() {\n  style {\n  <p>x</p>\n}\nrecord R { string s }\n";
    let place = diag(S028 {}, at(input, "style", 0), "style");
    let brace = diag(S021::Brace {}, at(input, "{", 1), "{");
    assert_the_first_is_shown(
        "style_block_without_its_brace_above_a_tag",
        Entry::File,
        input,
        &[place, brace],
    );
}
