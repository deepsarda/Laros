//! Correct code that looks most like a mistake of someone who knows another language: a record's value
//! beside `new Todo { … }`, `s is Circle` beside `s is Circle c`, a lambda beside `(number a) -> a * 2`,
//! comparisons beside type arguments, and `load()?` with a `:` further on beside `a ? b : c`. The rule that
//! finds the mistake must leave each of them alone: no error, and one node of the tree that holds all of it.
//!
//! What has no error besides, like a name on the line below a tested type, is tested beside its mistake.

mod comparisons;
mod lambdas;
mod question_marks_and_colons;
mod records;
mod signs_behind_a_name;
mod type_tests;
mod words_and_paths;

use crate::around::{assert_none, holds_whole};
use crate::{Entry, check};

/// Places where any value can stand.
const PLACES: [(Entry, &str); 21] = [
    (Entry::Body, "x = §\ny = 1\n"),
    (Entry::Body, "x = §; y = 1\n"),
    (Entry::Body, "x = § <!-- a -->\ny = 1\n"),
    (Entry::Body, "Todo t = §\nTodo u = a\n"),
    (Entry::Body, "a.b = §\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "x = (§)\ny = 1\n"),
    (Entry::Body, "f(§)\ny = 1\n"),
    (Entry::Body, "f(a, §, b)\n"),
    (Entry::Body, "f(a: §, b: 1)\n"),
    (Entry::Body, "x = [§, a]\n"),
    (Entry::Body, "x = { \"a\": §, \"b\": 1 }\n"),
    (Entry::Body, "x = R { a: §, b: 1 }\n"),
    (Entry::Body, "x = if (a) § else b\ny = 1\n"),
    (Entry::Body, "x = if (a) b else §\ny = 1\n"),
    (
        Entry::Body,
        "x = match (a) {\n  A => §\n  Todo t => b\n}\ny = 1\n",
    ),
    (Entry::Body, "l.map((number n) => §)\n"),
    (Entry::Body, "f(() => {\n  x = §\n})\n"),
    (Entry::Content, "<p>@{§}</p>\n<i>z</i>\n"),
    (Entry::Content, "<A b=@{§} c=\"d\">x</A>\n"),
    (
        Entry::File,
        "component C(Todo a) {\n  Todo t = §\n  <p>b</p>\n}\nrecord Below { string s }\n",
    ),
];

/// Asserts that each of `values` in the place of the `§` in each of `places` has no error, and is one
/// node of the tree, with nothing beside it that takes a part of it.
fn assert_correct(values: &[&str], places: &[(Entry, &str)]) {
    let mut wrong = Vec::new();
    for (entry, place) in places {
        for value in values {
            let input = place.replace('§', value);
            let read = check(*entry, &input);
            if !read.diags.is_empty() || !holds_whole(&read.root(), value) {
                wrong.push(format!("{input:?}\n  {:?}", read.diags));
            }
        }
    }
    assert_none(&wrong, places.len() * values.len());
}
