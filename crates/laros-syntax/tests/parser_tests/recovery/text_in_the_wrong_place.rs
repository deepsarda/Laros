//! Text where code goes is one error over the text, and what the code lexer would make of the
//! text (a `'` read as a quote, `//` read as a comment, a `,`) is part of that one mistake, never
//! an error of its own (Language specification → Markup → Text, rule 2; Compiler → 10. The front
//! end → The parser → Where the grammar alone can't choose, words at the top level of a body).
//! The next line parses as if the text weren't there.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Checked, Diag, Entry, assert_parse, at, check, diag};

fn text_in_the_wrong_place(input: &str, phrase: &str) -> Diag {
    diag(
        Code::S024,
        at(input, phrase, 0),
        phrase,
        &format!("`{phrase}` is text in the wrong place: a body's top level is code"),
        &format!(
            "Put it inside a tag, like <p>{phrase}</p>, or write it as a string: \"{phrase}\"."
        ),
    )
}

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
            let checked = assert_parse(
                stringify!($name),
                Entry::File,
                &input,
                &[text_in_the_wrong_place(&input, $line)],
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
}

#[test]
fn a_pasted_address_with_nothing_below_it_is_one_error() {
    // `//` that would be a refused comment in code.
    let input = "component C() {\n  see http://example.com/a\n}\n";
    let checked = assert_parse(
        "text_with_an_address_alone_in_a_component",
        Entry::File,
        input,
        &[text_in_the_wrong_place(input, "see http://example.com/a")],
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
    assert_parse(
        "text_with_an_address_above_markup_in_a_component",
        Entry::File,
        &input,
        &[text_in_the_wrong_place(&input, "see http://example.com/a")],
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
    assert_parse(
        "text_with_a_host_name_above_markup_in_a_component",
        Entry::File,
        &input,
        &[text_in_the_wrong_place(&input, "see http://example.com")],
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
    assert_parse(
        "markup_at_a_files_top_level",
        Entry::File,
        input,
        &[diag(
            Code::S072,
            at(input, "<", 0),
            "<",
            "a file's top level holds declarations and setup statements, so `<` can't stand here",
            "Move it into the component or function that uses it.",
        )],
    );
}
