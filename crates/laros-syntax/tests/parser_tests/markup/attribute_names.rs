//! What an attribute's name starts with: `attr_name = name_start { attr_char }`, a letter or `_`,
//! though a digit, a `-` and a `:` may stand later in it (Language specification → Markup →
//! Attributes).

use laros_diagnostics::messages::{S020, S021, S078};
use laros_diagnostics::words::Place;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, diag, of_word};

#[test]
fn an_attribute_whose_name_starts_with_no_letter_is_one_error_over_all_of_it() {
    for attribute in ["1a=\"x\"", "2=\"x\"", "-b=\"x\"", "--h=@{1}"] {
        let input = format!("<p {attribute} id=\"d\">y</p>\n<i>z</i>\n");
        let expected = [diag(S078 {}, at(&input, attribute, 0), attribute)];
        let checked = assert_errors(Entry::Content, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::TAG_ATTRIBUTE), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 2, "{input}");
    }
}

/// Vue's `:` has a row in the table of words, and the attribute is one all the same.
#[test]
fn an_attribute_that_starts_with_vues_colon_is_one_error_at_its_name() {
    let input = "<p :class=\"x\" id=\"d\">y</p>\n<i>z</i>\n";
    assert_errors(
        Entry::Content,
        input,
        &[of_word(":class", Place::Attribute, at(input, ":class", 0))],
    );
}

#[test]
fn a_letter_or_an_underscore_starts_a_name_and_the_rest_may_follow() {
    assert_parse(
        "attribute_names_the_grammar_allows",
        Entry::Content,
        "<p _a=\"x\" b1 data-c-2=\"y\" on:click=@{d} class:e_f=@{g}>h</p>\n",
        &[],
    );
}

/// The one error of `prefix`, `on:` with nothing behind it: where the name goes, right behind it.
fn no_name(input: &str, prefix: &str) -> Diag {
    let (kind, example) = match prefix {
        "on:" => (prefix, "on:click=@{save}"),
        "class:" => (prefix, "class:open=@{isOpen}"),
        "style:" => (prefix, "style:--level=@{percent}"),
        _ => panic!("no prefix: {prefix}"),
    };
    diag(S020::Name { kind, example }, behind(input, prefix, 0), "")
}

/// The forms are "`on:name=@{handler}`, `class:name=@{boolean}`, `style:property=@{value}`" (Bindings).
#[test]
fn a_prefix_without_a_name_is_one_error_right_behind_it() {
    for (tag, prefix) in [
        ("<Sheet on: />", "on:"),
        ("<Sheet on:/>", "on:"),
        ("<button on:>a</button>", "on:"),
        ("<button class: >a</button>", "class:"),
        ("<p style: id=\"d\">a</p>", "style:"),
        ("<Sheet on: open on:close=@{shut} />", "on:"),
        ("<button on:=@{save}>a</button>", "on:"),
        ("<button\n  class:\n  id=\"d\"\n>a</button>", "class:"),
    ] {
        // At the end of the file, and in front of another element.
        for input in [tag.to_owned(), format!("{tag}\n<i>z</i>\n")] {
            assert_errors(Entry::Content, &input, &[no_name(&input, prefix)]);
        }
    }
}

#[test]
fn a_tag_goes_on_behind_a_prefix_without_a_name() {
    let input = "<Sheet on: open />\n<button class: id=\"d\">a</button>\n";
    let expected = [no_name(input, "on:"), no_name(input, "class:")];
    assert_parse("a_prefix_without_a_name", Entry::Content, input, &expected);
}

/// The prefix stands on a line of its own, which could show a second error.
#[test]
fn a_tag_that_breaks_off_behind_a_prefix_has_the_error_of_the_tag_alone() {
    let not_closed = diag(S021::Tag {}, 0..1, "<");
    assert_errors(Entry::Content, "<button\n  on:", &[not_closed]);
}

#[test]
fn a_prefix_with_its_name_or_in_a_text_has_no_error() {
    let input = "<p on:close=@{shut} class:done=@{d} style:--level=@{n} title=\"on: class: \">on: class: style:</p>\n";
    assert_errors(Entry::Content, input, &[]);
}
