//! A tag's or an attribute's name with a letter outside `a` to `z` and `A` to `Z` is one name with one error, as
//! a name in code is (Compiler → 10. The front end → The lexers → Errors the lexer finds), and the element
//! reads as it does with a right name.

use laros_diagnostics::messages::S013;

use crate::around::{assert_none, differs_by};
use crate::{Diag, Entry, diag};

/// The error at `name`, which starts at `start`.
fn no_name(start: usize, name: &str) -> Diag {
    let at = start..start + name.len();
    diag(S013::OtherLetters { found: name }, at, name)
}

#[test]
fn a_name_in_a_tag_with_another_letter_is_one_name_with_one_error() {
    let mut wrong = Vec::new();
    let place = (Entry::Content, "§\n<i>z</i>\n");
    for (name, right) in [("größe", "size"), ("é", "a")] {
        // Its end tag closes it, and has the same error.
        let element = |name: &str| format!("<{name}>\n  b\n</{name}>");
        wrong.extend(differs_by(place, &element(name), &element("b"), |start| {
            let end = start + format!("<{name}>\n  b\n</").len();
            vec![no_name(start + 1, name), no_name(end, name)]
        }));
        let attribute = |name: &str| format!("<p {name}=\"1\">a</p>");
        wrong.extend(differs_by(
            place,
            &attribute(name),
            &attribute(right),
            |start| vec![no_name(start + 3, name)],
        ));
    }
    assert_none(&wrong, 4);
}
