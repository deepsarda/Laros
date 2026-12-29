//! `if a { … }` and `while a { … }`, as Go, Rust and Swift write them, and `match a { … }`: "the parentheses
//! are always needed. The whole header is marked, and the quick fix writes them" (Language specification →
//! Statements → Statements of other languages). Python's `if a:` is the same mistake, whose `:` stands for the
//! `{`. In `if (a || b) && c { … }` only a part has them, and "a second pair goes around the whole test".

use super::{partly_in_parentheses, without_parentheses};
use crate::around::{assert_none, differs};
use crate::{Entry, assert_errors, assert_parse, at};

/// The word whose header lacks its parentheses, and texts with `§` for that header.
const HEADERS: [(&str, Entry, &str); 10] = [
    ("if", Entry::Body, "if § { g() }\ny = 2\n"),
    (
        "if",
        Entry::Body,
        "if § {\n  g()\n  h()\n} else {\n  k()\n}\ny = 2\n",
    ),
    (
        "if",
        Entry::Body,
        "if (b) { g() } else if § { h() } else { k() }\ny = 2\n",
    ),
    ("if", Entry::Body, "x = if § { 1 } else { 2 }\ny = 2\n"),
    (
        "if",
        Entry::File,
        "component A() {\n  if § { <p>a</p> }\n  <p>b</p>\n}\nnumber n = 1\n",
    ),
    ("while", Entry::Body, "while § { g() }\ny = 2\n"),
    (
        "while",
        Entry::File,
        "function void f() {\n  while § {\n    g()\n  }\n  h()\n}\nnumber n = 1\n",
    ),
    ("match", Entry::Body, "match § { 1 => 2; _ => 3 }\ny = 2\n"),
    (
        "match",
        Entry::Body,
        "match § {\n  1 => g()\n  _ => { h() }\n}\ny = 2\n",
    ),
    (
        "match",
        Entry::Body,
        "x = match § {\n  1 => 2\n  _ => 3\n}\ny = 2\n",
    ),
];

const CONDITIONS: [&str; 12] = [
    "a",
    "a < 3",
    "a.b(1).c",
    "!a",
    "a && (b || c)",
    "a == \"x\"",
    "f(1)",
    "l[0] >= n - 1",
    // The words for operators are one more mistake, which shows once the parentheses are there.
    "a and b",
    "not a",
    "a or not b",
    "a and b == 1",
];

#[test]
fn a_header_without_its_parentheses_is_one_error_whose_quick_fix_writes_them() {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for condition in CONDITIONS {
            wrong.extend(differs((entry, text), condition, "(c)", |start| {
                without_parentheses(start, word, condition)
            }));
        }
    }
    assert_none(&wrong, HEADERS.len() * CONDITIONS.len());
}

/// Conditions that start with parentheses around a part of them.
const PARTS_IN_PARENTHESES: [&str; 21] = [
    "(a || b) && c",
    "(a) && b",
    "(n < 3) || ready",
    "(f(1)) && (g(2))",
    "(a) && (b || c) && !d",
    "(a + b) * 2 > c",
    "(a) == b",
    "(a).b",
    "(a) is Admin",
    "(a) and b",
    "(a) or b",
    "(a) and (b)",
    "(a || b) and not c",
    "(a and b) or c",
    "(a\n    || b) && c",
    "(a)\n    && b",
    "(a) >= b",
    "(a + 1) >= b",
    "(a) >= b && c",
    // Laros has none of these two, which shows once the parentheses are there.
    "(a) | b",
    "(a) & b",
];

#[test]
fn parentheses_around_a_part_of_a_condition_are_one_error_whose_quick_fix_writes_a_second_pair() {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for condition in PARTS_IN_PARENTHESES {
            wrong.extend(differs((entry, text), condition, "(c)", |start| {
                partly_in_parentheses(start, word, condition)
            }));
        }
    }
    assert_none(&wrong, HEADERS.len() * PARTS_IN_PARENTHESES.len());
}

/// In markup the word has its `@`, and the message too.
#[test]
fn a_condition_in_markup_partly_in_parentheses_is_told_the_same_with_its_at() {
    let texts = [
        ("@if", "<p>@if § { <b>x</b> }</p>\n<i>z</i>\n"),
        (
            "@if",
            "<p>@if § { <b>x</b> } else { <b>y</b> }</p>\n<i>z</i>\n",
        ),
        (
            "@match",
            "<p>@match § { 1 => <b>x</b>; _ => <b>y</b> }</p>\n<i>z</i>\n",
        ),
    ];
    let mut wrong = Vec::new();
    for (word, text) in texts {
        for condition in PARTS_IN_PARENTHESES {
            wrong.extend(differs((Entry::Content, text), condition, "(c)", |start| {
                partly_in_parentheses(start, word, condition)
            }));
        }
    }
    assert_none(&wrong, texts.len() * PARTS_IN_PARENTHESES.len());
}

/// A value may start with a sign or a bracket, so where an `else` follows, the condition ends at its
/// `)`.
#[test]
fn a_value_right_after_a_condition_is_no_part_of_it() {
    let input = concat!(
        "x = if (a) -1 else 1\n",
        "x = if (a) [1] else [2]\n",
        "x = if (a) (b) else c\n",
        "x = if (a) !b else c\n",
        "x = if (a) -b.c + 1 else -(d)\n",
        "x = if (a) <b>x</b> else <i>y</i>\n",
        "x = if ((a + 1) >= b) -1 else 1\n",
        "while (a >= b) { a += 1 }\n",
    );
    let checked = assert_parse("values_right_after_a_condition", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 8);
}

/// The lines indented further are the block, and Python's `else:` goes on with the `if`.
#[test]
fn a_condition_whose_block_is_indented_below_a_colon_is_one_error() {
    let input = concat!(
        "if a:\n",
        "  g()\n",
        "  h()\n",
        "if a < 3:\n",
        "  g()\n",
        "else:\n",
        "  h()\n",
        "while b:\n",
        "  g()\n",
        "k()\n",
    );
    let start = |text: &str| at(input, text, 0).start + text.find(' ').expect("a word") + 1;
    let checked = assert_errors(
        Entry::Body,
        input,
        &[
            without_parentheses(start("if a:"), "if", "a"),
            without_parentheses(start("if a < 3"), "if", "a < 3"),
            without_parentheses(start("while b"), "while", "b"),
        ],
    );
    assert_eq!(checked.root().children().count(), 4);
}

#[test]
fn the_trees_of_a_match_without_its_parentheses() {
    let input = "match a {\n  1 => g()\n  _ => h()\n}\nx = match a.b { _ => 1 }\nk()\n";
    let start = |text: &str| at(input, text, 0).start + "match ".len();
    let checked = assert_parse(
        "matches_without_their_parentheses",
        Entry::Body,
        input,
        &[
            without_parentheses(start("match a {"), "match", "a"),
            without_parentheses(start("match a.b"), "match", "a.b"),
        ],
    );
    assert_eq!(checked.root().children().count(), 3);
}
