//! Python's `"a" if n == 1 else "b"`, with its condition between the two values. Laros has the
//! condition first, in parentheses: "`if (c) a else b`" (Language specification → Lexical structure
//! → Operators and punctuation). It's one error at the `if`, which writes the whole of it in Laros,
//! and what stands around it stays.

use laros_diagnostics::{NoteId, messages::S159};
use laros_syntax::SyntaxKind;

use crate::advice::{Slip, misleads};
use crate::around::assert_none;
use crate::{Diag, Entry, assert_parse, at, diag};

/// Texts with `§` for a value.
const PLACES: [(Entry, &str); 19] = [
    (Entry::Body, "x = §\ny = 2\n"),
    (Entry::Body, "string x = §\ny = 2\n"),
    (Entry::Body, "x += §\ny = 2\n"),
    (Entry::Body, "return §\n"),
    (Entry::Body, "if (d) { return § }\ny = 2\n"),
    (Entry::Body, "x = (§)\ny = 2\n"),
    (Entry::Body, "x = [§, 1]\ny = 2\n"),
    (Entry::Body, "x = { \"k\": § }\ny = 2\n"),
    (Entry::Body, "x = Todo { title: §, id: 1 }\ny = 2\n"),
    (Entry::Body, "f(§)\ny = 2\n"),
    (Entry::Body, "f(d, §, 1)\ny = 2\n"),
    (Entry::Body, "f(d, k: §)\ny = 2\n"),
    (Entry::Body, "f(() => §)\ny = 2\n"),
    (
        Entry::Body,
        "x = match (s) {\n  A => §\n  _ => 1\n}\ny = 2\n",
    ),
    (Entry::Content, "<p>@{§}</p>\n<i>z</i>\n"),
    (Entry::Content, "<p class=@{§}>x</p>\n<i>z</i>\n"),
    (
        Entry::File,
        "function string f(number n) { return § }\nrecord R { string s }\n",
    ),
    (
        Entry::File,
        "function string f(number n) {\n  return §\n}\nrecord R { string s }\n",
    ),
    (Entry::File, "string x = §\nrecord R { string s }\n"),
];

/// The first value, the condition and the second value as Python writes them, and the whole in
/// Laros.
#[rustfmt::skip]
const VALUES: [(&str, &str, &str, &str); 12] = [
    ("\"a\"", "n == 1", "\"b\"", "if (n == 1) \"a\" else \"b\""),
    ("a", "b", "c", "if (b) a else c"),
    ("1", "(b)", "2", "if (b) 1 else 2"),
    ("a", "(b || c) && d", "e", "if ((b || c) && d) a else e"),
    ("f(a)", "g(b, c)", "h()", "if (g(b, c)) f(a) else h()"),
    ("a.b", "!c", "null", "if (!c) a.b else null"),
    ("a + 1", "n > 1", "a - 1", "if (n > 1) a + 1 else a - 1"),
    ("[a, b]", "ok", "[]", "if (ok) [a, b] else []"),
    ("\" if \"", "a.has(\" else \")", "\"b\"", "if (a.has(\" else \")) \" if \" else \"b\""),
    ("a", "b is Admin", "c", "if (b is Admin) a else c"),
    ("f(id: 1)", "a[0] == 1", "g(id: 2)", "if (a[0] == 1) f(id: 1) else g(id: 2)"),
    ("<p>a</p>", "b", "<i>c</i>", "if (b) { <p>a</p> } else { <i>c</i> }"),
];

/// The error at the `if`, which starts at `start`. The specification has the code to write, and
/// leaves the rest of the error open.
fn no_such_if(start: usize, right: &str) -> Diag {
    diag(
        S159 {
            word: "a if b else c",
            fix: NoteId::WriteInstead.with([right]),
        },
        start..start + "if".len(),
        "if",
    )
}

#[test]
fn a_condition_between_its_values_is_one_error_that_writes_it_before_them() {
    let mut wrong = Vec::new();
    for place in PLACES {
        for (first, condition, second, right) in VALUES {
            let written = format!("{first} if {condition} else {second}");
            wrong.extend(misleads(place, Slip::whole(&written, right), |start| {
                no_such_if(start + first.len() + 1, right)
            }));
        }
    }
    assert_none(&wrong, PLACES.len() * VALUES.len());
}

#[test]
fn the_tree_of_conditions_between_their_values_keeps_what_stands_around_them() {
    let input = concat!(
        "function string f(number n) { return \"a\" if n == 1 else \"b\" }\n",
        "function void g(number n) {\n",
        "  save(1, \"a\" if n == 1 else \"b\", id: 2)\n",
        "  number m = 1 if (n > 1) else 2\n",
        "  h()\n",
        "}\n",
        "record R { string s }\n",
    );
    let text = "if (n == 1) \"a\" else \"b\"";
    let expected = [
        no_such_if(at(input, "if n == 1", 0).start, text),
        no_such_if(at(input, "if n == 1", 1).start, text),
        no_such_if(at(input, "if (n > 1)", 0).start, "if (n > 1) 1 else 2"),
    ];
    let checked = assert_parse(
        "conditions_between_their_values",
        Entry::File,
        input,
        &expected,
    );
    assert_eq!(checked.count(SyntaxKind::FUNCTION_DECL), 2);
    assert_eq!(checked.count(SyntaxKind::RECORD_DECL), 1);
}

/// An `if` at the start of a line is a statement of its own, whatever value stands above it, and
/// one after a value's operator is that value's right side.
#[test]
fn an_if_below_a_value_or_as_a_value_has_no_error() {
    let input = concat!(
        "x = a\n",
        "if (b) { g() } else { h() }\n",
        "x = \"a\"\n",
        "if (n == 1) {\n",
        "  g()\n",
        "}\n",
        "x = 1 + if (b) 1 else 2\n",
        "x = [if (b) 1 else 2, 3]\n",
    );
    let checked = assert_parse("ifs_below_a_value_and_as_one", Entry::Body, input, &[]);
    assert_eq!(checked.count(SyntaxKind::ASSIGN_STMT), 4);
}
