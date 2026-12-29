//! The names of design tokens and of their groups are names like any other, so they start with a letter and
//! aren't words that Laros uses itself (Language specification → Lexical structure → Names). A scale of
//! Tailwind has names like `50` and `2xl`, and each is one error at the name, on a line of its own too.

use laros_diagnostics::{
    NoteId,
    messages::{S013, S020, S065, S095},
};

use crate::{Diag, Entry, assert_errors, assert_parse, at, behind, diag, place_behind};

/// The error at `name`, which starts with a digit. It has no quick fix.
fn starts_with_a_digit(input: &str, name: &str) -> Diag {
    let message = S013::StartsWithADigit {
        found: name,
        example: "item2",
    };
    diag(message, at(input, name, 0), name)
}

/// The error at `word`, which Laros uses itself.
fn is_a_word_of_laros(input: &str, word: &str) -> Diag {
    diag(S095 { name: word }, at(input, word, 0), word)
}

#[test]
fn the_tree_of_tokens_whose_names_start_with_a_digit() {
    let input = concat!(
        "tokens {\n",
        "  gray {\n",
        "    50: \"#fafafa\"\n",
        "    2xl: 1.5rem\n",
        "  }\n",
        "}\n",
    );
    assert_parse(
        "tokens_whose_names_start_with_a_digit",
        Entry::File,
        input,
        &["50", "2xl"].map(|name| starts_with_a_digit(input, name)),
    );
}

/// The value in front of it ends at the `,`, so no quick fix writes both into one text.
#[test]
fn a_name_that_starts_with_a_digit_behind_a_comma_is_one_error_there() {
    let input = "tokens { size { sm: 4px, 2xl: 8px } }\n";
    assert_errors(Entry::File, input, &[starts_with_a_digit(input, "2xl")]);
}

#[test]
fn a_name_that_starts_with_a_digit_behind_a_value_shows_that_a_comma_is_missing() {
    let input = "tokens { size { sm: 4px 2xl: 8px } }\n";
    let end = behind(input, "4px", 0);
    let place = place_behind(input, end.start);
    let comma = diag(S020::CommaOrNewLine { place }, end, "").safe(",");
    assert_errors(Entry::File, input, &[comma]);
}

#[test]
fn a_name_that_starts_with_a_digit_is_no_value_of_the_token_above() {
    let input = "tokens {\n  size {\n    sm:\n    2xl: 8px\n  }\n}\n";
    let message = S065::Value {
        sign: ":",
        what: NoteId::MissingValue,
    };
    let no_value = diag(message, behind(input, "sm:", 0), "");
    assert_errors(Entry::File, input, &[no_value]);
}

#[test]
fn a_group_whose_name_starts_with_a_digit_is_one_error() {
    let input = "tokens {\n  50 {\n    a: 1px\n  }\n  size {\n    b: 2px\n  }\n}\n";
    assert_errors(Entry::File, input, &[starts_with_a_digit(input, "50")]);
}

#[test]
fn a_word_of_laros_as_the_name_of_a_group_or_a_token_is_one_error() {
    let input = concat!(
        "tokens {\n",
        "  switch {\n",
        "    track: 1px\n",
        "  }\n",
        "  motion {\n",
        "    in: 1px\n",
        "    if: 3px\n",
        "  }\n",
        "}\n",
    );
    let expected = ["switch", "if"].map(|word| is_a_word_of_laros(input, word));
    assert_errors(Entry::File, input, &expected);
}
