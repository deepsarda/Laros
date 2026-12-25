//! `if a in xs { … }` where another operator stands on a side of the `in`, or beside it. Python's `in`
//! binds as what compares does: tighter than `not`, `and` and `or`, and looser than arithmetic. So a
//! sum on a side of it is all of that side, and in the advice, `if (xs.has(a)) { … }` (Language
//! specification → Statements → Statements of other languages), a list that's one stands in
//! parentheses.

use laros_diagnostics::{NoteId, messages::S020};

use crate::around::{assert_none, differs};
use crate::{Entry, diag};

/// The word whose header lacks its parentheses, and texts with `§` for that header.
const HEADERS: [(&str, Entry, &str); 4] = [
    ("if", Entry::Body, "if § { g() }\ny = 2\n"),
    (
        "if",
        Entry::Body,
        "if (z) { g() } else if § {\n  h()\n} else { k() }\ny = 2\n",
    ),
    (
        "if",
        Entry::File,
        "component A() {\n  if § { <p>a</p> }\n  <p>b</p>\n}\nnumber n = 1\n",
    ),
    ("while", Entry::Body, "while § {\n  g()\n}\ny = 2\n"),
];

/// Asserts that `condition` is one error over it, whose advice writes `laros`, and in a text `in_a_text`.
#[track_caller]
fn assert_written(rows: &[(&str, &str, &str)]) {
    let mut wrong = Vec::new();
    for (word, entry, text) in HEADERS {
        for (condition, laros, in_a_text) in rows {
            let first = condition
                .split(|c: char| !c.is_ascii_alphanumeric())
                .next()
                .filter(|first| !first.is_empty())
                .unwrap_or(&condition[..1]);
            let or_in_a_text = if in_a_text.is_empty() {
                String::new()
            } else {
                format!(" In a text, write {in_a_text}.")
            };
            wrong.extend(differs((entry, text), condition, "(c)", |start| {
                diag(
                    S020 {
                        expected: NoteId::Quoted.with(["("]),
                        found: NoteId::Quoted.with([first]),
                        fix: format!("Write `{word} ({laros}) {{ … }}` instead.{or_in_a_text}"),
                    },
                    start..start + condition.len(),
                    condition,
                )
            }));
        }
    }
    assert_none(&wrong, HEADERS.len() * rows.len());
}

#[test]
fn a_sum_on_a_side_of_an_in_is_all_of_that_side() {
    assert_written(&[
        ("a + 1 in xs", "xs.has(a + 1)", "xs.includes(a + 1)"),
        ("a - 1 in xs", "xs.has(a - 1)", "xs.includes(a - 1)"),
        ("a * 2 in xs", "xs.has(a * 2)", "xs.includes(a * 2)"),
        ("a / 2 in xs", "xs.has(a / 2)", "xs.includes(a / 2)"),
        ("a % 2 in xs", "xs.has(a % 2)", "xs.includes(a % 2)"),
        ("-a in xs", "xs.has(-a)", "xs.includes(-a)"),
        ("a in xs + ys", "(xs + ys).has(a)", "(xs + ys).includes(a)"),
        ("a in xs - ys", "(xs - ys).has(a)", "(xs - ys).includes(a)"),
        ("a in xs * 2", "(xs * 2).has(a)", "(xs * 2).includes(a)"),
        ("a in xs / 2", "(xs / 2).has(a)", "(xs / 2).includes(a)"),
        ("a in xs % 2", "(xs % 2).has(a)", "(xs % 2).includes(a)"),
        (
            "a not in xs - ys",
            "!(xs - ys).has(a)",
            "!(xs - ys).includes(a)",
        ),
    ]);
}

#[test]
fn a_field_a_call_or_an_item_on_a_side_of_an_in_stays_as_it_is() {
    assert_written(&[
        ("a.b in c.xs", "c.xs.has(a.b)", "c.xs.includes(a.b)"),
        ("a?.b in xs", "xs.has(a?.b)", "xs.includes(a?.b)"),
        ("a in b?.xs", "b?.xs.has(a)", "b?.xs.includes(a)"),
        ("a[0] in xs", "xs.has(a[0])", "xs.includes(a[0])"),
        ("a in xs[0]", "xs[0].has(a)", "xs[0].includes(a)"),
        ("a in f(b)?", "f(b)?.has(a)", "f(b)?.includes(a)"),
        ("a in (xs)", "(xs).has(a)", "(xs).includes(a)"),
    ]);
}

#[test]
fn a_test_joined_to_an_in_is_written_with_laros_operators() {
    assert_written(&[
        ("a in xs && b", "xs.has(a) && b", "xs.includes(a)"),
        ("a in xs || b", "xs.has(a) || b", "xs.includes(a)"),
        ("b && a in xs", "b && xs.has(a)", "xs.includes(a)"),
        ("b || a in xs", "b || xs.has(a)", "xs.includes(a)"),
        ("a in xs or b", "xs.has(a) || b", "xs.includes(a)"),
        ("a in xs and not b", "xs.has(a) && !b", "xs.includes(a)"),
        (
            "a in xs and b === c",
            "xs.has(a) && b == c",
            "xs.includes(a)",
        ),
        (
            "a in xs or b instanceof Todo",
            "xs.has(a) || b is Todo",
            "xs.includes(a)",
        ),
        ("!(a in xs)", "!xs.has(a)", "!xs.includes(a)"),
        ("not (a in xs or b)", "!(xs.has(a) || b)", "xs.includes(a)"),
        ("not (a in xs) and b", "!xs.has(a) && b", "!xs.includes(a)"),
    ]);
}

/// Laros reads `a in xs == b` some other way than Python, which chains the two, and an `as` or an
/// `instanceof` in a side leaves open what's meant. So the advice shows the form alone.
#[test]
fn a_test_on_a_side_of_an_in_is_shown_the_form_alone() {
    assert_written(&[
        ("a is Todo in xs", "…", ""),
        ("a in xs is Todo", "…", ""),
        ("a as Todo in xs", "…", ""),
        ("a in xs as Todo", "…", ""),
        ("a instanceof Todo in xs", "…", ""),
        ("a in xs instanceof Todo", "…", ""),
        ("a in xs in ys", "…", ""),
        ("a == b in xs", "…", ""),
        ("a in xs == b", "…", ""),
        ("a in xs ?? ys", "…", ""),
        ("a in xs and", "…", ""),
    ]);
}
