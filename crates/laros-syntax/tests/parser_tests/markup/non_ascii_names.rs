//! A tag's or an attribute's name with a letter outside ASCII is one name with one error, as a
//! name in code is (Compiler → 10. The front end → The lexers → Errors the lexer finds: "A
//! letter outside `a` to `z` and `A` to `Z` in a name, like `größe`": "One name, with the error,
//! so it still resolves"; and "each is one error, never one per character"). `tag_name` and
//! `attr_char` take only ASCII letters (Language specification → Markup → Tags and Attributes).
//!
//! The wording of these errors in markup is still being settled (a tag's and an attribute's name
//! also hold `-`, which the code message doesn't list), so each is pinned by its code and its
//! anchor, and the tree is whole: every byte in one token, every range on a character boundary.

use std::ops::Range;

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Checked, Entry, at, check};

fn codes_and_anchors(checked: &Checked) -> Vec<(Code, Range<usize>)> {
    checked
        .diags
        .iter()
        .map(|d| (d.code, d.at.clone()))
        .collect()
}

/// The text of every token of `kind`, in order.
fn tokens(checked: &Checked, kind: SyntaxKind) -> Vec<String> {
    checked
        .root()
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| token.kind() == kind)
        .map(|token| token.text().to_owned())
        .collect()
}

/// `<größe></größe>`: each tag's name is one `TAG_NAME` token, with one error each, and the
/// element closes as its names match.
#[test]
fn a_tag_name_with_a_letter_outside_ascii_is_one_name_with_one_error() {
    let input = "component C() {\n  <größe>\n  </größe>\n}\n";
    let checked = check(Entry::File, input);
    assert_eq!(
        codes_and_anchors(&checked),
        [
            (Code::S013, at(input, "größe", 0)),
            (Code::S013, at(input, "größe", 1)),
        ]
    );
    assert_eq!(tokens(&checked, SyntaxKind::TAG_NAME), ["größe", "größe"]);
    assert_eq!(checked.count(SyntaxKind::ELEMENT), 1);
    assert_eq!(checked.count(SyntaxKind::END_TAG), 1);
    assert_eq!(checked.count(SyntaxKind::ERROR), 0);
}

/// `déf="1"`: the attribute's name is one `ATTR_NAME` token with one error, and its value and
/// the element read on.
#[test]
fn an_attribute_name_with_a_letter_outside_ascii_is_one_name_with_one_error() {
    let input = "component C() {\n  <p déf=\"1\">a</p>\n}\n";
    let checked = check(Entry::File, input);
    assert_eq!(
        codes_and_anchors(&checked),
        [(Code::S013, at(input, "déf", 0))]
    );
    assert_eq!(tokens(&checked, SyntaxKind::ATTR_NAME), ["déf"]);
    assert_eq!(tokens(&checked, SyntaxKind::ATTR_TEXT), ["1"]);
    assert_eq!(checked.count(SyntaxKind::END_TAG), 1);
    assert_eq!(checked.count(SyntaxKind::ERROR), 0);
}
