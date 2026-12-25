//! A loop or a condition of another language is "one compile error, and what the statement holds
//! adds none" (Language specification → Statements → Statements of other languages). So the names
//! that its header gives are known in its block, and the line that the error writes, put in its
//! place, leaves a program with no error at all.

use laros_diagnostics::{NoteId, messages::S159};

use crate::advice_put_into_the_program::{Advised, assert_advice_works};
use crate::{Expected, assert_errors, error, unknown};

const LR: &str = "lib/a.lr";
const COMPONENT: &str = "components/a.component.lr";

/// A function with a list, a map and what's in them, with `§` for a line of its body.
const IN_A_FUNCTION: (&str, &str) = (
    LR,
    concat!(
        "record Todo { string id; boolean done }\n",
        "record User { List<Todo> todos }\n",
        "function void f(List<Todo> todos, List<string> names, Map<string, number> ages, User user, number n, boolean ready) {\n",
        "  §\n",
        "  log.info(todos, names, ages, user, n, ready)\n",
        "}\n",
    ),
);

/// A component with the same, with `§` for a part of its markup.
const IN_MARKUP: (&str, &str) = (
    COMPONENT,
    concat!(
        "record Todo { string id; boolean done }\n",
        "component A(List<Todo> todos, List<string> names, Map<string, number> ages, number n, boolean ready) {\n",
        "  <ul class=\"@{names.length} @{ages.size} @{n} @{ready} @{todos.length}\">§</ul>\n",
        "}\n",
    ),
);

/// Asserts that each of `headers`, with `block` after it, is one error that writes the other header,
/// and that this one works there.
#[track_caller]
fn assert_the_header_works(place: (&str, &str), block: &str, headers: &[(&str, &str)]) {
    let lines: Vec<[String; 2]> = headers
        .iter()
        .map(|(written, advice)| [written, advice].map(|header| format!("{header} {block}")))
        .collect();
    let rows: Vec<_> = headers
        .iter()
        .zip(&lines)
        .map(|((_, advice), [written, followed])| Advised {
            place,
            written,
            advice,
            followed,
        })
        .collect();
    assert_advice_works(&rows);
}

#[test]
fn the_loop_that_the_error_of_another_languages_loop_writes_works() {
    let todos = "for (Todo todo of todos)";
    assert_the_header_works(
        IN_A_FUNCTION,
        "{ log.info(todo.id) }",
        &[
            ("for todo in todos", todos),
            ("for (todo in todos)", todos),
            ("for (let todo in todos)", todos),
            ("for _, todo := range todos", todos),
            ("for todo of todos", todos),
            ("for Todo todo of todos", todos),
            ("for todo in user.todos", "for (Todo todo of user.todos)"),
            ("foreach (Todo todo in todos)", todos),
            ("foreach (todos as todo)", todos),
            // The function's own braces aren't the block's.
            (
                "foreach (todos.filter((Todo t) => { return t.done }) as todo)",
                "for (Todo todo of todos.filter((Todo t) => { return t.done }))",
            ),
            (
                "foreach (Todo todo in todos.filter((Todo t) => { return t.done }))",
                "for (Todo todo of todos.filter((Todo t) => { return t.done }))",
            ),
            ("for (Todo todo : todos)", todos),
            (
                "for todo in todos.filter((Todo t) => t.done)",
                "for (Todo todo of todos.filter((Todo t) => t.done))",
            ),
            (
                "for todo in todos[0..3]",
                "for (Todo todo of todos.take(3))",
            ),
            (
                "for todo in todos[1:3]",
                "for (Todo todo of todos.skip(1).take(2))",
            ),
        ],
    );
    assert_the_header_works(
        IN_A_FUNCTION,
        "{ log.info(name) }",
        &[
            ("for name in names", "for (string name of names)"),
            ("for (name in names)", "for (string name of names)"),
        ],
    );
}

#[test]
fn the_numbers_that_the_error_of_a_loop_that_counts_writes_work() {
    let positions = "for (number i of List.range(0, todos.length))";
    assert_the_header_works(
        IN_A_FUNCTION,
        "{ log.info(i) }",
        &[
            ("for i in 0..3", "for (number i of List.range(0, 3))"),
            ("for i in 0..=n", "for (number i of List.range(0, n + 1))"),
            ("for i in range(1, n)", "for (number i of List.range(1, n))"),
            ("for i in range(len(todos))", positions),
            ("for i := range todos", positions),
            ("for (let i = 0; i < todos.length; i++)", positions),
            (
                "for (let i = 1; i <= n; i++)",
                "for (number i of List.range(1, n + 1))",
            ),
            (
                "for (let i = 10; i > 0; i--)",
                "for (number i of List.range(1, 11).reversed())",
            ),
            (
                "for (let i = todos.length - 1; i >= 0; i--)",
                "for (number i of List.range(0, todos.length).reversed())",
            ),
        ],
    );
}

#[test]
fn the_parentheses_that_the_error_of_a_condition_writes_work() {
    let done = "{ log.info(\"a\") }";
    assert_the_header_works(
        IN_A_FUNCTION,
        done,
        &[
            ("if ready", "if (ready)"),
            ("if n < 3 && !ready", "if (n < 3 && !ready)"),
            ("while n < 3", "while (n < 3)"),
            ("for n < 3", "while (n < 3)"),
            (
                "if (ready || n < 3) && n > 1",
                "if ((ready || n < 3) && n > 1)",
            ),
            ("while (n < 3) || ready", "while ((n < 3) || ready)"),
        ],
    );
    assert_the_header_works(
        IN_A_FUNCTION,
        "{ 1 => log.info(\"a\"); _ => log.info(\"b\") }",
        &[("match n", "match (n)")],
    );
}

/// "For a list, … For a map, …": each of the two works on its own kind.
#[test]
fn both_loops_that_the_error_of_a_loop_over_pairs_writes_work() {
    let by_index = "for (number i of List.range(0, names.length)) { … }";
    let by_index_followed =
        "for (number i of List.range(0, names.length)) { log.info(i, names[i]) }";
    let by_entry = "for (MapEntry<string, number> e of ages.entries) { … }";
    let by_entry_followed =
        "for (MapEntry<string, number> e of ages.entries) { log.info(e.key, e.value) }";
    let row = |written, advice, followed| Advised {
        place: IN_A_FUNCTION,
        written,
        advice,
        followed,
    };
    assert_advice_works(&[
        row(
            "for (const [i, name] of names.entries()) { log.info(i, name) }",
            by_index,
            by_index_followed,
        ),
        row(
            "for (const [name, age] of ages.entries()) { log.info(name, age) }",
            by_entry,
            by_entry_followed,
        ),
        row(
            "for i, name := range names { log.info(i, name) }",
            by_index,
            by_index_followed,
        ),
        row(
            "for name, age := range ages { log.info(name, age) }",
            by_entry,
            by_entry_followed,
        ),
    ]);
}

/// PHP's list comes first, and its key and value after it.
#[test]
fn both_loops_that_the_error_of_a_foreach_over_pairs_writes_work() {
    let by_index = "for (number i of List.range(0, names.length)) { … }";
    let by_entry = "for (MapEntry<string, number> e of ages.entries) { … }";
    let row = |written, advice, followed| Advised {
        place: IN_A_FUNCTION,
        written,
        advice,
        followed,
    };
    let list = "for (number i of List.range(0, names.length)) { log.info(i, names[i]) }";
    let map = "for (MapEntry<string, number> e of ages.entries) { log.info(e.key, e.value) }";
    assert_advice_works(&[
        row("for names as i => n { log.info(i, n) }", by_index, list),
        row(
            "foreach (names as i => n) { log.info(i, n) }",
            by_index,
            list,
        ),
        row(
            "for ages as name => age { log.info(name, age) }",
            by_entry,
            map,
        ),
        row(
            "foreach (ages as name => age) { log.info(name, age) }",
            by_entry,
            map,
        ),
    ]);
}

/// A step that no list has is a line of its own in the block, and before a `continue`.
#[test]
fn the_while_that_the_error_of_a_loop_by_another_step_writes_works() {
    let row = |written, advice, followed| Advised {
        place: IN_A_FUNCTION,
        written,
        advice,
        followed,
    };
    let alone = "for (let i = 0; i < n; i += 2) { log.info(i) }";
    let followed = "mut number i = 0\n  while (i < n) {\n    log.info(i)\n    i += 2\n  }";
    let continues =
        "for (let i = 10; i > 0; i -= 3) {\n    if (i == n) { continue }\n    log.info(i)\n  }";
    let continued = "mut number i = 10\n  while (i > 0) {\n    if (i == n) {\n      i -= 3\n      continue\n    }\n    log.info(i)\n    i -= 3\n  }";
    assert_advice_works(&[
        row(alone, "mut number i = 0", followed),
        row(alone, "while (i < n) { … }", followed),
        row(alone, "i += 2", followed),
        row(continues, "mut number i = 10", continued),
        row(continues, "while (i > 0) { … }", continued),
        row(continues, "i -= 3", continued),
        row(
            "for (;;) { if (ready) { break } }",
            "while (true) { … }",
            "while (true) { if (ready) { break } }",
        ),
    ]);
}

/// "`@for (Todo todo of todos; key todo.id) { … }`": what's shown for an item has a key.
#[test]
fn what_the_error_of_a_word_of_another_template_language_writes_works() {
    let todos = "@for (Todo todo of todos; key todo.id)";
    assert_the_header_works(
        IN_MARKUP,
        "{ <li>@{todo.id}</li> }",
        &[
            ("@foreach (Todo todo of todos)", todos),
            ("@foreach (todo in todos)", todos),
            ("@foreach ($todos as $todo)", todos),
            ("@for (todo in todos)", todos),
            ("@for (_, todo := range todos)", todos),
        ],
    );
    assert_the_header_works(
        IN_MARKUP,
        "{ <li>a</li> }",
        &[
            ("@unless (ready)", "@if (!ready)"),
            ("@unless (n == 1)", "@if (!(n == 1))"),
            (
                "@for (i in 0..n)",
                "@for (number i of List.range(0, n); key i)",
            ),
            (
                "@for (let i = n; i > 0; i--)",
                "@for (number i of List.range(1, n + 1).reversed(); key i)",
            ),
        ],
    );
    assert_advice_works(&[
        Advised {
            place: IN_MARKUP,
            written: "@if (ready) { <li>a</li> } @elseif (n == 1) { <li>b</li> }",
            advice: "else if (n == 1) { … }",
            followed: "@if (ready) { <li>a</li> } else if (n == 1) { <li>b</li> }",
        },
        Advised {
            place: IN_MARKUP,
            written: "@switch (n) { case 1: <li>a</li> }",
            advice: "@match (n) { … }",
            followed: "@match (n) { 1 => <li>a</li>; _ => <li>b</li> }",
        },
    ]);
}

/// In the code of a component a word takes no `@`, and its loop shows what's in its block.
#[test]
fn a_loop_of_another_language_in_a_components_body_is_told_a_key() {
    let place = (
        COMPONENT,
        concat!(
            "record Todo { string id; boolean done }\n",
            "component A(List<Todo> todos) {\n",
            "  §\n",
            "  <p>@{todos.length}</p>\n",
            "}\n",
        ),
    );
    let todos = "for (Todo todo of todos; key todo.id)";
    assert_the_header_works(
        place,
        "{ <li>@{todo.id}</li> }",
        &[
            ("for todo in todos", todos),
            ("for (todo in todos)", todos),
            ("foreach (todo in todos)", todos),
            ("@foreach (todo in todos)", todos),
        ],
    );
}

/// The one error over a header, whose loop is written `line` in Laros.
fn no_loop(shown: &str, line: &str) -> Expected {
    error(S159 {
        word: shown,
        fix: NoteId::WriteInstead.with([format!("{line} {{ … }}")]),
    })
}

#[test]
fn the_names_a_loop_of_another_language_gives_are_known_in_its_block_alone() {
    for (header, name, line) in [
        ("«for task in todos»", "task", "for (Task task of todos)"),
        ("«for (task in todos)»", "task", "for (Task task of todos)"),
        (
            "«for _, task := range todos»",
            "task",
            "for (Task task of todos)",
        ),
        ("«for i in 0..n»", "i", "for (number i of List.range(0, n))"),
        (
            "«for i in range(len(todos))»",
            "i",
            "for (number i of List.range(0, todos.length))",
        ),
    ] {
        println!("{header}");
        let (path, text) = IN_A_FUNCTION;
        let block = format!("{{ log.info({name}, «wrong1») }}\n  log.info(«{name}»)");
        let file = text.replace('§', &format!("{header} {block}"));
        let shown = header.replace(['«', '»'], "");
        assert_errors(
            &[(path, &file)],
            &[
                no_loop(&shown, line),
                unknown("wrong1", None),
                unknown(name, None),
            ],
        );
    }
}

/// The list is read as ever, so one that's declared nowhere is an error of its own.
#[test]
fn a_list_declared_nowhere_is_unknown_in_a_loop_of_another_language_too() {
    let (path, text) = IN_A_FUNCTION;
    let file = text.replace('§', "«for row in «wrong1»» { log.info(row) }");
    assert_errors(
        &[(path, &file)],
        &[
            no_loop("for row in wrong1", "for (Row row of wrong1)"),
            unknown("wrong1", None),
        ],
    );
}
