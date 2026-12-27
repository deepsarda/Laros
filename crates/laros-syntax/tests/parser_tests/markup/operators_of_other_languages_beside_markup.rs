//! Where a word of another language, or `<>`, stands beside markup. "Where one stands as the
//! operator, it's one compile error there" (Language specification → Lexical structure → Operators
//! and punctuation), and after an element there's nothing it could join: an element is no operand,
//! so the words are text a body's top level can't hold. A line that starts with one after a value
//! continues it.

use laros_diagnostics::{messages::S021, words::Place};

use super::tag_names::no_name_at_all;
use crate::recovery::{text_behind_an_element, text_in_code, text_with_no_fix};
use crate::{Entry, assert_errors, assert_parse, at, check, diag, of_word};

const TEXTS: [&str; 7] = [
    "and welcome",
    "or not",
    "in the list",
    "not in the list",
    "as a friend",
    "instanceof something else",
    "and welcome to the shop",
];

#[test]
fn text_that_starts_with_an_operators_word_beside_an_element_is_text_in_the_wrong_place() {
    for text in TEXTS {
        for between in [" ", "\n  "] {
            for element in ["<b>Hello</b>", "<br>", "<Card />"] {
                let line = format!("{element}{between}{text}");
                let input = format!("page P() {{\n  {line}\n}}\nnumber z = 1\n");
                let expected = match (between, element) {
                    ("\n  ", _) => text_in_code(&input, text),
                    // A component can show elements that can't stand in a `<p>`.
                    (_, "<Card />") => text_with_no_fix(&input, text),
                    _ => text_behind_an_element(&input, &line, text),
                };
                assert_eq!(check(Entry::File, &input).diags, [expected], "{input:?}");
            }
        }
    }
}

/// Markup's content holds text, so there it's no mistake.
#[test]
fn text_that_starts_with_an_operators_word_in_an_elements_content_is_no_error() {
    for text in TEXTS {
        for between in [" ", "\n  "] {
            let input = format!("<div><b>Hello</b>{between}{text}</div>\n");
            assert_eq!(check(Entry::Content, &input).diags, [], "{input:?}");
        }
    }
}

#[test]
fn the_trees_of_an_operators_word_below_an_element_and_below_a_value() {
    let input = concat!(
        "page P() {\n",
        "  <b>Hello</b> and welcome\n",
        "  <i>a</i>\n",
        "  in the list\n",
        "}\n",
        "page Q() {\n",
        "  number x = a\n",
        "  and b\n",
        "  <p>@{x}</p>\n",
        "}\n",
    );
    assert_parse(
        "operators_words_below_an_element_and_below_a_value",
        Entry::File,
        input,
        &[
            text_behind_an_element(input, "<b>Hello</b> and welcome", "and welcome"),
            text_in_code(input, "in the list"),
            of_word("and", Place::Between, at(input, "and", 1)),
        ],
    );
}

/// The attribute's end is found behind the element, so the word is the one mistake.
#[test]
fn an_operators_word_before_an_element_is_one_error_in_an_attribute_over_several_lines() {
    let input = "component A() {\n  <p title=\"a\n  @{a and <b>x</b>}\">b</p>\n}\n";
    let expected = of_word("and", Place::Between, at(input, "and", 0));
    assert_errors(Entry::File, input, &[expected]);
}

/// In content, a line that starts with `<>` below a `@{` that's still open starts markup, unless a
/// value goes on with it.
#[test]
fn an_empty_tag_below_an_insertion_left_open_is_an_error_of_its_own() {
    let input = concat!(
        "page P() {\n",
        "  <p>@{a\n",
        "  <>text</></p>\n",
        "  <p>@{b\n",
        "  <> text</p>\n",
        "}\n",
    );
    let left_open = |nth| {
        let hole = at(input, "@{", nth);
        let start = hole.start;
        diag(S021::Value {}, hole, "@{").not_safe_over(start..start, "\\")
    };
    let never_closed = of_word("<>", Place::MarkupWord, at(input, "<>", 1)).safe("");
    assert_errors(
        Entry::File,
        input,
        &[
            left_open(0),
            no_name_at_all(input, 0, 0),
            left_open(1),
            never_closed,
        ],
    );
}
