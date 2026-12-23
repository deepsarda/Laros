//! What stands before a value's type says how it's kept, in one order: `mut`, `url mut`,
//! `local mut`, `derived` or `source`, then the type (Language specification → Declarations →
//! Values, `ValueKind`). Any other order, a word written twice, and a `url` or `local` with no
//! `mut` are one error over the words, which writes them right, and the value is still declared.

use laros_diagnostics::Code;
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

fn cannot_declare(input: &str, words: &str, right: &str) -> Diag {
    diag(
        Code::S151,
        at(input, words, 0),
        words,
        &format!("a value can't be declared with `{words}`"),
        &format!("Write `{right}`."),
    )
}

/// Asserts one error over `words` in a function's body and in a component.
#[track_caller]
fn assert_out_of_order(name: &str, words: &str, rest: &str, right: &str) {
    let line = format!("{words} {rest}");
    for (place, entry, input) in [
        ("body", Entry::Body, format!("a()\n{line}\nb()\n")),
        (
            "component",
            Entry::File,
            format!("component C() {{\n  {line}\n  <p>a</p>\n}}\n"),
        ),
    ] {
        let checked = assert_parse(
            &format!("{name}_in_a_{place}"),
            entry,
            &input,
            &[cannot_declare(&input, words, right)],
        );
        assert_eq!(checked.count(SyntaxKind::VALUE_DECL), 1, "{input}");
    }
}

#[test]
fn a_word_after_the_type_is_one_error_that_moves_it_before() {
    assert_out_of_order(
        "mut_after_the_type",
        "number mut",
        "count = 0",
        "mut number count",
    );
    assert_out_of_order(
        "url_mut_after_the_type",
        "string url mut",
        "q = \"\"",
        "url mut string q",
    );
    assert_out_of_order(
        "mut_after_the_type_and_local_before",
        "local string mut",
        "q = \"\"",
        "local mut string q",
    );
}

#[test]
fn two_words_in_the_wrong_order_are_one_error_that_swaps_them() {
    assert_out_of_order("mut_url", "mut url", "string q = \"\"", "url mut string q");
    assert_out_of_order(
        "mut_local",
        "mut local",
        "string q = \"\"",
        "local mut string q",
    );
}

/// A derived value is never changed by hand, so its `mut` is the word too many.
#[test]
fn a_mut_beside_derived_is_one_error_that_drops_it() {
    assert_out_of_order(
        "derived_mut",
        "derived mut",
        "number d = 1",
        "derived number d",
    );
    assert_out_of_order(
        "mut_derived",
        "mut derived",
        "number d = 1",
        "derived number d",
    );
}

#[test]
fn a_word_written_twice_is_one_error_that_drops_one() {
    assert_out_of_order("mut_mut", "mut mut", "number x = 1", "mut number x");
    assert_out_of_order(
        "url_url_mut",
        "url url mut",
        "string q = \"\"",
        "url mut string q",
    );
}

#[test]
fn a_url_or_a_local_alone_is_one_error_that_adds_mut() {
    assert_out_of_order("url_alone", "url", "string q = \"\"", "url mut string q");
    assert_out_of_order(
        "local_alone",
        "local",
        "string q = \"\"",
        "local mut string q",
    );
}

/// `derived` and `url` are names too, so `number derived` alone declares one. With another name
/// after it on its line, the word is out of its place.
#[test]
fn a_derived_after_the_type_is_one_error_when_the_name_follows_it() {
    assert_parse(
        "values_named_like_modifiers",
        Entry::Body,
        "number derived = 1\nstring url = \"\"\nboolean local = true\nderived += 1\n",
        &[],
    );
    assert_out_of_order(
        "derived_after_the_type",
        "number derived",
        "g = 1",
        "derived number g",
    );
}

#[test]
fn a_url_or_a_local_after_the_type_is_one_error_when_the_name_follows_it() {
    assert_out_of_order(
        "url_after_the_type",
        "string url",
        "q = \"\"",
        "url mut string q",
    );
    assert_out_of_order(
        "local_after_the_type",
        "boolean local",
        "open = true",
        "local mut boolean open",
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
