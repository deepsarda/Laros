//! An `else if` without its `if`: `else (b) { … }`. `IfStmt = "if" "(" Expression ")" Block [ "else" ( IfStmt |
//! Block ) ]` (Language specification → Statements), so behind an `else` stands an `if` or a block.
//! Parentheses with a block behind them are a condition, and the block is its own. The correct ones that look
//! like it are in [`correct_elses_with_parentheses`](super::correct_elses_with_parentheses).

use laros_diagnostics::messages::S020;

use crate::around::{assert_none, differs};
use crate::{Entry, diag, place_behind};

/// Texts with `§` for what stands behind an `else`, in a statement, a value and markup.
const ELSES: [(Entry, &str); 11] = [
    (Entry::Body, "if (a) {\n  g()\n} else§ {\n  h()\n}\nz = 1\n"),
    (
        Entry::Body,
        "if (a)\n{\n  g()\n}\nelse§\n{\n  h()\n}\nz = 1\n",
    ),
    (
        Entry::Body,
        "if (a) { g() } else§ { h() } else if (c) { i() } else { j() }\nz = 1\n",
    ),
    (
        Entry::Body,
        "if (a) { g() } else if (c) { h() } else§ { i() }\nz = 1\n",
    ),
    (
        Entry::File,
        "component C() {\n  if (a) { <p>x</p> } else§ { <p>y</p> }\n  <b>c</b>\n}\nrecord R { string s }\n",
    ),
    (
        Entry::Body,
        "x = if (a) { 1 } else§ { 2 } else { 3 }\nz = 1\n",
    ),
    (
        Entry::Body,
        "f(if (a) { 1 } else§ { 2 } else { 3 }, 4)\nz = 1\n",
    ),
    (
        Entry::Content,
        "<p title=@{if (a) { \"x\" } else§ { \"y\" } else { \"z\" }}>c</p>\n<b>c</b>\n",
    ),
    (
        Entry::Content,
        "@if (a) { <p>b</p> } else§ { <p>c</p> }\n<p>y</p>\n",
    ),
    (
        Entry::Content,
        "@if (a) {\n  <p>b</p>\n} else§ {\n  <p>c</p>\n} else {\n  <p>d</p>\n}\n<p>y</p>\n",
    ),
    (
        Entry::Content,
        "@if (a) { <p>b</p> } else if (d) { <p>d</p> } else§ { <p>c</p> }\n<p>y</p>\n",
    ),
];

#[test]
fn an_else_with_a_condition_and_a_block_lacks_its_if_and_the_block_is_an_else_ifs() {
    let conditions = [
        ("b", "b"),
        ("(b || c) && d", "(b || c) && d"),
        ("f({ a: 1 })", "f({ a: 1 })"),
        // Another language's operator is one more mistake, which shows once the `if` is there.
        ("b and c", "b && c"),
    ];
    let mut wrong = Vec::new();
    for text in ELSES {
        for (condition, in_laros) in conditions {
            let written = format!(" ({condition})");
            let right = format!(" if ({in_laros})");
            wrong.extend(differs(text, &written, &right, |start| {
                let missing = S020::Word {
                    word: "if",
                    place: place_behind("else", "else".len()),
                };
                diag(missing, start..start, "").safe(" if")
            }));
        }
    }
    assert_none(&wrong, ELSES.len() * conditions.len());
}
