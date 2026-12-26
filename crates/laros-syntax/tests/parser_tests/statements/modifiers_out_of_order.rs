//! What stands before a value's type says how it's kept, in one order: `mut`, `url mut`,
//! `local mut`, `derived` or `source`, then the type (Language specification → Declarations →
//! Values, `ValueKind`). A `url` or a `local` with no `mut` behind it, a `mut` in front of one, and a `mut`
//! beside a `derived` or a `source`, which never changes by hand, are one error each. The value is declared
//! all the same.

use laros_diagnostics::{Message, messages::S151};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_errors, assert_parse, at, diag};

/// Asserts that `line` has one `error`, in a function's body and in a component.
#[track_caller]
fn assert_one_error(line: &str, error: impl Fn(&str) -> Diag) {
    for (entry, input) in [
        (Entry::Body, format!("a()\n{line}\nb()\n")),
        (
            Entry::File,
            format!("component C() {{\n  {line}\n  <p>a</p>\n}}\n"),
        ),
    ] {
        let checked = assert_errors(entry, &input, &[error(&input)]);
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input}");
    }
}

#[test]
fn a_url_or_a_local_alone_is_one_error_that_adds_mut() {
    for word in ["url", "local"] {
        assert_one_error(&format!("{word} string q = \"\""), |input| {
            let at = at(input, word, 0);
            diag(S151::Url { word }, at.clone(), word).safe_over(at.end..at.end, " mut")
        });
    }
}

#[test]
fn a_mut_in_front_of_a_url_or_a_local_is_one_error_that_swaps_them() {
    for word in ["url", "local"] {
        let written = format!("mut {word}");
        assert_one_error(&format!("{written} string q = \"\""), |input| {
            diag(S151::Order { word }, at(input, &written, 0), &written)
                .safe(&format!("{word} mut"))
        });
    }
}

#[test]
fn the_tree_of_a_value_with_its_words_out_of_order() {
    let input = "a()\nmut url string q = \"\"\nb()\n";
    let error = diag(
        S151::Order { word: "url" },
        at(input, "mut url", 0),
        "mut url",
    );
    assert_parse(
        "mut_url_in_a_body",
        Entry::Body,
        input,
        &[error.safe("url mut")],
    );
}

/// Neither is ever changed by hand, so the `mut` is the word too many.
#[test]
fn a_mut_beside_a_derived_or_a_source_is_one_error_that_drops_it() {
    for word in ["derived", "source"] {
        for written in [format!("mut {word}"), format!("{word} mut")] {
            assert_one_error(&format!("{written} number d = f()"), |input| {
                let message = match word {
                    "derived" => Message::from(S151::Derived { word }),
                    _ => S151::Source { word }.into(),
                };
                diag(message, at(input, &written, 0), &written).safe(word)
            });
        }
    }
}

/// `derived`, `url` and `local` are names too.
#[test]
fn a_value_named_like_one_of_the_words_is_none() {
    assert_parse(
        "values_named_like_modifiers",
        Entry::Body,
        "number derived = 1\nstring url = \"\"\nboolean local = true\nderived += 1\n",
        &[],
    );
}

/// The line break ends the first statement, and each line is whole by itself.
#[test]
fn a_modifiers_word_above_a_declaration_is_a_name_of_its_own() {
    assert_parse(
        "words_above_declarations",
        Entry::Body,
        "derived\nnumber x = 1\nurl\nmut string q = \"\"\nlocal\nmut string r = \"\"\n",
        &[],
    );
}
