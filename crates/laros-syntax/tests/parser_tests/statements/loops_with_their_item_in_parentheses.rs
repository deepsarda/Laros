//! `for (todo) in todos { … }` has its parentheses around the item alone. It gets `for (Todo todo of
//! todos)`, as "one compile error, and what the statement holds adds none" (Language specification →
//! Statements → Statements of other languages), with `of` for its `in`, a type or a `const` before the
//! item, and `foreach` for its word too. The error is over the word and the header, and the loop is read
//! as one.

use laros_diagnostics::{NoteId, messages::S159};

use super::loops_of_other_languages::{LOOPS, no_loop_at_word};
use crate::around::{assert_none, differs};
use crate::{Entry, assert_parse, at, diag};

/// A header, and what Laros writes in its parentheses.
const HEADERS: [(&str, &str); 14] = [
    ("(todo) in todos", "Todo todo of todos"),
    ("(todo) of todos", "Todo todo of todos"),
    ("(Todo todo) in todos", "Todo todo of todos"),
    ("(Todo todo) of todos", "Todo todo of todos"),
    // A type that's written wins over the list's name.
    ("(Task todo) in todos", "Task todo of todos"),
    ("(const todo) of todos", "Todo todo of todos"),
    ("(let todo) in todos", "Todo todo of todos"),
    ("(name) in user.names", "string name of user.names"),
    (
        "(todo) in todos.filter(done)",
        "Todo todo of todos.filter(done)",
    ),
    ("(todo) in load(1)", "Todo todo of load(1)"),
    ("(todo) in todos[1:3]", "Todo todo of todos.skip(1).take(2)"),
    ("(i) in range(3)", "number i of List.range(0, 3)"),
    ("(i) in 0..3", "number i of List.range(0, 3)"),
    (
        "(i) in range(len(todos))",
        "number i of List.range(0, todos.length)",
    ),
];

#[test]
fn a_loop_with_its_item_alone_in_parentheses_is_one_error_over_its_header() {
    let mut wrong = Vec::new();
    for place in LOOPS {
        for (header, right) in HEADERS {
            let shown = format!("for {header}");
            let line = format!("for ({right})");
            wrong.extend(differs(place, header, &format!("({right})"), |start| {
                no_loop_at_word(start, "for", &shown, &line)
            }));
        }
    }
    assert_none(&wrong, LOOPS.len() * HEADERS.len());
}

/// "`foreach (…)`" gets the same loop, and the error is at its word. Python's slice, `todos[1:3]`, is
/// of no language with a `foreach`.
#[test]
fn a_foreach_with_its_item_alone_in_parentheses_is_one_error_at_its_word() {
    let headers = HEADERS.iter().filter(|(header, _)| !header.contains('['));
    let (mut wrong, mut all) = (Vec::new(), 0);
    for (entry, text) in LOOPS {
        let text = text.replace("for §", "§");
        for (header, right) in headers.clone() {
            all += 1;
            let written = format!("foreach {header}");
            let right = format!("for ({right})");
            wrong.extend(differs((entry, &text), &written, &right, |start| {
                diag(
                    S159 {
                        word: "foreach",
                        fix: NoteId::WriteInstead.with([format!("{right} {{ … }}")]),
                    },
                    start..start + "foreach".len(),
                    "foreach",
                )
            }));
        }
    }
    assert_none(&wrong, all);
}

/// What a loop shows needs a key, so the advice has one, in markup and in a component's code.
#[test]
fn a_loop_that_shows_markup_with_its_item_alone_in_parentheses_has_a_key_in_the_advice() {
    let headers = [
        ("(todo) in todos", "Todo todo of todos; key todo.id"),
        ("(todo) of todos", "Todo todo of todos; key todo.id"),
        ("(Todo todo) of todos", "Todo todo of todos; key todo.id"),
        ("(Todo todo) in todos", "Todo todo of todos; key todo.id"),
        ("(const todo) of todos", "Todo todo of todos; key todo.id"),
        ("(name) in names", "string name of names; key name"),
        ("(i) in range(3)", "number i of List.range(0, 3); key i"),
        (
            "(todo) in todos; key todo.name",
            "Todo todo of todos; key todo.name",
        ),
    ];
    let places = [
        (
            "@for",
            Entry::Content,
            "<ul>@for § { <li>a</li> }</ul>\n<b>c</b>\n",
        ),
        (
            "@for",
            Entry::File,
            "component A() {\n  <ul>\n    @for § {\n      <li>a</li>\n    }\n  </ul>\n}\nnumber n = 1\n",
        ),
        (
            "for",
            Entry::File,
            "component A() {\n  for § { <li>a</li> }\n  <b>c</b>\n}\nnumber n = 1\n",
        ),
    ];
    let mut wrong = Vec::new();
    for (word, entry, text) in places {
        for (header, right) in headers {
            let right = format!("({right})");
            wrong.extend(differs((entry, text), header, &right, |start| {
                let shown = format!("{word} {header}");
                no_loop_at_word(start, word, &shown, &format!("{word} {right}"))
            }));
        }
    }
    assert_none(&wrong, places.len() * headers.len());
}

#[test]
fn the_trees_of_loops_with_their_item_in_parentheses() {
    let input = concat!(
        "for (todo) in todos { g(todo) }\n",
        "for (Todo todo) of todos {\n  g(todo)\n}\n",
        "for (i) in range(3):\n",
        "    g(i)\n",
        "    h(i)\n",
        "foreach (todo) in todos { g(todo) }\n",
        "y = 2\n",
    );
    let over = |header: &str, right: &str| {
        let start = at(input, header, 0).start;
        no_loop_at_word(start, "for", &format!("for {header}"), right)
    };
    let checked = assert_parse(
        "loops_with_their_item_in_parentheses",
        Entry::Body,
        input,
        &[
            over("(todo) in todos", "for (Todo todo of todos)"),
            over("(Todo todo) of todos", "for (Todo todo of todos)"),
            over("(i) in range(3)", "for (number i of List.range(0, 3))"),
            diag(
                S159 {
                    word: "foreach",
                    fix: NoteId::WriteInstead.with(["for (Todo todo of todos) { … }"]),
                },
                at(input, "foreach", 0),
                "foreach",
            ),
        ],
    );
    assert_eq!(checked.root().children().count(), 5);
}
