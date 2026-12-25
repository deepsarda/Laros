//! "The same attribute twice on one tag is an error, at the second" (Language specification →
//! Markup → Attributes), whatever the form of each one's value. Its name is the whole of
//! `attr_name`, a `:` included, so `class:done` and `class` are two attributes. "On an element,
//! letter case doesn't tell two attributes apart, as in HTML, so `class` and `Class` are the same
//! one. After a `:` it does: `class:done` and `class:Done` are two classes.
//! On a component they're two names, like any others."

use laros_diagnostics::Code;

use super::bad_value;
use crate::recovery::assert_the_first_is_shown;
use crate::{Diag, Entry, assert_parse, at, diag};

fn repeated(input: &str, name: &str, nth: usize) -> Diag {
    diag(
        Code::S129,
        at(input, name, nth),
        name,
        &format!("`{name}` is on this tag already"),
        "Keep one of them.",
    )
}

macro_rules! repeated_once {
    ($($name:ident: $input:literal, $attr:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::Content,
                input,
                &[repeated(input, $attr, 1)],
            );
        }
    )*};
}

repeated_once! {
    the_same_attribute_with_two_texts: "<p class=\"a\" id=\"b\" class=\"c\">x</p>\n", "class";
    the_same_attribute_as_text_and_as_code: "<p title=\"a\" title=@{b}>x</p>\n", "title";
    the_same_attribute_with_no_value: "<input disabled disabled>\n", "disabled";
    the_same_attribute_with_and_without_a_value: "<input disabled=@{a} disabled>\n", "disabled";
    the_same_class_binding: "<p class:done=@{a} class:done=@{b}>x</p>\n", "class:done";
    the_same_handler: "<button on:click=@{a} on:click=@{b}>x</button>\n", "on:click";
    the_same_prop: "<Card title=\"a\" title=\"b\" />\n", "title";
    the_same_attribute_on_two_lines: "<p\n  class=\"a\"\n  class=\"b\"\n>x</p>\n", "class";
}

macro_rules! repeated_in_another_case {
    ($($(#[$note:meta])* $name:ident: $input:literal, $second:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::Content,
                input,
                &[repeated(input, $second, 0)],
            );
        }
    )*};
}

// On an element: the second is an error, whichever of the two has the capitals.
repeated_in_another_case! {
    a_class_and_one_with_a_capital: "<p class=\"a\" Class=\"b\">x</p>\n", "Class";
    a_class_in_capitals_and_one_without: "<p CLASS=\"a\" class=\"b\">x</p>\n", "class";
    a_boolean_attribute_in_two_cases: "<input disabled DISABLED>\n", "DISABLED";
    a_name_svg_writes_with_a_capital_and_one_without:
        "<svg viewBox=\"0 0 1 1\" viewbox=\"0 0 2 2\"></svg>\n", "viewbox";
    an_attribute_of_a_custom_element_in_two_cases:
        "<my-list Open open></my-list>\n", "open";
    /// Only what's after the `:` keeps its case, not the word before it.
    a_class_binding_whose_first_word_has_a_capital:
        "<p class:done=@{a} Class:done=@{b}>x</p>\n", "Class:done";
}

#[test]
fn names_after_a_colon_that_differ_in_case_are_two_and_clean() {
    assert_parse(
        "names_after_a_colon_in_two_cases",
        Entry::Content,
        concat!(
            "<p class:done=@{a} class:Done=@{b} class:DONE=@{c}>x</p>\n",
            "<my-list on:pick=@{d} on:Pick=@{e}></my-list>\n",
            "<Card on:save=@{f} on:Save=@{g} />\n",
            "<p style:color=@{h} style:Color=@{i}>y</p>\n",
        ),
        &[],
    );
}

/// The `class:Done` between them is another class, and the third is the first's name again.
#[test]
fn a_class_binding_repeated_after_one_in_another_case_is_one_error() {
    let input = "<p class:done=@{a} class:Done=@{b} class:done=@{c}>x</p>\n";
    assert_parse(
        "class_binding_repeated_after_one_in_another_case",
        Entry::Content,
        input,
        &[repeated(input, "class:done", 1)],
    );
}

#[test]
fn an_attribute_in_three_cases_is_an_error_at_the_second_and_the_third() {
    let input = "<p class=\"a\" Class=\"b\"\n  CLASS=\"c\">x</p>\n";
    assert_parse(
        "attribute_in_three_cases",
        Entry::Content,
        input,
        &[repeated(input, "Class", 0), repeated(input, "CLASS", 0)],
    );
}

#[test]
fn props_whose_names_differ_in_case_are_two_names_and_clean() {
    assert_parse(
        "props_in_different_cases",
        Entry::Content,
        "<Card title=\"a\" Title=\"b\" class=\"c\" Class=\"d\" open Open />\n",
        &[],
    );
}

/// The `Title` between them is another prop, and the third is the first's name again.
#[test]
fn a_prop_repeated_after_one_in_another_case_is_one_error() {
    let input = "<Card title=\"a\" Title=\"b\" title=\"c\" />\n";
    assert_parse(
        "prop_repeated_after_one_in_another_case",
        Entry::Content,
        input,
        &[repeated(input, "title", 1)],
    );
}

#[test]
fn an_attribute_written_three_times_is_an_error_at_the_second_and_the_third() {
    let input = "<p id=\"a\" id=\"b\"\n  id=\"c\">x</p>\n";
    assert_parse(
        "attribute_written_three_times",
        Entry::Content,
        input,
        &[repeated(input, "id", 1), repeated(input, "id", 2)],
    );
}

/// Two mistakes on one line, the repeated name and the value: it shows the first.
#[test]
fn a_repeated_attribute_with_a_bad_value_shows_that_its_name_is_repeated() {
    let input = "<p id=\"a\" id='b'>x</p>\n";
    assert_the_first_is_shown(
        "repeated_attribute_with_a_bad_value",
        Entry::Content,
        input,
        &[
            repeated(input, "id", 1),
            bad_value(input, "'b'", "id=\"b\"").safe("\"b\""),
        ],
    );
}

#[test]
fn attributes_whose_names_only_look_alike_are_clean() {
    assert_parse(
        "attributes_that_look_alike",
        Entry::Content,
        concat!(
            "<p class=\"a\" class:done=@{b} class:big=@{c} data-a=\"1\" data-b=\"2\">x</p>\n",
            "<input on:focus=@{d} on:blur=@{e} bind:value=@{f} value=\"g\">\n",
            // The same name on an element and on one inside it.
            "<p class=\"a\"><b class=\"a\">x</b></p>\n",
        ),
        &[],
    );
}
