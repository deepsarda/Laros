//! What an attribute's name starts with: `attr_name = name_start { attr_char }`, a letter or `_`,
//! though a digit, a `-` and a `:` may stand later in it (Language specification → Markup →
//! Attributes).

use laros_diagnostics::messages::S078;
use laros_diagnostics::words::Place;
use laros_syntax::SyntaxKind;

use crate::{Entry, assert_parse, at, diag, of_word};

#[test]
fn an_attribute_whose_name_starts_with_no_letter_is_one_error_over_all_of_it() {
    for (name, attribute) in [
        ("an_attribute_that_starts_with_a_digit", "1a=\"x\""),
        ("an_attribute_that_is_a_number", "2=\"x\""),
        ("an_attribute_that_starts_with_a_hyphen", "-b=\"x\""),
        ("an_attribute_that_starts_with_two_hyphens", "--h=@{1}"),
    ] {
        let input = format!("<p {attribute} id=\"d\">y</p>\n<i>z</i>\n");
        let expected = [diag(S078 {}, at(&input, attribute, 0), attribute)];
        let checked = assert_parse(name, Entry::Content, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::TAG_ATTRIBUTE), 1, "{input}");
        assert_eq!(checked.count(SyntaxKind::ELEMENT), 2, "{input}");
    }
}

/// Vue's `:` has a row in the table of words, and the attribute is one all the same.
#[test]
fn an_attribute_that_starts_with_vues_colon_is_one_error_at_its_name() {
    let input = "<p :class=\"x\" id=\"d\">y</p>\n<i>z</i>\n";
    assert_parse(
        "an_attribute_that_starts_with_a_colon",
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
