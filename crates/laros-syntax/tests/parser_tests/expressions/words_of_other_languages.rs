//! The words that are operators in another language, like `not`, `and` and `as`, as names: "None of the
//! words is a keyword, so a value or a function of yours may have the name" (Language specification →
//! Lexical structure → Keywords). As operators they're tested in
//! [`operators_of_other_languages_in_every_place`](super::operators_of_other_languages_in_every_place).

use crate::{Entry, assert_parse, check};

/// None is a keyword, so each is a value, a function, a parameter, a field and a named argument of
/// yours.
#[test]
fn the_same_words_are_names_of_your_own() {
    assert_parse(
        "words_of_other_languages_as_values",
        Entry::Body,
        concat!(
            "number new = as + or\n",
            "typeof(new)\n",
            "not = and\n",
            "not (a)\n",
            "x = f(instanceof, not)\n",
            "x = not - 1\n",
            "x = c.as.new\n",
            "f(not: 1, as: c)\n",
            "if (or && and) { new() }\n",
            "x = (number not) => not\n",
        ),
        &[],
    );
    assert_parse(
        "words_of_other_languages_as_declared_names",
        Entry::File,
        concat!(
            "record R { number new; string as; boolean not }\n",
            "function number or(number and, number typeof) {\n",
            "  return and + typeof\n",
            "}\n",
            "function void typeof() { }\n",
            "function boolean instanceof(R new) { return new.not }\n",
        ),
        &[],
    );
}

/// `||` is an operator of Laros, and Rust's `move` and the bars of its functions are no words of it.
#[test]
fn a_value_before_two_bars_is_the_left_side_of_an_or() {
    assert_parse(
        "values_before_two_bars",
        Entry::Body,
        "x = move || ready\nx = a\n  || b\nmove = move + 1\nmove(a)\n",
        &[],
    );
}

/// "A line break ends a statement" after a name, and no word here goes on from the line above
/// (Lexical structure → Statements and line breaks, rule 2).
#[test]
fn the_same_words_alone_on_a_line_take_nothing_from_the_next() {
    for word in [
        "new",
        "typeof",
        "not",
        "and",
        "or",
        "as",
        "instanceof",
        "in",
    ] {
        let input = format!("a\n{word}\nb\n");
        let checked = check(Entry::Body, &input);
        assert_eq!(checked.diags, [], "{input:?}");
        let lines: Vec<String> = checked
            .root()
            .children()
            .map(|statement| statement.text().to_string())
            .collect();
        assert_eq!(lines, ["a", word, "b"], "{input:?}");
    }
}

/// "None of the words is a keyword", so a line that ends or starts with one as a name is whole, and one
/// in a list or before a loop's `;` is a value.
#[test]
fn a_word_as_a_value_at_a_lines_end_or_start_is_no_error() {
    assert_parse(
        "words_as_values_beside_line_breaks",
        Entry::Body,
        concat!(
            "x = a\n",
            "and = b\n",
            "x = new\n",
            "Foo(1)\n",
            "x = not\n",
            "y = [not, new, and]\n",
            "for (T x of new; key x.id) { g(x) }\n",
        ),
        &[],
    );
}
