//! A loop whose header is written as in JavaScript, Svelte or Vue, its item taken apart or its
//! parentheses left out, is one error, and the names it gives are still declared: "One mistake
//! gives one message" (Compiler → 12. Diagnostics → What stops a flood of follow-on errors). A name
//! that the header doesn't give is reported as ever, and so is one of its names after the loop.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S025, S159},
};

use crate::{Expected, assert_declares, assert_errors, error, expected_found, unknown};

fn taken_apart(keyword: &str, parts: &str, fix: impl Into<Arg>) -> Expected {
    error(S159 {
        word: format!("{keyword} ({parts} of …)"),
        fix,
    })
}

/// The one error of a component that shows `@for (header) { block }`, whose parts are `parts` and
/// declare the names marked in `block`.
#[track_caller]
fn assert_only_the_parts(header: &str, parts: &str, block: &str, fix: impl Into<Arg>) {
    let marked = format!("@for ({header})").replacen(parts, &format!("{parts}»"), 1);
    let marked = format!("«{marked}");
    let text = concat!(
        "record Todo { string id, string title }\n",
        "component C(List<Todo> todos) {\n",
        "  <ul>§ { ¤ }</ul>\n",
        "}\n",
    );
    assert_declares(
        ("components/c.component.lr", text),
        (&marked, "@for (Todo other of todos; key other.id)"),
        block,
        &[taken_apart("@for", parts, fix)],
    );
}

#[test]
fn the_names_of_an_items_parts_are_declared_in_the_loops_block() {
    for (header, parts, block, fix) in [
        (
            "{ id, title } of todos; key id",
            "{ id, title }",
            "<li>@{«id»} @{«title»}</li>",
            NoteId::ReadFieldsInTheBlock
                .with(["@for (Todo todo of todos; key todo.id) { … }", "todo.id"]),
        ),
        (
            "{ id, title } of todos",
            "{ id, title }",
            "<li>@{«id»} @{«title»}</li>",
            NoteId::ReadFieldsInTheBlock
                .with(["@for (Todo todo of todos; key todo.id) { … }", "todo.id"]),
        ),
        (
            "{ id: a, title: b } of todos; key a",
            "{ id: a, title: b }",
            "<li>@{«a»} @{«b»}</li>",
            NoteId::ReadFieldsInTheBlock
                .with(["@for (Todo todo of todos; key todo.id) { … }", "todo.id"]),
        ),
        (
            "{ id, ...rest } of todos; key id",
            "{ id, ...rest }",
            "<li>@{«id»} @{«rest»}</li>",
            NoteId::ReadFieldsInTheBlock
                .with(["@for (Todo todo of todos; key todo.id) { … }", "todo.id"]),
        ),
        (
            "[a, b] of todos; key a",
            "[a, b]",
            "<li>@{«a»} @{«b»}</li>",
            NoteId::ReadEntryInTheBlock
                .with(["@for (MapEntry<string, number> e of todos.entries; key e.key) { … }"]),
        ),
        (
            "const [a, b] of todos; key a",
            "const [a, b]",
            "<li>@{«a»} @{«b»}</li>",
            NoteId::ReadEntryInTheBlock
                .with(["@for (MapEntry<string, number> e of todos.entries; key e.key) { … }"]),
        ),
        (
            "(row, i) of todos; key i",
            "(row, i)",
            "<li>@{«row».id} @{«i»}</li>",
            NoteId::ReadItemsByIndex.with([
                "@for (number i of List.range(0, todos.length); key i) { … }",
                "todos[i]",
            ]),
        ),
        (
            "Todo row, number i of todos; key row.id",
            "Todo row, number i",
            "<li>@{«row».id} @{«i»}</li>",
            NoteId::ReadItemsByIndex.with([
                "@for (number i of List.range(0, todos.length); key i) { … }",
                "todos[i]",
            ]),
        ),
    ] {
        assert_only_the_parts(header, parts, block, fix);
    }
}

#[test]
fn a_name_in_none_of_the_parts_and_a_part_after_the_loop_are_unknown() {
    assert_errors(
        &[(
            "components/c.component.lr",
            concat!(
                "record Todo { string id, string title }\n",
                "component C(List<Todo> todos) {\n",
                "  <ul>«@for ({ id }» of todos; key id) { <li>@{id} @{«wrong»}</li> } @{«id»}</ul>\n",
                "}\n",
            ),
        )],
        &[
            taken_apart(
                "@for",
                "{ id }",
                NoteId::ReadFieldsInTheBlock
                    .with(["@for (Todo todo of todos; key todo.id) { … }", "todo.id"]),
            ),
            unknown("wrong", None),
            unknown("id", None),
        ],
    );
}

#[test]
fn a_for_in_code_declares_the_names_of_its_items_parts_too() {
    let text = concat!(
        "record Todo { string id, string title }\n",
        "function void f(List<Todo> todos) {\n",
        "  § of todos) { log.info(¤) }\n",
        "}\n",
    );
    assert_declares(
        ("lib/a.lr", text),
        ("«for ({ id, title }»", "for (Todo other"),
        "«id», «title»",
        &[taken_apart(
            "for",
            "{ id, title }",
            NoteId::ReadFieldsInTheBlock.with(["for (Todo todo of todos) { … }", "todo.id"]),
        )],
    );
}

/// `S025` at an `@for` with no parentheses, which quotes its header and writes `meant`.
fn no_parentheses(header: &str, meant: &str) -> Expected {
    error(S025 {
        found: format!("@for {header} {{"),
        word: "a @for",
        missing: NoteId::ParensAroundHeader,
        fix: NoteId::WriteIt.with([format!("@for ({meant}) {{")]),
        text: "@for",
        escaped: "\\@for",
    })
}

/// A component with the list `names`, with `§` for a loop up to its block, and `¤` for the row it
/// shows.
const SHOWN: (&str, &str) = (
    "components/c.component.lr",
    concat!(
        "component C(List<string> names) {\n",
        "  <ul>§ { <li>¤</li> }</ul>\n",
        "}\n",
    ),
);

/// The errors of a loop over `names` with the `header`, which declares the names marked in `row`.
#[track_caller]
fn assert_loop_declares(header: &str, row: &str, expected: &[Expected]) {
    let written = format!("«@for» {header}");
    let without = "@for (string other of names; key other)";
    assert_declares(SHOWN, (&written, without), row, expected);
}

/// The errors of a loop with the `header`, with each in it marked, that shows `row`.
#[track_caller]
fn assert_loop_errors(header: &str, row: &str, expected: &[Expected]) {
    let (path, text) = SHOWN;
    let written = format!("«@for» {header}");
    let source = text.replace('§', &written).replace('¤', row);
    assert_errors(&[(path, &source)], expected);
}

#[test]
fn a_loop_without_its_parentheses_is_one_error_and_declares_the_names_its_header_gives() {
    let meant = "string n of names; key n";
    for header in [
        "n of names",
        "n in names",
        "names as n",
        "names as n (n)",
        "string n of names; key n)",
    ] {
        assert_loop_declares(header, "@{«n»}", &[no_parentheses(header, meant)]);
    }
    let meant = "string name of names; key name";
    assert_loop_errors("names", "<b>a</b>", &[no_parentheses("names", meant)]);
}

/// Two names are a list's index and item, or a map's key and value, and the advice has a loop for each.
#[test]
fn a_loop_without_its_parentheses_over_two_names_declares_both_and_has_the_loop_of_a_list_and_of_a_map()
 {
    let header = "a, b of names";
    assert_loop_declares(
        header,
        "@{«a»} @{«b»}",
        &[error(S025 {
            found: "@for a, b of names {",
            word: "a @for",
            missing: NoteId::ParensAroundHeader,
            fix: NoteId::ReadByIndexOrByEntry.with([
                "@for (number i of List.range(0, names.length); key i) {",
                "names[i]",
                "@for (MapEntry<string, number> e of names.entries; key e.key) {",
            ]),
            text: "@for",
            escaped: "\\@for",
        })],
    );
}

/// `@for x {` gives a list and no name for its item, and no `x` is declared to be the list. A list
/// whose name tells no type is one of `Item`s.
#[test]
fn a_loop_without_its_parentheses_over_an_unknown_list_has_the_lists_error_too() {
    assert_loop_errors(
        "«x»",
        "a",
        &[
            no_parentheses("x", "Item item of x; key item.id"),
            unknown("x", None),
        ],
    );
}

#[test]
fn a_name_the_header_of_a_loop_without_its_parentheses_does_not_give_is_unknown() {
    assert_loop_errors(
        "names as n",
        "@{n} @{«row»}",
        &[
            no_parentheses("names as n", "string n of names; key n"),
            unknown("row", None),
        ],
    );
}

/// Go's, Python's and Rust's loops and conditions have no parentheses, which is the one error of
/// each header here.
#[test]
fn the_names_of_a_header_without_its_parentheses_are_declared_in_its_block() {
    let add = |found: &str| expected_found(NoteId::Quoted.with(["("]), found);
    let write = |found: &str, line: &str| {
        error(S020 {
            expected: NoteId::Quoted.with(["("]),
            found: NoteId::Quoted.with([found]),
            fix: NoteId::WriteInstead.with([format!("{line} {{ … }}")]),
        })
    };
    let no_loop = |header: &str, fix: &str| {
        error(S159 {
            word: format!("for {header}"),
            fix,
        })
    };
    let over_names = "Write `for (string n of names) { … }` instead.";
    let pairs = "For a list, write `for (number i of List.range(0, ages.length)) { … }`, and read each item in the block, like `ages[i]`. For a map, write `for (MapEntry<string, number> e of ages.entries) { … }`, and read `e.key` and `e.value` in the block.";
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "function void g(string s) { }\n",
                "function void f(List<string> names, Map<string, number> ages, boolean ok) {\n",
                "  «for a, b of ages» { g(a); log.info(b); g(«c») }\n",
                "  for «names as n» { g(n); g(«as») }\n",
                "  «for n in names» { g(n); g(«in») }\n",
                "  «for n of names» { g(n); g(«m») }\n",
                "  for«» string n of names) { g(n) }\n",
                "  for «names» { g(\"a\") }\n",
                "  if«» ok) { g(\"a\"); g(«wrong») }\n",
                "  g(«n»); g(«a»); log.info(«b»)\n",
                "}\n",
            ),
        )],
        &[
            no_loop("a, b of ages", pairs),
            unknown("c", None),
            write("names", "for (string n of names)"),
            unknown("as", None),
            no_loop("n in names", over_names),
            unknown("in", Some("n")),
            no_loop("n of names", over_names),
            unknown("m", None),
            add("string"),
            write("names", "for (string name of names)"),
            add("ok"),
            unknown("wrong", None),
            unknown("n", None),
            unknown("a", None),
            unknown("b", Some("db")),
        ],
    );
}
