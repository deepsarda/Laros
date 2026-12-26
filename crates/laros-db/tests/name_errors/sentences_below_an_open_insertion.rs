//! An `@{` whose `}` was forgotten in a page's text, with more of that text on the line below. The one error
//! is at the `@{`. The words below are still the page's, though each of these would be something as code: a
//! name that nothing declares, a string left open, a list, a tag, or a word of Laros like `if`.

use laros_diagnostics::messages::S021;

use crate::{Expected, assert_errors, assert_no_errors, error, unknown};

const SENTENCES: [&str; 14] = [
    "Welcome back!",
    "You have new messages.",
    "You have @{count} messages.",
    "Welcome back, my friend.",
    "your cart is empty",
    "It's nice to see you.",
    "There are 3 items (or more) here.",
    "Click <a href=\"/x\">here</a> to go on.",
    "<b>Welcome</b> back",
    "if you want, write to us.",
    "for more, see below",
    "return soon!",
    "Price: 3 EUR",
    "- see you soon",
];

/// A component that greets with `greeting`, and goes on with `sentence` on the next line.
fn component(greeting: &str, sentence: &str) -> String {
    format!(
        "component C(string name, number count) {{\n  <p>Hello {greeting}\n    {sentence}</p>\n  <b>x</b>\n}}\n"
    )
}

/// The error of the `@{`. Its quick fix writes the `\` that makes it text.
fn left_open() -> Expected {
    error(S021::Value {}).rewritten_in_front("", "\\")
}

#[test]
fn a_forgotten_brace_above_a_sentence_is_the_one_error() {
    for sentence in SENTENCES {
        println!("{sentence}");
        let file = component("«@{»name", sentence);
        assert_errors(&[("ui/c.component.lr", &file)], &[left_open()]);
    }
}

/// Only what the open `@{` took has no error of its own, like the `lost` in its sentence.
#[test]
fn the_elements_around_one_with_a_forgotten_brace_keep_their_errors() {
    let file = "component C(string name) {
  <i>@{«first»}</i>
  <p>Hello «@{»name
    You have @{lost} messages.</p>
  <b>@{«last»}</b>
}
";
    assert_errors(
        &[("ui/c.component.lr", file)],
        &[unknown("first", None), left_open(), unknown("last", None)],
    );
}

#[test]
fn the_same_sentences_below_a_closed_insertion_have_no_error() {
    for sentence in SENTENCES {
        println!("{sentence}");
        let file = component("@{name}, hi!", sentence);
        assert_no_errors(&[("ui/c.component.lr", &file)]);
    }
}
