//! Text where code goes is one error over the text, and what the code lexer would make of the
//! text (a `'` read as a quote, an address that lacks its quotes, a `,`) is part of that one mistake,
//! never an error of its own (Language specification → Markup → Text, rule 2; Compiler → 10. The front
//! end → The parser → Where the grammar alone can't choose, words at the top level of a body).
//! The next line parses as if the text weren't there.

use laros_diagnostics::messages::S072;
use laros_syntax::SyntaxKind;

use super::{text_behind_an_element, text_in_code};
use crate::{Checked, Entry, assert_errors, assert_tree, at, check, diag};

/// The text of every element, outermost first.
fn element_texts(checked: &Checked) -> Vec<String> {
    checked
        .root()
        .descendants()
        .filter(|n| n.kind() == SyntaxKind::ELEMENT)
        .map(|n| n.text().to_string())
        .collect()
}

fn in_a_component(line: &str) -> String {
    format!("component C() {{\n  {line}\n  <p>hi</p>\n}}\n")
}

macro_rules! one_error_over_the_line {
    ($($name:ident: $line:literal;)*) => {$(
        #[test]
        fn $name() {
            let input = in_a_component($line);
            let checked = assert_errors(
                Entry::File,
                &input,
                &[text_in_code(&input, $line)],
            );
            assert_eq!(checked.count(SyntaxKind::ERROR), 1);
            assert_eq!(element_texts(&checked), ["<p>hi</p>"]);
        }
    )*};
}

one_error_over_the_line! {
    // A `'` that would open a single-quoted string in code.
    text_with_an_apostrophe_in_a_component: "Hello there it's me";
    text_with_a_comma_in_a_component: "Welcome back, friend";
    // Words that start a declaration or a test's statement elsewhere.
    text_that_starts_with_let: "let me know";
    text_that_starts_with_record: "record keeping";
    text_that_starts_with_record_and_goes_on: "record keeping, always";
    text_that_starts_with_layout: "layout matters!";
    text_that_starts_with_page: "page title here";
    text_that_starts_with_page_and_another_capital: "Page Two of three";
    text_that_starts_with_mock: "mock data";
    text_that_starts_with_mock_and_goes_on: "mock data here";
    text_that_starts_with_provide: "provide help, always";
    // A number, and a word that joins two numbers in code.
    text_that_starts_with_a_number: "5 per person";
}

#[test]
fn a_pasted_address_with_nothing_below_it_is_one_error() {
    // Where code has a value, this address would be a text that lacks its quotes.
    let input = "component C() {\n  see http://example.com/a\n}\n";
    let checked = assert_errors(
        Entry::File,
        input,
        &[text_in_code(input, "see http://example.com/a")],
    );
    assert_eq!(checked.count(SyntaxKind::ERROR), 1);
}

#[test]
fn a_pasted_address_above_markup_is_one_error_and_the_markup_parses() {
    let input = in_a_component("see http://example.com/a");
    let checked = check(Entry::File, &input);
    assert_eq!(
        element_texts(&checked),
        ["<p>hi</p>"],
        "the `<p>hi</p>` below the address is the component's one element"
    );
    assert_errors(
        Entry::File,
        &input,
        &[text_in_code(&input, "see http://example.com/a")],
    );
}

#[test]
fn a_pasted_host_name_above_markup_is_one_error_and_the_markup_parses() {
    let input = in_a_component("see http://example.com");
    let checked = check(Entry::File, &input);
    assert_eq!(
        element_texts(&checked),
        ["<p>hi</p>"],
        "the `<p>hi</p>` below the address is the component's one element"
    );
    assert_errors(
        Entry::File,
        &input,
        &[text_in_code(&input, "see http://example.com")],
    );
}

/// A file's top level takes no markup: one error at its `<`, the first token no production
/// takes there, and the markup's own `'` is text. The error node ends at the line, so the next
/// line's declaration parses as one (Compiler → 10. The front end → The parser → Recovery,
/// rule 3: a broken statement resumes at the next line that can start one).
#[test]
fn markup_at_a_files_top_level_is_one_error_and_the_next_line_parses() {
    let input = "<p>It's here</p>\nnumber b = 2\n";
    let checked = check(Entry::File, input);
    assert_eq!(
        checked.count(SyntaxKind::VALUE_DECL),
        1,
        "`number b = 2` on the line below the markup is a declaration of its own"
    );
    assert_errors(
        Entry::File,
        input,
        &[diag(
            S072::Tag {},
            at(input, "<p>It's here</p>", 0),
            "<p>It's here</p>",
        )],
    );
}

/// The element before it is a statement, and what follows on its line is the text. Both belong in the
/// tag, as one line of text on the page.
#[test]
fn text_after_an_element_on_its_line_is_one_error_over_the_text() {
    for (line, phrase) in [
        ("<b>x</b> hello", "hello"),
        ("<b>x</b>, hello there", ", hello there"),
        ("<b>x</b>! Hi", "! Hi"),
        ("<b>x</b> hello <i>there</i>", "hello <i>there</i>"),
    ] {
        let input = in_a_component(line);
        let expected = [text_behind_an_element(&input, line, phrase)];
        let checked = assert_errors(Entry::File, &input, &expected);
        assert_eq!(element_texts(&checked), ["<b>x</b>", "<p>hi</p>"], "{line}");
    }
}

/// "A block that produces markup … is code too, and gives the same error" (Language specification →
/// Markup → Text, rule 2), and so is an arm of a component's `match`.
#[test]
fn text_in_an_arms_place_is_one_error_over_the_text() {
    for text in ["Loading more", "Loading, please", "5 per person"] {
        let input = format!(
            "component C(Status s) {{\n  match (s) {{\n    A => {text}\n    _ => <p>hi</p>\n  }}\n}}\n"
        );
        let expected = [text_in_code(&input, text)];
        let checked = assert_errors(Entry::File, &input, &expected);
        assert_eq!(checked.count(SyntaxKind::MATCH_ARM), 2, "{text}");
    }
}

/// The text goes to the end of its line, so a comment there goes into the tag with it.
#[test]
fn text_with_a_comment_after_it_is_one_error_over_both() {
    let text = "Hello there <!-- for now -->";
    let input = in_a_component(text);
    let expected = [text_in_code(&input, text)];
    assert_errors(Entry::File, &input, &expected);
}

/// The errors above are the same with every form. A tree is kept once for each way the parser recovers.
#[test]
fn the_whole_trees_of_text_in_the_wrong_place() {
    assert_tree(
        "two_words_in_an_arm",
        Entry::File,
        concat!(
            "component C(Status s) {\n",
            "  match (s) {\n",
            "    A => Loading more\n",
            "    _ => <p>hi</p>\n",
            "  }\n",
            "}\n"
        ),
    );
}
