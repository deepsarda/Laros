//! A `for` typed as far as its type, its name or its `of`: `for (Todo t of todos) { … }` stops
//! somewhere on the way (Language specification → Statements → Grammar, `ForStmt`). The one error
//! says what comes next there, "a `{` missing after a header whose `(` is missing or never closed
//! is part of that one mistake" (Compiler → 10. The front end → The parser → Recovery, item 3),
//! and the lines below stay.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{S020, S021, S103, S106, S156},
};

use crate::{Diag, Entry, assert_parse, at, diag};

/// `const`, the word JavaScript starts a loop's name with.
fn no_const(input: &str, like: &str) -> Diag {
    diag(
        S156 {
            word: "const",
            fix: NoteId::WriteOneLike.with([Arg::from(NoteId::AType), Arg::from(like)]),
        },
        at(input, "const", 0),
        "const",
    )
}

fn no_type(input: &str, name: &str) -> Diag {
    diag(
        S103 {
            name,
            what: NoteId::Type,
            fix: NoteId::WriteItBeforeTheName.with([format!("string {name}")]),
        },
        at(input, name, 0),
        name,
    )
}

fn never_closed(input: &str) -> Diag {
    diag(
        S021 {
            open: "(",
            close: NoteId::Quoted.with([")"]),
        },
        at(input, "(", 1),
        "(",
    )
}

#[test]
fn a_header_that_stops_after_its_name_lacks_its_of() {
    let input = "for (string s) { g(s) }\nb()\n";
    assert_parse(
        "loop_without_its_of",
        Entry::Body,
        input,
        &[diag(
            S020 {
                expected: NoteId::Quoted.with(["of"]),
                found: NoteId::Quoted.with([")"]),
                fix: NoteId::AddHere.with([NoteId::Quoted.with(["of"])]),
            },
            at(input, ")", 0).start..at(input, ")", 0).start,
            "",
        )],
    );
}

#[test]
fn a_header_in_markup_that_stops_after_its_type_lacks_its_name() {
    let input = "<ul>@for (Row) { <li>a</li> }</ul>\n<p>b</p>\n";
    assert_parse(
        "markup_loop_with_only_a_type",
        Entry::Content,
        input,
        &[diag(
            S020 {
                expected: NoteId::AName,
                found: NoteId::Quoted.with([")"]),
                fix: NoteId::AddHere.with([NoteId::AName]),
            },
            at(input, ")", 0).start..at(input, ")", 0).start,
            "",
        )],
    );
}

/// Its `(` is open, which comes first on the line. That the word has no type is found too.
#[test]
fn a_header_that_ends_with_the_file_after_one_word_is_one_error_at_its_open_paren() {
    for (name, input, word) in [
        ("typed_loop_with_a_name", "a()\nfor (item", "item"),
        ("typed_loop_with_const", "a()\nfor (const\n", "const"),
    ] {
        let checked = assert_parse(name, Entry::Body, input, &[never_closed(input)]);
        assert_eq!(checked.found, [never_closed(input), no_type(input, word)]);
    }
}

/// The word and a name spelled like a type are two more mistakes behind the open `(`.
#[test]
fn a_header_of_javascript_that_ends_with_the_file_is_one_error_at_its_open_paren() {
    let input = "a()\nfor (const Item\n";
    let name = "typed_loop_with_const_and_a_capital";
    let checked = assert_parse(name, Entry::Body, input, &[never_closed(input)]);
    let found = [
        never_closed(input),
        no_const(input, "string item"),
        diag(
            S106 {
                kind: NoteId::ConstantNames,
                fix: NoteId::RenameTo.with(["Item", "item"]),
            },
            at(input, "Item", 0),
            "Item",
        ),
    ];
    assert_eq!(checked.found, found);
}

/// The word is the one error, and the fix writes the type in its place: one that's there already,
/// as in `const Item items`, is the loop's.
#[test]
fn a_header_of_javascript_without_its_of_is_one_error_at_the_word() {
    for (name, input, like) in [
        (
            "javascript_loop_without_its_of",
            "for (const item items) { save(item) }\nb()\n",
            "string item",
        ),
        (
            "javascript_loop_with_a_type_and_no_of",
            "for (const Item items) { save(items) }\nb()\n",
            "Item items",
        ),
    ] {
        assert_parse(name, Entry::Body, input, &[no_const(input, like)]);
    }
}
