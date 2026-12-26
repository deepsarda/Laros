//! `if a in xs { … }` where another operator stands on a side of the `in`, or beside it: the parentheses that
//! lack are the one error, whatever stands there (Language specification → Statements → Statements of other
//! languages). The `in` itself is told once they're there.

use super::without_parentheses;
use crate::Entry;
use crate::around::{assert_none, differs};

/// Texts with `§` for the condition of an `if` or a `while` that lacks its parentheses.
const HEADERS: [(&str, &str); 3] = [
    ("if", "if § { g() }\ny = 2\n"),
    (
        "if",
        "if (z) { g() } else if § {\n  h()\n} else { k() }\ny = 2\n",
    ),
    ("while", "while § {\n  g()\n}\ny = 2\n"),
];

const CONDITIONS: [&str; 41] = [
    // A sum on a side of the `in`.
    "a + 1 in xs",
    "a - 1 in xs",
    "a * 2 in xs",
    "a / 2 in xs",
    "a % 2 in xs",
    "-a in xs",
    "a in xs + ys",
    "a in xs - ys",
    "a in xs * 2",
    "a in xs / 2",
    "a in xs % 2",
    "a not in xs - ys",
    // A field, a call or an item there.
    "a.b in c.xs",
    "a?.b in xs",
    "a in b?.xs",
    "a[0] in xs",
    "a in xs[0]",
    "a in f(b)?",
    "a in (xs)",
    // A test joined to the `in`.
    "a in xs && b",
    "a in xs || b",
    "b && a in xs",
    "b || a in xs",
    "a in xs or b",
    "a in xs and not b",
    "a in xs and b === c",
    "a in xs or b instanceof Todo",
    "!(a in xs)",
    "not (a in xs or b)",
    "not (a in xs) and b",
    // A test on a side of it, which Python chains or which leaves open what's meant.
    "a is Todo in xs",
    "a in xs is Todo",
    "a as Todo in xs",
    "a in xs as Todo",
    "a instanceof Todo in xs",
    "a in xs instanceof Todo",
    "a in xs in ys",
    "a == b in xs",
    "a in xs == b",
    "a in xs ?? ys",
    "a in xs and",
];

#[test]
fn a_condition_with_in_beside_another_operator_and_no_parentheses_is_one_error() {
    let mut wrong = Vec::new();
    for (word, text) in HEADERS {
        for condition in CONDITIONS {
            wrong.extend(differs((Entry::Body, text), condition, "(c)", |start| {
                without_parentheses(start, word, condition)
            }));
        }
    }
    assert_none(&wrong, HEADERS.len() * CONDITIONS.len());
}
