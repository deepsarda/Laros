//! A closing tag that doesn't match (Language specification → Markup → Tags, rule 5). "One that
//! doesn't is reported at the element it leaves open, and one that matches no open element at
//! itself." "A closing tag that is a misspelling of the innermost open element's name closes that
//! element, and so does an empty one, `</>`, with one error at the closing tag. A misspelling is
//! a name as close as "Did you mean" allows, or one in another letter case." "One for an element
//! HTML never closes, like `</br>`, closes nothing either, and its fix is only to remove it." So
//! does an empty one where no element is open.

use laros_diagnostics::Code;

use super::closes_nothing;
use crate::{Diag, Entry, assert_parse, at, diag};

/// The error at `written`, which closes the innermost element, `<name>`.
fn misspelled(input: &str, written: &str, name: &str) -> Diag {
    diag(
        Code::S122,
        at(input, written, 0),
        written,
        &format!("{written} doesn't match the <{name}> it closes"),
        &format!("Write </{name}>."),
    )
}

macro_rules! closes_the_innermost {
    ($($(#[$note:meta])* $name:ident: $input:literal, $written:literal closes $tag:literal;)*) => {$(
        $(#[$note])*
        #[test]
        fn $name() {
            let input = $input;
            assert_parse(
                stringify!($name),
                Entry::Content,
                input,
                &[misspelled(input, $written, $tag)],
            );
        }
    )*};
}

closes_the_innermost! {
    /// The spec's own case.
    a_closing_tag_with_two_letters_swapped: "<div>a</dvi>\n<b>c</b>\n", "</dvi>" closes "div";
    a_closing_tag_with_a_letter_missing: "<div><span>a</spn> b</div>\n", "</spn>" closes "span";
    a_closing_tag_with_another_digit: "<h1>a</h2>\n<p>b</p>\n", "</h2>" closes "h1";
    a_closing_tag_with_a_capital: "<div>a</Div>\n", "</Div>" closes "div";
    a_components_closing_tag_with_a_small_letter: "<Card>a</card>\n", "</card>" closes "Card";
    /// Every letter differs, and still it's the same name in another letter case.
    a_closing_tag_in_capitals: "<section>a</SECTION>\n", "</SECTION>" closes "section";
    an_empty_closing_tag: "<div><b>a</> c</div>\n", "</>" closes "b";
    /// XML's prefix, on the closing tag alone.
    a_closing_tag_with_a_prefix: "<svg><g>x</svg:g></svg>\n", "</svg:g>" closes "g";
}

/// The error at the `nth` `</>` of `input`, where no element is left for it to close.
fn nameless(input: &str, nth: usize) -> Diag {
    diag(
        Code::S131,
        at(input, "</>", nth),
        "</>",
        "this closing tag has no name, and there's nothing here for it to close",
        "Remove it.",
    )
}

/// The first `</>` of the first input closes the `<div>`, but it's written before the `</div>`
/// that does: the `</>` is the one that's too many, and the `</div>` keeps its element.
#[test]
fn an_empty_closing_tag_with_nothing_left_to_close_is_only_to_be_removed() {
    for (name, entry, input) in [
        (
            "nameless_closing_tag_before_the_elements_own",
            Entry::Content,
            "<div>a</></div>\n",
        ),
        (
            "nameless_closing_tag_on_a_line_before_the_elements_own",
            Entry::Content,
            "<div>\n  <b>a</b>\n  </>\n</div>\n<p>c</p>\n",
        ),
        (
            "nameless_closing_tag_after_an_element",
            Entry::Content,
            "<p>a</p></>\nb\n",
        ),
        ("nameless_closing_tag_in_text", Entry::Content, "a</>b\n"),
        (
            "nameless_closing_tag_in_a_component",
            Entry::File,
            "component C() {\n  <p>a</p></>\n  <b>c</b>\n}\n",
        ),
    ] {
        assert_parse(name, entry, input, &[nameless(input, 0)]);
    }
}

/// The first closes the `<b>`, as an empty one does, and only the second is left with nothing.
#[test]
fn a_second_empty_closing_tag_is_an_error_of_its_own() {
    let input = "<p><b>a</>\n</></p>\n";
    assert_parse(
        "second_nameless_closing_tag",
        Entry::Content,
        input,
        &[misspelled(input, "</>", "b"), nameless(input, 1)],
    );
}

/// `</` still being typed is an empty closing tag with no `>`: the one error is the same.
#[test]
fn a_closing_tag_with_neither_name_nor_gt_closes_the_innermost() {
    let input = "<div>a</\n";
    assert_parse(
        "closing_tag_with_no_name_and_no_gt",
        Entry::Content,
        input,
        &[diag(
            Code::S122,
            at(input, "</", 0),
            "</",
            "</> doesn't match the <div> it closes",
            "Write </div>.",
        )],
    );
}

/// "At most a third of the written name's length, and never less than 1" (Compiler → 12.
/// Diagnostics → A nearest name): `</ul>` is two letters from `li`, so it's no misspelling of it.
#[test]
fn a_closing_tag_too_far_from_the_open_ones_closes_nothing() {
    let input = "<li>x</ul></li>\n";
    assert_parse(
        "closing_tag_of_no_open_element",
        Entry::Content,
        input,
        &[closes_nothing(input, "ul", 0)],
    );
}

/// A name further out is that element's, however close it is to the innermost one's: `</h1>` closes
/// the `<h1>`, and the `<h2>` inside is the one left open.
#[test]
fn a_closing_tag_that_names_an_element_further_out_closes_that_one() {
    let input = "<h1><h2>x</h1>\n";
    assert_parse(
        "closing_tag_of_an_element_further_out",
        Entry::Content,
        input,
        &[diag(
            Code::S083,
            at(input, "<h2", 0),
            "<h2",
            "<h2> is never closed: </h1> closes the <h1> around it first",
            "Close it before the </h1>: <h1><h2>x</h2></h1>.",
        )],
    );
}

/// "A one-letter name takes only itself in the other letter case or a longer name" (Compiler → 12.
/// Diagnostics → A nearest name), so `</i>` is no misspelling of `<b>`. That it's there is the one
/// mistake: the `<b>` it was meant for ends with the block around both, and is no second error.
#[test]
fn a_closing_tag_in_place_of_the_elements_own_in_a_block_is_one_error() {
    for (name, input) in [
        (
            "other_closing_tag_at_the_end_of_an_ifs_block",
            "<p>@if (a) { <b>3</i> }</p>\n<p>c</p>\n",
        ),
        (
            "other_closing_tag_in_a_fors_block",
            "<ul>@for (Row r of rows; key r.id) { <b>3</i> }</ul>\n",
        ),
        (
            "other_closing_tag_in_a_block_over_lines",
            "<p>\n  @if (a) {\n    <b>3</i>\n  }\n  c\n</p>\n",
        ),
    ] {
        assert_parse(
            name,
            Entry::Content,
            input,
            &[closes_nothing(input, "i", 0)],
        );
    }
}

/// The block's `}` is still its own when text, or an `else`, stands after it.
#[test]
fn a_closing_tag_in_place_of_the_elements_own_leaves_what_follows_the_block_as_it_is() {
    for (name, input) in [
        (
            "other_closing_tag_in_a_block_before_text",
            "<p>@if (a) { <b>3</i> } c</p>\n",
        ),
        (
            "other_closing_tag_in_a_block_before_a_line_of_text",
            "<p>\n  @if (a) { <b>3</i> }\n  c\n</p>\n",
        ),
        (
            "other_closing_tag_in_an_ifs_block_before_its_else",
            "<p>@if (a) { <b>3</i> } else { c }</p>\n",
        ),
    ] {
        assert_parse(
            name,
            Entry::Content,
            input,
            &[closes_nothing(input, "i", 0)],
        );
    }
}

/// The error at the first `<b` of `input`, which no closing tag is written for.
fn never_closed(input: &str) -> Diag {
    diag(
        Code::S082,
        at(input, "<b", 0),
        "<b",
        "<b> is never closed",
        "Close it with `</b>`.",
    )
}

/// The block's `}` ends the `<b>` with it, and what's after the block is no part of either.
#[test]
fn an_element_left_open_in_a_block_is_one_error_at_its_tag() {
    for (name, input) in [
        ("element_left_open_in_a_block", "<p>@if (a) { <b>3 }</p>\n"),
        (
            "element_left_open_in_a_block_before_text",
            "<p>@if (a) { <b>3 } c</p>\n",
        ),
    ] {
        assert_parse(name, Entry::Content, input, &[never_closed(input)]);
    }
}

/// The `else` still continues its `@if`: it's no text of the `<b>`, which ends with the block.
#[test]
fn an_else_after_a_block_whose_element_is_left_open_continues_its_if() {
    for (name, input) in [
        (
            "element_left_open_in_an_ifs_block_before_its_else",
            "<p>@if (a) { <b>3 } else { c }</p>\n",
        ),
        (
            "element_left_open_in_an_ifs_block_before_an_else_if",
            "<p>@if (a) { <b>3 } else if (d) { c }</p>\n",
        ),
        (
            "element_left_open_in_an_ifs_block_before_an_else_if_and_an_else",
            "<p>@if (a) { <b>3 } else if (d) { c } else { e }</p>\n",
        ),
        (
            "element_left_open_in_an_ifs_block_before_an_else_that_holds_an_element",
            "<p>@if (a) { <b>3 } else { <i>c</i> } d</p>\n",
        ),
    ] {
        assert_parse(name, Entry::Content, input, &[never_closed(input)]);
    }
}

#[test]
fn a_closing_tag_with_nothing_open_closes_nothing() {
    let input = "a</div>b\n";
    assert_parse(
        "closing_tag_with_nothing_open",
        Entry::Content,
        input,
        &[closes_nothing(input, "div", 0)],
    );
}

/// The first `</p>` closed the element, so the second has none.
#[test]
fn a_second_closing_tag_closes_nothing() {
    let input = "<div><p>a</p></p></div>\n";
    assert_parse(
        "second_closing_tag",
        Entry::Content,
        input,
        &[closes_nothing(input, "p", 1)],
    );
}

fn of_a_void_element(input: &str, name: &str) -> Diag {
    let tag = format!("</{name}>");
    diag(
        Code::S123,
        at(input, &tag, 0),
        &tag,
        &format!("{tag} closes nothing: no <{name}> is open here"),
        "Remove it.",
    )
}

/// HTML's own habit of `<input></input>`, and a `</br>` for a `<br>`: never a misspelling of the
/// `<b>` around it, which is one letter away.
#[test]
fn a_closing_tag_of_a_void_element_is_only_to_be_removed() {
    for (name, input, void) in [
        (
            "void_element_and_its_closing_tag",
            "<p><input></input></p>\n",
            "input",
        ),
        (
            "void_closing_tag_near_an_open_name",
            "<b>a</br>c</b>\n",
            "br",
        ),
        ("void_closing_tag_alone", "a</img>\n", "img"),
    ] {
        assert_parse(
            name,
            Entry::Content,
            input,
            &[of_a_void_element(input, void)],
        );
    }
}

/// White space and line breaks before a closing tag's `>`, tags of one name inside each other,
/// and names one letter apart that each close their own.
#[test]
fn closing_tags_that_match_are_clean() {
    assert_parse(
        "closing_tags_that_match",
        Entry::Content,
        "<h1>a</h1\n><h2>b</h2 ><div><div>c</div></div><Div>d</Div><b>e<br></b>\n",
        &[],
    );
}
