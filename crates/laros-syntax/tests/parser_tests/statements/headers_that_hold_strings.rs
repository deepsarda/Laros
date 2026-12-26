//! The header of a condition as another language writes it, over a value with a string or an element in
//! it: `if text.split(";").has(a) { … }`. A `;`, a `)`, a `{` or an ` in ` that's text there is no part of the
//! header, so each is one error (Language specification → Statements → Statements of other languages). The
//! same headers in markup are in `markup/headers_that_hold_strings.rs`.

use laros_diagnostics::words::Place;

use super::{partly_in_parentheses, without_parentheses};
use crate::around::{assert_none, differs};
use crate::{Diag, Entry, check, of_word};

/// Strings that hold what a header is told by: its brackets, its separators, its words, a hole.
#[rustfmt::skip]
pub(crate) const STRINGS: [&str; 17] = [
    "\";\"", "\")\"", "\"(\"", "\"{\"", "\"}\"", "\"$\"", "\"->\"", "\" of \"", "\" in \"", "\"@\"",
    "\"a @{b} c\"", "\"@{f(\")\")}\"", "\":\"", "\" as \"", "\" and \"", "\"..\"", "\") {\"",
];

/// Elements that hold it in their text, their attributes or their holes.
#[rustfmt::skip]
pub(crate) const ELEMENTS: [&str; 7] = [
    "<p>;</p>", "<p>it isn't ) \\{</p>", "<p>a of b in c as d</p>", "<p>'x' or 'y' === 0..3</p>",
    "<p title=\"; ) {\">$a -> b: c</p>", "<A b=@{f(\") {;\")}/>", "<p>@{\" of ) {\"}</p>",
];

pub(crate) fn strings_and_elements() -> impl Iterator<Item = &'static str> {
    STRINGS.into_iter().chain(ELEMENTS)
}

/// A condition with `X` for a string, and what it is in Laros.
pub(crate) const CONDITIONS: [(&str, &str); 6] = [
    ("text.includes(X)", "text.includes(X)"),
    ("!text.includes(X)", "!text.includes(X)"),
    ("text == X", "text == X"),
    ("not text.includes(X)", "!text.includes(X)"),
    ("a and text.includes(X)", "a && text.includes(X)"),
    (
        "text.split(X).length > 1 or text == X",
        "text.split(X).length > 1 || text == X",
    ),
];

/// Conditions with parentheses around their first part alone.
pub(crate) const PARTS: [&str; 4] = [
    "(a or b) and text.includes(X)",
    "(text.includes(X)) && b",
    "(text == X) or text.includes(X)",
    "(text.split(X)).length > 1",
];

/// The words of a condition, and texts with `§` for what stands between one and its block.
const HEADERS: [(&str, Entry, &str); 5] = [
    ("if", Entry::Body, "if § { g() }\ny = 2\n"),
    (
        "if",
        Entry::Body,
        "if (c) { g() } else if § { h() } else { k() }\ny = 2\n",
    ),
    ("if", Entry::Body, "x = if § { 1 } else { 2 }\ny = 2\n"),
    ("while", Entry::Body, "while § { g() }\ny = 2\n"),
    (
        "while",
        Entry::File,
        "function void f() {\n  while § {\n    g()\n  }\n  h()\n}\nnumber n = 1\n",
    ),
];

#[test]
fn a_condition_with_a_string_and_no_parentheses_is_one_error_over_it() {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for (written, _) in CONDITIONS {
            for held in strings_and_elements() {
                let written = written.replace('X', held);
                wrong.extend(differs((entry, text), &written, "(c)", |start| {
                    without_parentheses(start, word, &written)
                }));
            }
        }
    }
    assert_none(
        &wrong,
        HEADERS.len() * CONDITIONS.len() * strings_and_elements().count(),
    );
}

#[test]
fn a_condition_with_a_string_and_only_a_part_in_parentheses_is_one_error_over_it() {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for written in PARTS {
            for held in strings_and_elements() {
                let written = written.replace('X', held);
                wrong.extend(differs((entry, text), &written, "(c)", |start| {
                    partly_in_parentheses(start, word, &written)
                }));
            }
        }
    }
    assert_none(
        &wrong,
        HEADERS.len() * PARTS.len() * strings_and_elements().count(),
    );
}

/// An `elif` is told at its word, also where a part or none of its condition has parentheses. Python's `in` is
/// a condition too.
#[test]
fn an_elif_with_a_string_is_one_error_at_its_word() {
    let chains = [
        "if (c) { g() } § { h() }\ny = 2\n",
        "if (c) {\n  g()\n} § {\n  h()\n} else {\n  k()\n}\ny = 2\n",
    ];
    let whole = CONDITIONS.map(|(written, _)| written);
    let conditions = whole.iter().chain(&PARTS).chain(&WITH_IN);
    let mut wrong = Vec::new();
    for text in chains {
        for written in conditions.clone() {
            for held in strings_and_elements() {
                let written = format!("elif {}", written.replace('X', held));
                let place = (Entry::Body, text);
                wrong.extend(differs(place, &written, "else if (c)", |start| {
                    of_word("elif", Place::Statement, start..start + "elif".len())
                }));
            }
        }
    }
    assert_none(
        &wrong,
        chains.len() * conditions.count() * strings_and_elements().count(),
    );
}

/// Tests with Python's `in`.
const WITH_IN: [&str; 4] = [
    "name in text.split(X)",
    "name not in text.split(X)",
    "a and name in text.split(X)",
    "name in [X, \"c\"]",
];

#[test]
fn a_test_with_in_and_a_string_is_one_error_over_it() {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for written in WITH_IN {
            for held in strings_and_elements() {
                let written = written.replace('X', held);
                wrong.extend(differs((entry, text), &written, "(c)", |start| {
                    without_parentheses(start, word, &written)
                }));
            }
        }
    }
    assert_none(
        &wrong,
        HEADERS.len() * WITH_IN.len() * strings_and_elements().count(),
    );
}

/// Python's block is indented below a `:`, and the one in a string starts none.
#[test]
fn a_header_with_a_string_above_an_indented_block_is_one_error() {
    let mut wrong = Vec::new();
    let below = ":\n  g(1)\n  h()\ny = 2\n";
    for held in strings_and_elements() {
        let whole = without_parentheses as fn(usize, &str, &str) -> Diag;
        for (word, condition, error) in [
            ("if", "text.includes(X)", whole),
            ("while", "not text.includes(X)", whole),
            ("if", "(a or b) and text.includes(X)", partly_in_parentheses),
        ] {
            let condition = condition.replace('X', held);
            let input = format!("{word} {condition}{below}");
            let mut expected = error(word.len() + 1, word, &condition);
            if condition.starts_with('(') {
                expected.safe = None; // no `{` follows, which the second pair would stand before
            }
            let found = check(Entry::Body, &input).diags;
            if found != [expected] {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, 3 * strings_and_elements().count());
}
