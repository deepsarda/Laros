//! "A closing tag in code that no element is open for is the 'closes nothing' error above, never
//! a comparison with `<`. One for an element HTML never closes, like `</br>`, closes nothing
//! either, and its fix is only to remove it" (Language specification → Markup → Tags, rule 5).
//! One that an element is open for ends the block it stands in, as "any `</`" is in the recovery
//! set of an element's content: the block's `{` is the one never closed.

use laros_diagnostics::messages::{S021, S061};

use super::super::{closes_nothing, still_open};
use crate::recovery::assert_the_first_is_shown;
use crate::{Diag, Entry, assert_errors, assert_parse, assert_tree, at, diag};

macro_rules! closes_nothing_in_code {
    ($($(#[$note:meta])* $name:ident: $input:expr, $tag:literal, $nth:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input: &str = $input;
            assert_errors(
                Entry::File,
                input,
                &[closes_nothing(input, $tag, $nth)],
            );
        }
    )*};
}

closes_nothing_in_code! {
    a_second_closing_tag_on_the_line_of_a_component:
        "component C() {\n  <div>x</div></div>\n}\n", "div", 1;
    a_second_closing_tag_on_the_next_line_of_a_component:
        "component C() {\n  <div>x</div>\n  </div>\n  number a = 1\n}\n", "div", 1;
    a_closing_tag_first_in_a_component:
        "component C() {\n  </div>\n  <p>a</p>\n}\n", "div", 0;
    a_closing_tag_after_an_ifs_block:
        "component C(boolean x) {\n  if (x) { <b>1</b> }\n  </div>\n}\n", "div", 0;
    a_closing_tag_alone_in_an_ifs_block:
        "component C(boolean x) {\n  if (x) { </div> }\n  <b>1</b>\n}\n", "div", 0;
    a_closing_tag_in_a_function:
        "function void f() {\n  number a = 1\n  </p>\n}\n", "p", 0;
    /// `a </p>` is no comparison of `a`.
    a_closing_tag_after_a_value: "function number f(number a) {\n  return a </p>\n}\n", "p", 0;
    a_second_closing_tag_in_a_fors_block:
        "component C() {\n  <ul>@for (Row r of rows; key r.id) { <li>y</li></li> }</ul>\n}\n",
        "li", 1;
    /// The call's own `)` still closes it.
    a_closing_tag_after_an_argument:
        "component C(number a) {\n  number c = g(a </p>)\n}\nnumber b = 1\n", "p", 0;
    a_closing_tag_in_an_insertion_after_a_value:
        "component C(number a) {\n  <p>@{a </b>} c</p>\n}\n", "b", 0;
    a_closing_tag_among_the_fields_of_a_record: "record Todo { string a </p>, number b }\n", "p", 0;
    a_closing_tag_among_the_fields_of_a_record_literal:
        "Todo t = Todo { a: 1 </p>, b: 2 }\n", "p", 0;
    a_closing_tag_among_the_settings_of_a_config:
        "config { server { port: 1 </p>, host: \"a\" } }\n", "p", 0;
    a_closing_tag_among_the_entries_of_a_head:
        "page P() {\n  head { title: \"a\" </p>, description: \"b\" }\n  <p>a</p>\n}\n", "p", 0;
    a_closing_tag_among_tokens: "tokens { color { a: \"x\" </p>, b: \"y\" } }\n", "p", 0;
}

/// The error at `written`, a closing tag cut short by the `}` of the insertion it stands in.
fn cut_short(input: &str, written: &str) -> Diag {
    let range = at(input, written, 0);
    match written.strip_prefix("</") {
        Some("") => diag(S061::NoName {}, range, written).safe(""),
        name => {
            let name = name.expect("a closing tag");
            diag(S061::Named { name }, range, written).not_safe("")
        }
    }
}

macro_rules! closing_tag_cut_short_in_an_insertion {
    ($($(#[$note:meta])* $name:ident: $input:literal, $written:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_errors(Entry::File, input, &[cut_short(input, $written)]);
        }
    )*};
}

// The insertion's `}` closes it and is no part of the tag, and what's before the `</` is a value:
// a name with a capital opens no type arguments with it.
closing_tag_cut_short_in_an_insertion! {
    a_closing_tag_with_no_name_after_a_value_in_an_insertion:
        "component C(number a) {<p>@{a</}</p>}\n", "</";
    a_closing_tag_with_no_name_after_a_capital_in_an_insertion:
        "component C(){<p>@{C</}</p>}\n", "</";
    a_closing_tag_with_no_gt_after_a_types_name_in_an_insertion:
        "component C(){<p>@{List</b}</p>}\n", "</b";
}

/// In a start tag, a `</` ends an insertion whatever stands behind it, so there the `@{` is the one left open.
#[test]
fn a_closing_tag_with_no_name_ends_an_attributes_insertion() {
    let input = "component C(){<p class=@{C</}>x</p>}\n";
    assert_errors(
        Entry::File,
        input,
        &[diag(S021::Value {}, at(input, "@{", 0), "@{")],
    );
}

#[test]
fn a_closing_tag_of_an_element_around_a_block_ends_the_block() {
    for input in [
        "component C(boolean x) {\n  <div>@if (x) { <b>y</b> </div>\n  <p>z</p>\n}\n",
        "component C(boolean x) {\n  <div>\n    @if (x) {\n      <b>y</b>\n  </div>\n  <p>z</p>\n}\n",
        "component C(boolean x) {\n  <div>@if (x) { y } else { <b>z</b> </div>\n}\n",
    ] {
        let last_brace = input[..input.find("<b>").expect("a <b>")]
            .matches('{')
            .count()
            - 1;
        assert_errors(
            Entry::File,
            input,
            &[diag(S021::Brace {}, at(input, "{", last_brace), "{")],
        );
    }
}

/// Both are really never closed, the block and the `<b>` in it, and their line shows the first.
#[test]
fn a_closing_tag_that_ends_a_block_and_an_element_in_it_is_a_mistake_of_each() {
    let input = "<div>@if (a) { <b>x</div>\n";
    assert_the_first_is_shown(
        "block_and_an_element_in_it_left_open",
        Entry::Content,
        input,
        &[
            diag(S021::Brace {}, at(input, "{", 0), "{"),
            still_open(input, "b", "</div>"),
        ],
    );
}

/// A `<` with a space after it, or before a name, still compares.
#[test]
fn a_less_than_in_code_still_compares() {
    assert_parse(
        "less_than_near_markup",
        Entry::File,
        "component C(number a) {\n  boolean b = a < 3\n  if (a < 4) { <p>x</p> }\n}\n",
        &[],
    );
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_closing_tags() {
    for (name, entry, input) in [
        (
            "a_closing_tag_with_no_name_after_a_capital_in_an_insertion",
            Entry::File,
            "component C(){<p>@{C</}</p>}\n",
        ),
        (
            "a_closing_tag_with_no_gt_after_a_types_name_in_an_insertion",
            Entry::File,
            "component C(){<p>@{List</b}</p>}\n",
        ),
        (
            "a_closing_tag_among_the_fields_of_a_record",
            Entry::File,
            "record Todo { string a </p>, number b }\n",
        ),
    ] {
        assert_tree(name, entry, input);
    }
}
