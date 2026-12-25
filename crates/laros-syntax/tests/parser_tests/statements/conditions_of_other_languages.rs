//! `if a { … }` and `while a { … }`, as Go, Rust and Swift write them, get `if (a) { … }` and `while
//! (a) { … }` (Language specification → Statements → Statements of other languages), and `match a {
//! … }` the same. The missing `(` is the one error, at the condition's first word, and the advice is
//! the person's own condition in parentheses. Python's `if a:` is the same mistake, whose `:` stands
//! for the `{`. In `if (a || b) && c { … }` only a part has them, and "the parentheses go around the
//! whole condition".

use laros_diagnostics::{NoteId, messages::S020};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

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

/// A condition, and its first word.
const CONDITIONS: [(&str, &str); 8] = [
    ("a", "a"),
    ("a < 3", "a"),
    ("a.b(1).c", "a"),
    ("!a", "!"),
    ("a && (b || c)", "a"),
    ("a == \"x\"", "a"),
    ("f(1)", "f"),
    ("l[0] >= n - 1", "l"),
];

/// The error over `written`, which starts at `start` with the word `first`, and is `condition` in Laros.
fn no_paren(start: usize, word: &str, written: &str, first: &str, condition: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with(["("]),
            found: NoteId::Quoted.with([first]),
            fix: NoteId::WriteInstead.with([format!("{word} ({condition}) {{ … }}")]),
        },
        start..start + written.len(),
        written,
    )
}

#[test]
fn a_header_without_its_parentheses_is_one_error_that_writes_it_in_them() {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for (condition, first) in CONDITIONS {
            let right = format!("({condition})");
            wrong.extend(differs((entry, text), condition, &right, |start| {
                no_paren(start, word, condition, first, condition)
            }));
        }
    }
    assert_none(&wrong, HEADERS.len() * CONDITIONS.len());
}

/// "What the advice already writes is no error of its own": `&&`, `||` and `!` for the words.
#[test]
fn a_condition_with_the_words_for_operators_is_one_error_that_writes_the_operators() {
    let mut wrong = Vec::new();
    let rows = [
        ("a and b", "a && b", "a"),
        ("not a", "!a", "not"),
        ("a or not b", "a || !b", "a"),
        ("a and b == 1", "a && b == 1", "a"),
    ];
    for (word, entry, text) in HEADERS {
        for (written, condition, first) in rows {
            let right = format!("({condition})");
            wrong.extend(differs((entry, text), written, &right, |start| {
                no_paren(start, word, written, first, condition)
            }));
        }
    }
    assert_none(&wrong, HEADERS.len() * rows.len());
}

/// A condition that starts with parentheses around a part of it, that condition on one line, and
/// what stands after the part.
const PARTS_IN_PARENTHESES: [(&str, &str, &str); 17] = [
    ("(a || b) && c", "(a || b) && c", "&&"),
    ("(a) && b", "(a) && b", "&&"),
    ("(n < 3) || ready", "(n < 3) || ready", "||"),
    ("(f(1)) && (g(2))", "(f(1)) && (g(2))", "&&"),
    ("(a) && (b || c) && !d", "(a) && (b || c) && !d", "&&"),
    ("(a + b) * 2 > c", "(a + b) * 2 > c", "*"),
    ("(a) - 1 > b", "(a) - 1 > b", "-"),
    ("(a) == b", "(a) == b", "=="),
    ("(a).b", "(a).b", "."),
    ("(a) is Admin", "(a) is Admin", "is"),
    // The advice writes the operators of Laros, so the words are no errors of their own.
    ("(a) and b", "(a) && b", "and"),
    ("(a) or b", "(a) || b", "or"),
    ("(a) and (b)", "(a) && (b)", "and"),
    ("(a || b) and not c", "(a || b) && !c", "and"),
    ("(a and b) or c", "(a && b) || c", "or"),
    // An advice is one line, however many the condition is on.
    ("(a\n    || b) && c", "(a || b) && c", "&&"),
    ("(a)\n    && b", "(a) && b", "&&"),
];

/// The error at `next`, which stands at `start`, right after a part of the condition of `word`.
fn only_a_part(start: usize, word: &str, condition: &str, next: &str) -> Diag {
    diag(
        S020 {
            expected: NoteId::Quoted.with(["{"]),
            found: NoteId::Quoted.with([next]),
            fix: NoteId::WriteInstead.with([format!("{word} ({condition}) {{ … }}")]),
        },
        start..start + next.len(),
        next,
    )
}

/// Where what follows the parentheses of `written` starts.
fn after_the_part(written: &str, next: &str) -> usize {
    let mut depths = written.char_indices().scan(0, |depth, (at, c)| {
        *depth += i32::from(c == '(') - i32::from(c == ')');
        Some((at, *depth))
    });
    let (close, _) = depths.find(|&(_, depth)| depth == 0).expect("a `)`");
    close + written[close..].find(next).expect("what follows")
}

#[test]
fn parentheses_around_a_part_of_a_condition_are_one_error_that_writes_them_around_it_all() {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for (written, condition, next) in PARTS_IN_PARENTHESES {
            let right = format!("({condition})");
            wrong.extend(differs((entry, text), written, &right, |start| {
                only_a_part(start + after_the_part(written, next), word, condition, next)
            }));
        }
    }
    assert_none(&wrong, HEADERS.len() * PARTS_IN_PARENTHESES.len());
}

/// Go's `for` with a condition alone is a `while`.
#[test]
fn a_for_with_a_condition_partly_in_parentheses_is_told_the_while() {
    let mut wrong = Vec::new();
    let texts = [
        "§\ny = 2\n",
        "if (z) { § }\ny = 2\n",
        "function void f() {\n  §\n  h()\n}\n",
    ];
    let conditions = ["(n < 3) || ready", "(a || b) && c"];
    for text in texts {
        for condition in conditions {
            let next = &condition[condition.find(") ").expect("a `)`") + 2..][..2];
            let written = format!("for {condition} {{ g() }}");
            let right = format!("while ({condition}) {{ g() }}");
            wrong.extend(differs((Entry::Body, text), &written, &right, |start| {
                let start = start + "for ".len() + after_the_part(condition, next);
                only_a_part(start, "while", condition, next)
            }));
        }
    }
    assert_none(&wrong, texts.len() * conditions.len());
}

/// In markup the word has its `@`, and the advice too.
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
        for (written, condition, next) in PARTS_IN_PARENTHESES {
            let right = format!("({condition})");
            wrong.extend(differs((Entry::Content, text), written, &right, |start| {
                only_a_part(start + after_the_part(written, next), word, condition, next)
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
    );
    let checked = assert_parse("values_right_after_a_condition", Entry::Body, input, &[]);
    assert_eq!(checked.root().children().count(), 5);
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
    let checked = assert_parse(
        "conditions_whose_block_is_indented_below_a_colon",
        Entry::Body,
        input,
        &[
            no_paren(start("if a:"), "if", "a", "a", "a"),
            no_paren(start("if a < 3"), "if", "a < 3", "a", "a < 3"),
            no_paren(start("while b"), "while", "b", "b", "b"),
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
            no_paren(start("match a {"), "match", "a", "a", "a"),
            no_paren(start("match a.b"), "match", "a.b", "a", "a.b"),
        ],
    );
    assert_eq!(checked.root().children().count(), 3);
}
