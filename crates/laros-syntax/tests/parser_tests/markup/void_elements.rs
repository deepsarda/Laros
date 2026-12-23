//! HTML's void elements (Language specification → Markup → Tags: `"<" void_name { TagAttribute }
//! ">"`, with `void_name` one of area, base, br, col, embed, hr, img, input, link, meta, source,
//! track, wbr). Rule 3: they "count as closed straight away", so `<br>` and `<br />` are both
//! valid, and what follows one is its parent's content, not its own. Rule 5: a closing tag that
//! matches no open element is reported at itself, so a `</br>` closes nothing. Rule 2: an
//! uppercase tag is a component, so `<BR>` is no void element and needs its closing tag.

use laros_diagnostics::Code;

use crate::{Entry, assert_parse, at, diag};

/// `<br>` and `<img …>` end at their `>`: the text after each is the `<p>`'s, and neither has
/// content or a closing tag.
#[test]
fn a_void_element_ends_at_its_own_tag_and_what_follows_is_its_parents() {
    assert_parse(
        "void_elements_inside_text",
        Entry::Content,
        "<p>a<br>b<img src=\"x\">c</p>\n",
        &[],
    );
}

/// A void tag takes attributes of every form, a quoted value, a bare boolean and a hole, and
/// still ends at its `>`.
#[test]
fn a_void_tag_takes_every_form_of_attribute() {
    assert_parse(
        "void_element_with_attributes",
        Entry::Content,
        "<input type=\"text\" disabled name=@{n}>\n",
        &[],
    );
}

/// `<input type="text">` needs no `/>`, and `<br />` may still close itself (rule 3: both are
/// valid).
#[test]
fn a_void_tag_needs_no_slash_and_may_have_one() {
    assert_parse(
        "void_element_without_slash",
        Entry::Content,
        "<input type=\"text\">\n<br />\n",
        &[],
    );
}

/// A `</br>` has no open `<br>` to close, since a `<br>` is closed straight away: one error at
/// the stray closing tag, in an error node, and the `<p>` around it still closes. "Its fix is only
/// to remove it."
#[test]
fn a_closing_tag_of_a_void_element_closes_nothing() {
    let input = "<p>a</br>b</p>\n";
    assert_parse(
        "void_element_stray_close",
        Entry::Content,
        input,
        &[diag(
            Code::S123,
            at(input, "</br>", 0),
            "</br>",
            "</br> closes nothing: no <br> is open here",
            "Remove it.",
        )],
    );
}

/// `<BR>` is uppercase, so it's a component (rule 2), never the void `br`: it opens an element
/// that the `</p>` leaves open, which is rule 5's error at the `<BR>`, with the text after it
/// as its content.
#[test]
fn an_uppercase_br_is_a_component_and_needs_its_closing_tag() {
    let input = "<p>a<BR>b</p>\n";
    assert_parse(
        "void_name_in_uppercase_is_a_component",
        Entry::Content,
        input,
        &[diag(
            Code::S083,
            at(input, "<BR", 0),
            "<BR",
            "<BR> is never closed: </p> closes the <p> around it first",
            "Close it before the </p>: <p>a<BR>b</BR></p>.",
        )],
    );
}
