//! Where a word of another language, or `<>`, stands beside markup. "Where one stands as the
//! operator, it's one compile error there" (Language specification → Lexical structure → Operators
//! and punctuation), and after an element there's nothing it could join: an element is no operand,
//! so the words are text a body's top level can't hold. A line that starts with one after a value
//! continues it.

use laros_diagnostics::Code;

use crate::{Diag, Entry, assert_parse, at, check, diag};

/// The one error over `text`, written between the statements of a body.
fn text_in_a_body(input: &str, text: &str) -> Diag {
    diag(
        Code::S024,
        at(input, text, 0),
        text,
        &format!("`{text}` is text in the wrong place: a body's top level is code"),
        &format!("Put it inside a tag, like <p>{text}</p>, or write it as a string: \"{text}\"."),
    )
}

/// The error of a `text` behind an `element` on its line: both belong in the `tag`.
fn text_after(input: &str, tag: &str, element: &str, text: &str) -> Diag {
    Diag {
        fix: format!("Put it inside a tag, like <{tag}>{element} {text}</{tag}>."),
        ..text_in_a_body(input, text)
    }
}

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
            // A component can show elements that can't stand in a `<p>`.
            for (element, tag) in [("<b>Hello</b>", "p"), ("<br>", "p"), ("<Card />", "div")] {
                let input = format!("page P() {{\n  {element}{between}{text}\n}}\nnumber z = 1\n");
                let expected = if between == " " {
                    text_after(&input, tag, element, text)
                } else {
                    text_in_a_body(&input, text)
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
            text_after(input, "p", "<b>Hello</b>", "and welcome"),
            text_in_a_body(input, "in the list"),
            diag(
                Code::S149,
                at(input, "and", 1),
                "and",
                "Laros has no `and`",
                "Write `&&` instead.",
            )
            .safe("&&"),
        ],
    );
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
        diag(
            Code::S021,
            at(input, "@{", nth),
            "@{",
            "this `@{` is never closed",
            "Close it with `}` where its code ends.",
        )
    };
    let no_name = |nth| {
        diag(
            Code::S124,
            at(input, "<>", nth),
            "<>",
            "a tag needs a name, and `<>` has none",
            "Remove it and its `</>`: markup holds any number of children side by side.",
        )
    };
    assert_parse(
        "empty_tags_below_insertions_left_open",
        Entry::File,
        input,
        &[left_open(0), no_name(0), left_open(1), no_name(1)],
    );
}
