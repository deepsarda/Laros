//! Attribute values that break: JSX's `name={…}` and `{...props}` are one error each over all of
//! what's written ("a value written any other way is one error, over the whole value": Language
//! specification → Markup → Attributes); a quoted value or a hole ends at its line (Compiler →
//! 10. The front end → The lexers → How one mode is built, the worked case, and The parser →
//! Recovery, rule 3); and `</` ends code inside an `@{` in markup (Recovery, rule 1's table).

use laros_diagnostics::{
    NoteId,
    messages::{S021, S046, S120},
    words::Place,
};

use super::{left_open, quoted_value_left_open, refused_value};
use crate::{Diag, Entry, assert_parse, at, diag, of_word};

macro_rules! jsx_value {
    ($($name:ident: $input:literal, $value:literal $(, safe $safe:literal)?;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::Content,
                input,
                &[refused_value(input, $value, S120::Braces {})$(.safe($safe))?],
            );
        }
    )*};
}

jsx_value! {
    // `)` alone is no code, so an `@` in front would be the next mistake.
    a_jsx_value_holding_a_stray_paren: "<a href={)}>hi</a>\n", "{)}";
    a_jsx_value_holding_a_name: "<a href={x}>hi</a>\n", "{x}", safe "@{x}";
    a_jsx_handler_holding_a_brace_in_a_string:
        "<button on:click={() => save(\"}\")}>Go</button>\n", "{() => save(\"}\")}",
        safe "@{() => save(\"}\")}";
    a_jsx_handler_over_lines:
        "<button on:click={() => {\n  save()\n}}>Go</button>\n", "{() => {\n  save()\n}}",
        safe "@{() => {\n  save()\n}}";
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
        &[refused_value(input, "{x>hi</a>", S120::Braces {})],
    );
}

#[test]
fn a_jsx_spread_in_a_tag_is_one_error() {
    let input = "<a {...props}>hi</a>\n";
    assert_parse(
        "jsx_spread_in_a_tag",
        Entry::Content,
        input,
        &[of_word(
            "{...props}",
            Place::Attribute,
            at(input, "{...props}", 0),
        )],
    );
}

/// The spec's worked case (Compiler → 10. The front end → The lexers → How one mode is built, "A
/// failing case of the mode switch"): "one error, at a real place". "The hole ends before the quote",
/// which closes the value, so `Hi` is text, the `</p>` closes the `<p>`, and the `}` below closes the
/// component.
#[test]
fn a_hole_left_open_in_a_quoted_value_is_one_error_and_ends_before_its_quote() {
    let input = "component C(string b) {\n  <p class=\"a @{b\">Hi</p>\n}\n";
    assert_parse(
        "attribute_hole_left_open",
        Entry::File,
        input,
        &[left_open(input, "@{", 0, NoteId::CloseHole)],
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
        &[diag(S046 { sign: "@{" }, at(input, "@{", 0), "@{")],
    );
}

fn insertion_never_closed(input: &str) -> Diag {
    left_open(input, "@{", 0, NoteId::CloseHole)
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
    let input = "<p>@{\n  if (c) { x </p>\n";
    assert_parse(
        "insertion_and_block_ended_by_closing_tag",
        Entry::Content,
        input,
        &[
            insertion_never_closed(input),
            diag(
                S021 {
                    open: "{",
                    close: NoteId::CloseBlock,
                },
                at(input, "{ x", 0).start..at(input, "{ x", 0).start + 1,
                "{",
            ),
        ],
    );
}
