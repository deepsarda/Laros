//! What a body of markup shows by a test, written as Laros writes it: the correct code that looks most
//! like a `return` that chooses, which is refused (Language specification → Declarations → Components,
//! pages and layouts, rule 8). It has no error, in a body, in markup and as the value that a function
//! returns.

use super::returns_in_a_body_of_markup::BODIES;
use crate::around::assert_none;
use crate::{Entry, assert_parse, check};

/// Tests as Laros writes them.
const TESTS: [&str; 22] = [
    "a",
    "!a",
    "a && b",
    "a || b",
    "!(a && b)",
    "!(a || b)",
    "a && !b",
    "n == 0",
    "n != 0",
    "n > 0",
    "!(n > 0)",
    "a == null",
    "a != null",
    "a is Circle",
    "!(a is Circle)",
    "a is Circle || a is Square",
    "a == null || a is Circle",
    "a is List<Todo>",
    "l.has(a)",
    "!l.has(a)",
    "l.has(a) && b",
    "s.includes(\"a and b or not c in d\")",
];

/// The forms of a choice, with `§` for its test. The words of other languages are only names of their own
/// or text in them.
const CHOICES: [&str; 5] = [
    "if (§) { <p>x</p> }",
    "if (§) { <p>x</p> } else { <b>y</b> }",
    "if (§) { <p>x</p> } else if (b) { <i>z</i> } else { <b>y</b> }",
    "if (§) {\n    <p>x</p>\n  } else {\n    <b>y</b>\n  }",
    "<div>@if (§) { <p>a and b, or not c in d? No: is d</p> } else { <b>y</b> }</div>",
];

#[test]
fn a_correct_choice_in_a_body_of_markup_has_no_error() {
    let mut wrong = Vec::new();
    for (_, file) in BODIES {
        for test in TESTS {
            for choice in CHOICES {
                let input = file.replace('§', &choice.replace('§', test));
                let found = check(Entry::File, &input).diags;
                if !found.is_empty() {
                    wrong.push(format!("{input:?}\n  {found:?}"));
                }
            }
        }
    }
    assert_none(&wrong, BODIES.len() * TESTS.len() * CHOICES.len());
}

/// "A function, a lambda and a handler inside the body have their `return` as anywhere."
#[test]
fn a_function_that_returns_a_correct_choice_has_no_error() {
    let files = [
        "function Markup f(boolean a) {\n  return §\n}\nnumber n = 1\n",
        "component Card(boolean a) {\n  Markup m = §\n  <div>@{m}</div>\n}\nnumber n = 1\n",
        "component Card(boolean a) {\n  <p>@{§}</p>\n}\nnumber n = 1\n",
    ];
    let mut wrong = Vec::new();
    for file in files {
        for test in TESTS {
            let input = file.replace('§', &format!("if ({test}) <p>x</p> else <b>y</b>"));
            let found = check(Entry::File, &input).diags;
            if !found.is_empty() {
                wrong.push(format!("{input:?}\n  {found:?}"));
            }
        }
    }
    assert_none(&wrong, files.len() * TESTS.len());
}

#[test]
fn the_tree_of_correct_choices() {
    assert_parse(
        "correct_choices_of_what_to_show",
        Entry::File,
        concat!(
            "component Card(Shape a, Set<Shape> l) {\n",
            "  if (a is Circle || a == null) { <p>x</p> }\n",
            "  <div>@if (!l.has(a)) { <p>y</p> } else { <b>z</b> }</div>\n",
            "}\n",
        ),
        &[],
    );
}
