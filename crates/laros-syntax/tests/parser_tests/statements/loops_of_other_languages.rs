//! `for todo in todos { … }`, `for (todo in todos)` and Go's `for _, todo := range todos` are "one
//! compile error, and what the statement holds adds none", whose advice is `for (Todo todo of
//! todos)`, and `for i in 0..3 { … }` gets `for (number i of List.range(0, 3))` (Language
//! specification → Statements → Statements of other languages). The error is over the loop's word and
//! its header, which its message quotes, and the advice has the person's own names.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S156, S159},
};

use crate::around::{assert_none, differs};
use crate::{Diag, Entry, assert_parse, at, diag};

/// Texts with `§` for what stands between a loop's word and its block.
pub(super) const LOOPS: [(Entry, &str); 6] = [
    (Entry::Body, "for § { g(1) }\ny = 2\n"),
    (Entry::Body, "a()\nfor § {\n  g(1)\n  h(2)\n}\nb()\n"),
    (
        Entry::Body,
        "if (a) { for § { g(1) } } else { h() }\ny = 2\n",
    ),
    (
        Entry::Body,
        "f(() => {\n  for § { g(1) }\n  h()\n})\ny = 2\n",
    ),
    (
        Entry::File,
        "function void f() {\n  for § {\n    g(1)\n  }\n  g(2)\n}\nrecord R { string s }\n",
    ),
    (Entry::Body, "for § { }"),
];

/// The error over `written`, the loop up to its header's end, which starts at `start`. `shown` is how
/// its message writes it, and `line` is the loop in Laros.
pub(crate) fn no_loop(start: usize, written: &str, shown: &str, line: &str) -> Diag {
    diag(
        S159 {
            word: shown,
            fix: NoteId::WriteInstead.with([format!("{line} {{ … }}")]),
        },
        start..start + written.len(),
        written,
    )
}

/// [`no_loop`] over a loop whose `word` stands before `start`: `written` is all of it that's marked, and
/// the message quotes it as it is.
pub(super) fn no_loop_at_word(start: usize, word: &str, written: &str, line: &str) -> Diag {
    assert!(written.starts_with(&format!("{word} ")));
    no_loop(start - word.len() - 1, written, written, line)
}

/// Asserts that each of `headers`, with no parentheses and in them, is one error over the loop up to its
/// header's end that writes the header of Laros, and that its block and what's around the loop stay.
#[track_caller]
fn assert_one_error_over_the_header(headers: &[(&str, &str)]) {
    let mut wrong = Vec::new();
    for place in LOOPS {
        for (header, right) in headers {
            let in_parentheses = format!("({header})");
            let line = format!("for ({right})");
            let right = format!("({right})");
            wrong.extend(differs(place, header, &right, |start| {
                no_loop_at_word(start, "for", &format!("for {header}"), &line)
            }));
            wrong.extend(differs(place, &in_parentheses, &right, |start| {
                no_loop_at_word(start, "for", &format!("for ({header})"), &line)
            }));
        }
    }
    assert_none(&wrong, 2 * LOOPS.len() * headers.len());
}

#[test]
fn a_loop_over_a_list_is_one_error_that_writes_the_item_with_its_type() {
    assert_one_error_over_the_header(&[
        ("todo in todos", "Todo todo of todos"),
        ("let todo in todos", "Todo todo of todos"),
        ("_, todo := range todos", "Todo todo of todos"),
        ("_, row := range data.rows", "Row row of data.rows"),
        ("todo in user.todos", "Todo todo of user.todos"),
        ("todo in &todos", "Todo todo of todos"),
        ("todo in load(1)", "Todo todo of load(1)"),
        // One letter tells no type, and its list's name does.
        ("t in todos", "Todo t of todos"),
        ("name in names", "string name of names"),
    ]);
}

/// "What's looped over stays as it's written".
#[test]
fn a_loop_over_a_call_or_a_part_of_a_list_is_one_error_that_writes_all_of_it() {
    assert_one_error_over_the_header(&[
        (
            "todo in todos.filter(done)",
            "Todo todo of todos.filter(done)",
        ),
        (
            "todo in todos.filter((Todo t) => t.done)",
            "Todo todo of todos.filter((Todo t) => t.done)",
        ),
        (
            "_, name := range names.sorted()",
            "string name of names.sorted()",
        ),
        (
            "name in user.names.take(3)",
            "string name of user.names.take(3)",
        ),
        ("todo in todos ?? more", "Todo todo of todos ?? more"),
    ]);
}

/// "A slice is `xs.take(3)`, or `xs.skip(1).take(2)`", with the end it has in its own language: `..=`
/// takes its last item, and `..` and Python's `:` don't.
#[test]
fn a_loop_over_a_slice_is_one_error_that_writes_what_it_takes() {
    assert_one_error_over_the_header(&[
        ("todo in todos[0..3]", "Todo todo of todos.take(3)"),
        ("todo in todos[..3]", "Todo todo of todos.take(3)"),
        ("todo in todos[1..3]", "Todo todo of todos.skip(1).take(2)"),
        ("todo in todos[1..]", "Todo todo of todos.skip(1)"),
        ("todo in todos[0..=3]", "Todo todo of todos.take(4)"),
        ("todo in todos[2..=3]", "Todo todo of todos.skip(2).take(2)"),
        ("todo in todos[:3]", "Todo todo of todos.take(3)"),
        ("todo in todos[1:3]", "Todo todo of todos.skip(1).take(2)"),
        ("todo in todos[1:]", "Todo todo of todos.skip(1)"),
        ("_, todo := range todos[1:]", "Todo todo of todos.skip(1)"),
        ("_, todo := range todos[:n]", "Todo todo of todos.take(n)"),
        ("todo in &todos[1..3]", "Todo todo of todos.skip(1).take(2)"),
    ]);
}

/// Java, C# and C++ have a `:` where Laros has `of`, after an item with its type.
#[test]
fn a_loop_with_a_colon_is_one_error_that_writes_the_items_own_type() {
    let mut wrong = Vec::new();
    let headers = [
        ("Todo todo : todos", "Todo todo of todos"),
        ("String name : names", "string name of names"),
        ("int i : numbers", "number i of numbers"),
        ("final String name : names", "string name of names"),
        ("var todo : todos", "Todo todo of todos"),
        ("Todo todo : user.todos", "Todo todo of user.todos"),
        ("String name : load(1)", "string name of load(1)"),
    ];
    for place in LOOPS {
        for (header, right) in headers {
            wrong.extend(differs(
                place,
                &format!("({header})"),
                &format!("({right})"),
                |start| {
                    no_loop_at_word(
                        start,
                        "for",
                        &format!("for ({header})"),
                        &format!("for ({right})"),
                    )
                },
            ));
        }
    }
    assert_none(&wrong, LOOPS.len() * headers.len());
}

/// Rust's and Swift's `0..3`, Python's `range(3)` and Go's `range 3` count, which `List.range` does
/// in Laros: from its first number, up to its last and without it.
#[test]
fn a_loop_that_counts_is_one_error_that_writes_the_same_numbers() {
    assert_one_error_over_the_header(&[
        ("i in 0..3", "number i of List.range(0, 3)"),
        ("i in 0..=3", "number i of List.range(0, 4)"),
        ("i in 0..=n", "number i of List.range(0, n + 1)"),
        ("i in 0..<n", "number i of List.range(0, n)"),
        ("i in a..b", "number i of List.range(a, b)"),
        (
            "i in 0..todos.length",
            "number i of List.range(0, todos.length)",
        ),
        ("i in range(3)", "number i of List.range(0, 3)"),
        ("i in range(1, n)", "number i of List.range(1, n)"),
        (
            "i in range(len(todos))",
            "number i of List.range(0, todos.length)",
        ),
        ("i := range 3", "number i of List.range(0, 3)"),
        (
            "i := range todos",
            "number i of List.range(0, todos.length)",
        ),
    ]);
}

/// In parentheses these are Laros's loop with one slip, whose error stands at that slip.
#[test]
fn a_loop_near_to_laross_own_without_its_parentheses_is_one_error_over_its_header() {
    let mut wrong = Vec::new();
    let headers = [
        "todo of todos",
        "const todo of todos",
        "Todo todo of todos",
        "Todo todo in todos",
    ];
    for place in LOOPS {
        for header in headers {
            wrong.extend(differs(place, header, "(Todo todo of todos)", |start| {
                no_loop_at_word(
                    start,
                    "for",
                    &format!("for {header}"),
                    "for (Todo todo of todos)",
                )
            }));
        }
    }
    assert_none(&wrong, LOOPS.len() * headers.len());
}

/// "`@for (T x of items; key …)`": what a loop shows needs a key, so the advice has one, in markup
/// and in the code of a component.
#[test]
fn a_loop_that_shows_markup_is_one_error_whose_advice_has_a_key() {
    let headers = [
        ("todo in todos", "Todo todo of todos; key todo.id"),
        ("_, todo := range todos", "Todo todo of todos; key todo.id"),
        (
            "todo in todos; key todo.name",
            "Todo todo of todos; key todo.name",
        ),
        ("name in names", "string name of names; key name"),
        ("i in 0..3", "number i of List.range(0, 3); key i"),
        (
            "i in range(len(todos))",
            "number i of List.range(0, todos.length); key i",
        ),
    ];
    let places = [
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
    let mut wrong = Vec::new();
    for (word, entry, text) in places {
        for (header, right) in headers {
            wrong.extend(differs((entry, text), header, right, |start| {
                no_loop_at_word(
                    start - "(".len(),
                    word,
                    &format!("{word} ({header})"),
                    &format!("{word} ({right})"),
                )
            }));
        }
    }
    assert_none(&wrong, places.len() * headers.len());
}

/// Go's `for` with a condition alone is `while (a) { … }`. It's no loop over a list, so the error is
/// the one of a `while` without its parentheses, which go around all that's marked.
#[test]
fn a_for_with_a_condition_alone_is_one_error_that_writes_a_while() {
    let conditions = [
        ("n < 3", "n"),
        ("n < 3 && ready", "n"),
        ("!done", "!"),
        ("a.b() != null", "a"),
        ("true", "true"),
    ];
    let mut wrong = Vec::new();
    for place in LOOPS {
        for (condition, first) in conditions {
            wrong.extend(differs(place, condition, "(T t of l)", |start| {
                diag(
                    S020 {
                        expected: NoteId::Quoted.with(["("]),
                        found: NoteId::Quoted.with([first]),
                        fix: NoteId::WriteInstead.with([format!("while ({condition}) {{ … }}")]),
                    },
                    start..start + condition.len(),
                    condition,
                )
            }));
        }
    }
    assert_none(&wrong, LOOPS.len() * conditions.len());
}

/// Python's block is the lines that are indented further, and its `:` stands for the `{`.
#[test]
fn a_loop_whose_block_is_indented_below_a_colon_is_one_error_over_its_header() {
    let input = concat!(
        "a()\n",
        "for todo in todos:\n",
        "  g(todo)\n",
        "  h(todo)\n",
        "for i in range(3):\n",
        "  g(i)\n",
        "b()\n",
    );
    let over = |header: &str, line: &str| {
        let start = at(input, header, 0).start;
        no_loop_at_word(start, "for", &format!("for {header}"), line)
    };
    let checked = assert_parse(
        "loops_whose_block_is_indented_below_a_colon",
        Entry::Body,
        input,
        &[
            over("todo in todos", "for (Todo todo of todos)"),
            over("i in range(3)", "for (number i of List.range(0, 3))"),
        ],
    );
    assert_eq!(checked.root().children().count(), 4);
}

#[test]
fn the_trees_of_loops_of_other_languages() {
    let input = concat!(
        "for todo in todos { g(todo) }\n",
        "for (todo in todos) { g(todo) }\n",
        "for _, todo := range todos {\n  g(todo)\n}\n",
        "for i in 0..=n { g(i) }\n",
        "for n < 3 { g(n) }\n",
        "b()\n",
    );
    let over =
        |written: &str, line: &str| no_loop(at(input, written, 0).start, written, written, line);
    let todos = "for (Todo todo of todos)";
    let checked = assert_parse(
        "loops_of_other_languages",
        Entry::Body,
        input,
        &[
            over("for todo in todos", todos),
            over("for (todo in todos)", todos),
            over("for _, todo := range todos", todos),
            over("for i in 0..=n", "for (number i of List.range(0, n + 1))"),
            diag(
                S020 {
                    expected: NoteId::Quoted.with(["("]),
                    found: NoteId::Quoted.with(["n"]),
                    fix: NoteId::WriteInstead.with(["while (n < 3) { … }"]),
                },
                at(input, "n < 3", 0),
                "n < 3",
            ),
        ],
    );
    assert_eq!(checked.root().children().count(), 6);
}

/// `for (const todo of todos)` is JavaScript's, and only its word is wrong: the advice has the type
/// that the names tell, `for (Todo todo of todos)`, as for the loops above.
#[test]
fn a_loop_with_const_or_let_is_one_error_that_writes_the_items_type() {
    let mut wrong = Vec::new();
    let words = ["const", "let", "var"];
    let rows = [
        ("todo of todos", "Todo todo"),
        ("todo of user.todos", "Todo todo"),
        ("todo of todos.filter((Todo t) => t.done)", "Todo todo"),
        ("todo of load(1)", "Todo todo"),
        // One letter tells no type, and its list's name does.
        ("t of todos", "Todo t"),
        ("name of names", "string name"),
    ];
    for place in LOOPS {
        for word in words {
            for (rest, item) in rows {
                let (name, list) = rest.split_once(" of ").expect("an item and its list");
                let right = format!("({item} of {list})");
                assert!(item.ends_with(&format!(" {name}")));
                wrong.extend(differs(
                    place,
                    &format!("({word} {rest})"),
                    &right,
                    |start| {
                        diag(
                            S156 {
                                word,
                                fix: NoteId::WriteOneLike
                                    .with([Arg::from(NoteId::AType), Arg::from(item)]),
                            },
                            start + 1..start + 1 + word.len(),
                            word,
                        )
                    },
                ));
            }
        }
    }
    assert_none(&wrong, LOOPS.len() * words.len() * rows.len());
}
