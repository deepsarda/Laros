//! Attribute values that break: JSX's `name={…}` and `{...props}` are one error each over all of
//! what's written ("a value written any other way is one error, over the whole value": Language
//! specification → Markup → Attributes); a quoted value or a hole ends at its line (Compiler →
//! 10. The front end → The lexers → How one mode is built, the worked case, and The parser →
//! Recovery, rule 3); and `</` ends code inside an `@{` in markup (Recovery, rule 1's table).

use laros_diagnostics::Code;

use super::{bad_value, left_open, quoted_value_left_open};
use crate::{Diag, Entry, assert_parse, at, diag};

macro_rules! jsx_value {
    ($($name:ident: $input:literal, $value:literal, $fix:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::Content,
                input,
                &[bad_value(input, $value, $fix)],
            );
        }
    )*};
}

jsx_value! {
    // `)` alone is no code, so the fix doesn't write it.
    a_jsx_value_holding_a_stray_paren: "<a href={)}>hi</a>\n", "{)}", "href=@{…}";
    a_jsx_value_holding_a_name: "<a href={x}>hi</a>\n", "{x}", "href=@{x}";
    // The spec's fix for a handler attribute: "Write the handler as on:click=@{...}."
    a_jsx_handler_holding_a_brace_in_a_string:
        "<button onclick={() => save(\"}\")}>Go</button>\n", "{() => save(\"}\")}",
        "on:click=@{() => save(\"}\")}";
    a_jsx_handler_over_lines:
        "<button onclick={() => {\n  save()\n}}>Go</button>\n", "{() => {\n  save()\n}}",
        "on:click=@{() => …}";
}

/// It swallowed the rest of its line, the `</a>` too, so the element ends there with no error of
/// its own.
#[test]
fn a_jsx_value_left_open_is_the_one_error_and_its_element_ends_at_its_line() {
    let input = "<a href={x>hi</a>\n";
    assert_parse(
        "jsx_value_left_open",
        Entry::Content,
        input,
        &[bad_value(input, "{x>hi</a>", "href=@{…}")],
    );
}

#[test]
fn a_jsx_spread_in_a_tag_is_one_error() {
    let input = "<a {...props}>hi</a>\n";
    assert_parse(
        "jsx_spread_in_a_tag",
        Entry::Content,
        input,
        &[diag(
            Code::S078,
            at(input, "{...props}", 0),
            "{...props}",
            "`{...props}` can't stand among a tag's attributes",
            "Remove it, or write an attribute: name=\"text\" or name=@{value}.",
        )],
    );
}

/// The spec's worked case (Compiler → 10. The front end → The lexers → How one mode is built, "A
/// failing case of the mode switch"): "one error, at a real place". The hole, the value, the tag
/// and the `<p>` end at that line, and the `}` below closes the component.
#[test]
fn a_hole_left_open_in_a_quoted_value_is_its_strings_one_error() {
    let input = "component C(string b) {\n  <p class=\"a @{b\">Hi</p>\n}\n";
    assert_parse(
        "attribute_hole_left_open",
        Entry::File,
        input,
        &[diag(
            Code::S007,
            at(input, "\">Hi", 0).start..at(input, "\">Hi", 0).start + 1,
            "\"",
            "this string isn't closed before the end of its line",
            "Close it with `\"`, or use `\\n` or a `\"\"\"` string for text that spans lines.",
        )],
    );
}

#[test]
fn a_quoted_value_left_open_ends_at_its_line() {
    let input = "<a href=\"x>hi</a>\n";
    assert_parse(
        "attribute_value_left_open",
        Entry::Content,
        input,
        &[quoted_value_left_open(input, 0)],
    );
}

#[test]
fn a_hole_in_a_quoted_value_ends_at_its_line() {
    let input = "<a href=\"/b/@{x\n \">hi</a>\n";
    assert_parse(
        "attribute_hole_ends_at_its_line",
        Entry::Content,
        input,
        &[diag(
            Code::S046,
            at(input, "@{", 0),
            "@{",
            "this `@{` isn't closed on its line",
            "Put the expression on one line, or compute it into a constant first.",
        )],
    );
}

fn insertion_never_closed(input: &str) -> Diag {
    left_open(input, "@{", 0, "`}` where its code ends")
}

#[test]
fn a_closing_tag_ends_an_insertion_left_open() {
    let input = "<p>@{ x </p>\n";
    assert_parse(
        "insertion_ended_by_closing_tag",
        Entry::Content,
        input,
        &[insertion_never_closed(input)],
    );
}

#[test]
fn a_closing_tag_ends_an_attribute_insertion_left_open() {
    let input = "<a href=@{x>hi</a>\n";
    assert_parse(
        "attribute_insertion_ended_by_closing_tag",
        Entry::Content,
        input,
        &[insertion_never_closed(input)],
    );
}

#[test]
fn a_closing_tag_ends_a_block_and_an_insertion_left_open_with_one_error_each() {
    let input = "<p>@{ if (c) { x </p>\n";
    assert_parse(
        "insertion_and_block_ended_by_closing_tag",
        Entry::Content,
        input,
        &[
            insertion_never_closed(input),
            diag(
                Code::S021,
                at(input, "{ x", 0).start..at(input, "{ x", 0).start + 1,
                "{",
                "this `{` is never closed",
                "Close it with `}` where its block ends.",
            ),
        ],
    );
}
