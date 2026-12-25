//! What the error of a header that counts, `for (let i = 0; i < 3; i++)`, says to write: a list of its
//! numbers for a step of one, "turned round" where it goes down, and for any other "the counter
//! above, and a `while`". A `while` can't show markup, so there "make a list of the numbers first"
//! (Language specification → Statements → Statements of other languages). That each loop goes over
//! the numbers of the one that's written is what `loops_that_count.rs` tests.

use laros_diagnostics::{Arg, NoteId, messages::S159};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, diag};

/// The error over a loop of `word` up to the `)` of its `header`, which starts at `start`. Its `fix` writes
/// the loop of Laros.
fn counts(start: usize, word: &str, header: &str, fix: impl Into<Arg>) -> Diag {
    let written = format!("{word} ({header})");
    let start = start - word.len() - " (".len();
    diag(
        S159 {
            word: format!("{word} (…; …; …)"),
            fix,
        },
        start..start + written.len(),
        &written,
    )
}

/// Counts by one, up and down, and the list of each. `>` leaves its end out, and `>=` doesn't.
#[rustfmt::skip]
const BY_ONE: [(&str, &str); 14] = [
    ("let i = 0; i < 3; i++", "List.range(0, 3)"),
    ("let i = 0; i <= 3; i++", "List.range(0, 4)"),
    ("let i = 1; i <= n; i++", "List.range(1, n + 1)"),
    ("let i = 0; i < todos.length; ++i", "List.range(0, todos.length)"),
    ("let i = 10; i > 0; i--", "List.range(1, 11).reversed()"),
    ("let i = 10; i >= 0; i--", "List.range(0, 11).reversed()"),
    ("let i = 10; i >= 1; --i", "List.range(1, 11).reversed()"),
    ("int i = 3; i > -2; i -= 1", "List.range(-1, 4).reversed()"),
    ("let i = n; i > 0; i--", "List.range(1, n + 1).reversed()"),
    ("let i = n - 1; i >= 0; i--", "List.range(0, n).reversed()"),
    ("let i = todos.length - 1; i >= 0; i--", "List.range(0, todos.length).reversed()"),
    ("let i = todos.length; i > 0; i--", "List.range(1, todos.length + 1).reversed()"),
    // None of these has a round, and neither has the list.
    ("let i = 0; i > 5; i--", "List.range(6, 1).reversed()"),
    ("let i = 5; i < 0; i++", "List.range(5, 0)"),
];

#[test]
fn a_count_by_one_is_one_error_that_writes_a_list_of_its_numbers() {
    let places = [
        (Entry::Body, "for", "for (§) { g(1) }\ny = 2\n", ""),
        (
            Entry::Body,
            "for",
            "if (a) {\n  for (§) {\n    g(1)\n  }\n}\ny = 2\n",
            "",
        ),
        (
            Entry::Content,
            "@for",
            "<ul>@for (§) { <li>a</li> }</ul>\n<b>c</b>\n",
            "; key i",
        ),
        (
            Entry::File,
            "for",
            "component A() {\n  for (§) { <li>a</li> }\n  <b>c</b>\n}\nnumber n = 1\n",
            "; key i",
        ),
    ];
    let mut wrong = Vec::new();
    for (entry, word, text, key) in places {
        for (header, list) in BY_ONE {
            let right = format!("number i of {list}{key}");
            let fix = NoteId::WriteInstead.with([format!("{word} ({right}) {{ … }}")]);
            wrong.extend(differs((entry, text), header, &right, |start| {
                counts(start, word, header, fix.clone())
            }));
        }
    }
    assert_none(&wrong, places.len() * BY_ONE.len());
}

/// "Where the loop shows markup, which a `while` can't, make a list of the numbers first".
#[test]
fn a_count_by_another_step_that_shows_markup_is_one_error_that_asks_for_a_list() {
    let headers = [
        "let i = 0; i < 10; i += 2",
        "let i = 10; i > 0; i -= 2",
        "let i = 0; i < n; i = i + 3",
    ];
    let mut wrong = Vec::new();
    for (word, entry, text) in IN_MARKUP {
        let fix = NoteId::MakeAListOfNumbers
            .with([format!("{word} (number i of numbers; key i) {{ … }}")]);
        for header in headers {
            wrong.extend(differs(
                (entry, text),
                header,
                "number i of numbers; key i",
                |start| counts(start, word, header, fix.clone()),
            ));
        }
    }
    assert_none(&wrong, IN_MARKUP.len() * headers.len());
}

/// Loops that show markup, with `§` for the header.
const IN_MARKUP: [(&str, Entry, &str); 3] = [
    (
        "@for",
        Entry::Content,
        "<ul>@for (§) { <li>a</li> }</ul>\n<b>c</b>\n",
    ),
    (
        "@for",
        Entry::File,
        "component A() {\n  <ul>\n    @for (§) {\n      <li>a</li>\n    }\n  </ul>\n}\nnumber n = 1\n",
    ),
    (
        "for",
        Entry::File,
        "component A() {\n  for (§) { <li>a</li> }\n  <b>c</b>\n}\nnumber n = 1\n",
    ),
];

/// "With no condition it's `while (true) { … }`", and where it shows markup "it gets the advice for
/// `@while` there".
#[test]
fn a_loop_with_an_empty_header_is_one_error_that_writes_one_with_no_end() {
    let mut wrong = Vec::new();
    let code = [
        "for (§) { g() }\ny = 2\n",
        "if (a) {\n  for (§) {\n    g()\n  }\n}\ny = 2\n",
    ];
    let headers = [";;", "; ;"];
    for header in headers {
        for text in code {
            wrong.extend(differs(
                (Entry::Body, text),
                header,
                "Todo todo of todos",
                |start| {
                    counts(
                        start,
                        "for",
                        header,
                        NoteId::WriteInstead.with(["while (true) { … }"]),
                    )
                },
            ));
        }
        for (word, entry, text) in IN_MARKUP {
            let right = "Todo todo of todos; key todo.id";
            let fix = NoteId::WriteInstead.with([format!("{word} ({right}) {{ … }}")]);
            wrong.extend(differs((entry, text), header, right, |start| {
                counts(start, word, header, fix.clone())
            }));
        }
    }
    assert_none(&wrong, headers.len() * (code.len() + IN_MARKUP.len()));
}

/// "Any other count": three parts to write, each where it goes.
#[test]
fn a_count_by_another_step_is_one_error_that_writes_a_while() {
    let headers = [
        (
            "let i = 0; i < 10; i += 2",
            ["mut number i = 0", "while (i < 10) { … }", "i += 2"],
        ),
        (
            "let i = 10; i > 0; i -= 3",
            ["mut number i = 10", "while (i > 0) { … }", "i -= 3"],
        ),
        (
            "let i = 1; i < n; i *= 2",
            ["mut number i = 1", "while (i < n) { … }", "i *= 2"],
        ),
    ];
    let places = [
        "for (§) { g(1) }\ny = 2\n",
        "for (§) {\n  if (a) { continue }\n  g(1)\n}\ny = 2\n",
        "f(() => {\n  for (§) { g(1) }\n  h()\n})\ny = 2\n",
    ];
    let mut wrong = Vec::new();
    for text in places {
        for (header, [counter, line, step]) in headers {
            let fix = NoteId::CountAboveAndStepInTheBlock.with([
                Arg::from(counter),
                Arg::from(line),
                Arg::from(step),
            ]);
            wrong.extend(differs(
                (Entry::Body, text),
                header,
                "Todo todo of todos",
                |start| counts(start, "for", header, fix.clone()),
            ));
        }
    }
    assert_none(&wrong, places.len() * headers.len());
}
