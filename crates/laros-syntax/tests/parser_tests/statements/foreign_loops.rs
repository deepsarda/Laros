//! A `for` whose header is another language's. `for (T x of items)` "runs the block once for each
//! item", with the item's type and one name (Language specification → Statements → for, rules 1
//! and 2), so a header that counts, or that takes its item apart, is one error, and the names it
//! declares stay known in its block.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S104, S156, S159},
};
use laros_syntax::SyntaxKind;

use crate::{Diag, Entry, assert_parse, at, diag};

/// The error over a loop up to the `)` of its `header`, whose loop is `right` in Laros.
fn counts(input: &str, header: &str, right: &str) -> Diag {
    let written = format!("for ({header})");
    diag(
        S159 {
            word: "for (…; …; …)",
            fix: NoteId::WriteInstead.with([format!("{right} {{ … }}")]),
        },
        at(input, &written, 0),
        &written,
    )
}

/// [`counts`], whose loop is over `numbers` in Laros.
fn counts_over(input: &str, header: &str, numbers: &str) -> Diag {
    counts(input, header, &format!("for ({numbers})"))
}

/// The error over a loop up to the `parts` that stand before its `of`, with the loop that reads those
/// parts (Statements → Statements of other languages).
fn taken_apart(input: &str, parts: &str, fix: impl Into<Arg>) -> Diag {
    let written = format!("for ({parts}");
    diag(
        S159 {
            word: format!("for ({parts} of …)"),
            fix,
        },
        at(input, &written, 0),
        &written,
    )
}

#[test]
fn a_header_that_counts_is_one_error_over_it() {
    let input = concat!(
        "for (number i = 0; i < 3; i++) { g(i) }\n",
        "for (let j = 0; j < l.length; j += 1) {\n  g(j)\n}\n",
        "for (mut number k = 9; k > 0; k--) { g(k) }\n",
        "for (n = 0; n < 3; n++) { g(n) }\n",
        "for (;;) { g() }\n",
        "h()\n",
    );
    let checked = assert_parse(
        "for_headers_that_count",
        Entry::Body,
        input,
        &[
            counts_over(
                input,
                "number i = 0; i < 3; i++",
                "number i of List.range(0, 3)",
            ),
            counts_over(
                input,
                "let j = 0; j < l.length; j += 1",
                "number j of List.range(0, l.length)",
            ),
            counts_over(
                input,
                "mut number k = 9; k > 0; k--",
                "number k of List.range(1, 10).reversed()",
            ),
            counts_over(input, "n = 0; n < 3; n++", "number n of List.range(0, 3)"),
            counts(input, ";;", "while (true)"),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FOR_STMT), 5);
}

/// The type is another language's too, and the header as a whole is the mistake.
#[test]
fn a_header_that_counts_with_an_int_is_the_same_error() {
    let input = "for (int i = 0; i < 3; i++) { g(i) }\nh()\n";
    assert_parse(
        "for_header_that_counts_with_an_int",
        Entry::Body,
        input,
        &[counts_over(
            input,
            "int i = 0; i < 3; i++",
            "number i of List.range(0, 3)",
        )],
    );
}

/// An item's fields are read from the item, a map's entry has a `key` and a `value`, and an item
/// and its index come from a loop over the indexes.
#[test]
fn a_header_that_takes_its_item_apart_is_one_error_over_the_parts() {
    let input = concat!(
        "for ({ id, title } of todos) { g(id, title) }\n",
        "for (const { id: a, ...rest } of todos) {\n  g(a, rest)\n}\n",
        "for ([name, age] of ages) { g(name, age) }\n",
        "for (let [n, m] of ages) { g(n, m) }\n",
        "for ((t, i) of todos) { g(t, i) }\n",
        "for (Todo t, number i of todos) { g(t, i) }\n",
        "for (Todo t of todos) { g(t) }\n",
        "h()\n",
    );
    let checked = assert_parse(
        "for_headers_that_take_their_item_apart",
        Entry::Body,
        input,
        &[
            taken_apart(
                input,
                "{ id, title }",
                NoteId::ReadFieldsInTheBlock.with(["for (Todo todo of todos) { … }", "todo.id"]),
            ),
            taken_apart(
                input,
                "const { id: a, ...rest }",
                NoteId::ReadFieldsInTheBlock.with(["for (Todo todo of todos) { … }", "todo.id"]),
            ),
            taken_apart(
                input,
                "[name, age]",
                NoteId::ReadEntryInTheBlock
                    .with(["for (MapEntry<string, number> e of ages.entries) { … }"]),
            ),
            taken_apart(
                input,
                "let [n, m]",
                NoteId::ReadEntryInTheBlock
                    .with(["for (MapEntry<string, number> e of ages.entries) { … }"]),
            ),
            taken_apart(
                input,
                "(t, i)",
                NoteId::ReadItemsByIndex.with([
                    "for (number i of List.range(0, todos.length)) { … }",
                    "todos[i]",
                ]),
            ),
            taken_apart(
                input,
                "Todo t, number i",
                NoteId::ReadItemsByIndex.with([
                    "for (number i of List.range(0, todos.length)) { … }",
                    "todos[i]",
                ]),
            ),
        ],
    );
    assert_eq!(checked.count(SyntaxKind::FOR_STMT), 1);
}

/// `for (T x of items)` has a type, a name and an `of`, so a `mut` is one error where the type goes.
#[test]
fn a_mut_before_the_item_is_one_error_and_the_loop_stays() {
    for (name, input) in [
        (
            "loop_with_mut_before_the_type",
            "for (mut string n of names) { g(n) }\nh()\n",
        ),
        (
            "loop_with_mut_and_no_type",
            "for (mut n of names) { g(n) }\nh()\n",
        ),
    ] {
        let expected = [diag(
            S020 {
                expected: NoteId::AType,
                found: NoteId::Quoted.with(["mut"]),
                fix: NoteId::RemoveOrWriteInItsPlace
                    .with([NoteId::Quoted.with(["mut"]), Arg::from(NoteId::AType)]),
            },
            at(input, "mut", 0),
            "mut",
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::FOR_STMT), 1, "{input}");
    }
}

#[test]
fn an_item_with_its_type_after_its_name_is_one_error_over_the_two() {
    for (name, input, written, right) in [
        (
            "loop_with_a_type_after_the_name",
            "for (n: string of names) { g(n) }\nh()\n",
            "n: string",
            "string n",
        ),
        (
            "loop_with_a_records_type_after_the_name_and_an_in",
            "for (todo: Todo in todos) { g(todo) }\nh()\n",
            "todo: Todo",
            "Todo todo",
        ),
    ] {
        let expected = [diag(
            S104 {
                found: written,
                fix: NoteId::WriteType.with([right]),
            },
            at(input, written, 0),
            written,
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.count(SyntaxKind::FOR_STMT), 1, "{input}");
    }
    let input = "for (let n: string of names) { g(n) }\nh()\n";
    let expected = [diag(
        S156 {
            word: "let",
            fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from("string n")]),
        },
        at(input, "let", 0),
        "let",
    )];
    assert_parse(
        "loop_with_let_and_a_type_after_the_name",
        Entry::Body,
        input,
        &expected,
    );
}

/// PHP's, where a list and a map are written the same, so the advice has the loop of each.
#[test]
fn a_list_first_with_a_key_and_no_parentheses_is_one_error() {
    let input = "for names as i => n { g(i, n) }\nh()\n";
    let checked = assert_parse(
        "list_first_with_a_key",
        Entry::Body,
        input,
        &[diag(
            S020 {
                expected: NoteId::Quoted.with(["("]),
                found: NoteId::Quoted.with(["names"]),
                fix: NoteId::ReadByIndexOrByEntry.with([
                    "for (number i of List.range(0, names.length)) { … }",
                    "names[i]",
                    "for (MapEntry<string, number> e of names.entries) { … }",
                ]),
            },
            at(input, "names as i => n", 0),
            "names as i => n",
        )],
    );
    assert_eq!(checked.root().children().count(), 2);
}

/// Svelte's `names as name, index` with no parentheses: their `(` is the one error, over the header
/// that goes in them.
#[test]
fn a_list_first_with_its_item_taken_apart_and_no_parentheses_is_one_error() {
    for (name, input, header, fix) in [
        (
            "list_first_with_an_index",
            "for names as n, i { g(n, i) }\nh()\n",
            "names as n, i",
            NoteId::ReadItemsByIndex.with([
                "for (number i of List.range(0, names.length)) { … }",
                "names[i]",
            ]),
        ),
        (
            "list_first_with_names_in_braces",
            "for names as { a, b } { g(a, b) }\nh()\n",
            "names as { a, b }",
            NoteId::WriteInstead.with(["for (Todo todo of todos) { … }"]),
        ),
    ] {
        let expected = [diag(
            S020 {
                expected: NoteId::Quoted.with(["("]),
                found: NoteId::Quoted.with(["names"]),
                fix,
            },
            at(input, header, 0),
            header,
        )];
        let checked = assert_parse(name, Entry::Body, input, &expected);
        assert_eq!(checked.root().children().count(), 2, "{input}");
    }
}
