//! A live value or a `Result` used as if it were what it holds, and `?` or `await` where neither has a meaning.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T014, T017, T018, T019};

use super::{Body, COMPONENT, EXPOSED, HANDLER, TEST, Table, assert_errors};
use crate::programs::Says;

fn says(message: impl Into<Message>) -> Vec<Says> {
    vec![Says::Sentence(message.into())]
}

fn not_here_yet(value: &str) -> Vec<Says> {
    says(T018::NotHereYet { value })
}

fn still_in_result(value: &str) -> Vec<Says> {
    says(T019::StillInResult { value })
}

fn mismatch(found: &str, expected: &str) -> Vec<Says> {
    says(T010::Mismatch { found, expected })
}

fn no_field_of_a_union(r#type: &str, name: &str) -> Vec<Says> {
    says(T014::FieldNotOnUnion { r#type, name })
}

#[test]
fn a_live_value_is_not_what_it_holds() {
    let mut table = Table::default();
    table.errors(
        &[COMPONENT],
        vec![
            ("List<Note> x = «listNotes()»", not_here_yet("List<Note>")),
            (
                "derived List<Note> x = «listNotes()»",
                not_here_yet("List<Note>"),
            ),
            // It has an error of its own.
            ("Note x = «openNote(\"1\")»", not_here_yet("Note")),
            // The parent's.
            ("Note x = «shown»", not_here_yet("Note")),
            // A worker's.
            (
                "List<Note> x = «searchNotes(\"a\")»",
                not_here_yet("List<Note>"),
            ),
            // An argument.
            ("string x = titleOf(«shown»)", not_here_yet("Note")),
            // In front of a member of the value.
            (
                "number x = «listNotes()».length",
                not_here_yet("List<Note>"),
            ),
            ("<p>@{«shown».text}</p>", not_here_yet("Note")),
            // What a loop goes over.
            (
                "@for (Note note of «listNotes()»; key note.id) { <p>@{note.text}</p> }",
                not_here_yet("List<Note>"),
            ),
            // What a function of the body returns.
            (
                "function Note first() { return «shown» }",
                not_here_yet("Note"),
            ),
        ],
    );
    table.errors(
        &[HANDLER],
        vec![("List<Note> x = «listNotes()»", not_here_yet("List<Note>"))],
    );
    let with_a_child = Body {
        path: "ui/a.component.lr",
        item: "A",
        source: "component Rows(List<Note> items) { <p>@{items.length}</p> }\ncomponent A() {\n  HERE\n}\n",
    };
    table.errors(
        &[with_a_child],
        vec![(
            "<Rows items=@{«listNotes()»} />",
            not_here_yet("List<Note>"),
        )],
    );
    table.assert_no_row_is_wrong();
}

/// The advice to wait would lead to the next error there.
#[test]
fn a_live_value_whose_value_does_not_fit_either_has_the_ordinary_error() {
    assert_errors(
        &[COMPONENT],
        vec![
            (
                "number x = «listNotes()»",
                mismatch("Async<List<Note>>", "number"),
            ),
            (
                "string x = «shown.title»",
                no_field_of_a_union("Async<Note, NoteError>", "title"),
            ),
        ],
    );
}

/// "If `getPost` can return a `PostError`, its read is an `Async<Post, PostError>`", and the other way round.
#[test]
fn a_read_names_exactly_the_errors_and_the_progress_of_its_function() {
    assert_errors(
        &[COMPONENT],
        vec![
            (
                "Async<Note> x = «openNote(\"1\")»",
                mismatch("Async<Note, NoteError>", "Async<Note>"),
            ),
            (
                "Async<List<Note>, NoteError> x = «listNotes()»",
                mismatch("Async<List<Note>>", "Async<List<Note>, NoteError>"),
            ),
            (
                "Async<number> x = «countWords()»",
                mismatch("Async<number, never, Progress>", "Async<number>"),
            ),
            (
                "Async<List<string>, NoteError> x = «readAloud(\"1\")»",
                mismatch(
                    "Stream<string, NoteError>",
                    "Async<List<string>, NoteError>",
                ),
            ),
        ],
    );
}

#[test]
fn a_call_that_is_waited_for_is_no_live_value() {
    assert_errors(
        &[EXPOSED],
        vec![(
            "Async<List<Note>> x = «listNotes()»",
            mismatch("List<Note>", "Async<List<Note>>"),
        )],
    );
}

#[test]
fn a_result_is_not_what_it_holds() {
    let mut table = Table::default();
    table.errors(
        &[EXPOSED],
        vec![
            ("Note x = «openNote(\"1\")»", still_in_result("Note")),
            ("Note x = «noteOf(\"1\", \"a\")»", still_in_result("Note")),
            ("string x = «openNote(\"1\")».text", still_in_result("Note")),
            (
                "string x = titleOf(«openNote(\"1\")»)",
                still_in_result("Note"),
            ),
        ],
    );
    // A plain function gives a `Result` to a component too.
    table.errors(
        &[COMPONENT],
        vec![("Note x = «noteOf(\"1\", \"a\")»", still_in_result("Note"))],
    );
    // To a test, every server function does.
    table.errors(
        &[TEST],
        vec![
            (
                "List<Note> x = «listNotes()»",
                still_in_result("List<Note>"),
            ),
            (
                "number x = «listNotes()».length",
                still_in_result("List<Note>"),
            ),
            ("Note x = «openNote(\"1\")»", still_in_result("Note")),
            (
                "for (Note note of «listNotes()») { log.info(note.text) }",
                still_in_result("List<Note>"),
            ),
        ],
    );
    // Its value wouldn't fit either.
    table.errors(
        &[EXPOSED],
        vec![
            (
                "number x = «openNote(\"1\")»",
                mismatch("Result<Note, NoteError>", "number"),
            ),
            (
                "string x = «openNote(\"1\").title»",
                no_field_of_a_union("Result<Note, NoteError>", "title"),
            ),
        ],
    );
    table.assert_no_row_is_wrong();
}

#[test]
fn await_takes_a_live_value_that_ends() {
    assert_errors(
        &[COMPONENT],
        vec![
            (
                "derived string x = await «titleOf(one)»",
                says(T018::AwaitNotAsync { found: "string" }),
            ),
            (
                "derived List<string> x = await «readAloud(\"1\")»",
                says(T018::AwaitStream {}),
            ),
        ],
    );
}

#[test]
fn a_live_value_takes_no_question_mark() {
    let mut table = Table::default();
    table.errors(
        &[COMPONENT],
        vec![
            (
                "derived List<Note> x = «listNotes()?»",
                says(T019::OnAsync {}),
            ),
            (
                "derived Async<List<Note>> x = «listNotes()?»",
                says(T019::OnAsync {}),
            ),
            (
                "Async<Note, NoteError> x = «openNote(\"1\")?»",
                says(T019::OnAsync {}),
            ),
            (
                "derived List<Note> x = await «listNotes()?»",
                says(T019::OnAsync {}),
            ),
            (
                "Stream<string, NoteError> x = «readAloud(\"1\")?»",
                says(T019::OnAsync {}),
            ),
            (
                "Async<List<Note>> x = «searchNotes(\"a\")?»",
                says(T019::OnAsync {}),
            ),
        ],
    );
    table.errors(&[HANDLER], vec![("«listNotes()?»", says(T019::OnAsync {}))]);
    table.assert_no_row_is_wrong();
}

/// A test returns nothing, so nobody takes the failure.
#[test]
fn a_test_takes_no_question_mark() {
    assert_errors(
        &[TEST],
        vec![
            ("List<Note> x = «listNotes()?»", says(T019::InTest {})),
            ("Note x = «openNote(\"1\")?»", says(T019::InTest {})),
            ("Note x = «noteOf(\"1\", \"a\")?»", says(T019::InTest {})),
            ("«clearNotes()?»", says(T019::InTest {})),
            // A value without an `Err`: there's nothing to compare, and nothing for `.orBug` to take out.
            (
                "List<Note> x = «db.notes.all()?»",
                says(T019::OnPlainValue {
                    found: "List<Note>",
                }),
            ),
            (
                "Note x = «openNote(\"1\").orBug(\"it's there\")?»",
                says(T019::OnPlainValue { found: "Note" }),
            ),
        ],
    );
}

#[test]
fn a_question_mark_needs_a_function_that_can_return_the_err() {
    let bodies = [
        Body {
            path: "lib/a.lr",
            item: "a",
            source: "function void a() {\n  HERE\n}\n",
        },
        Body {
            path: "lib/a.test.lr",
            item: "a",
            source: "function void a() {\n  HERE\n}\ntest \"a note\" { a() }\n",
        },
    ];
    assert_errors(
        &bodies,
        vec![(
            "Note x = «openNote(\"1\")?»",
            says(T019::OutsideResultFn {}),
        )],
    );
}

#[test]
fn a_result_is_never_dropped() {
    let mut table = Table::default();
    let rows = vec![
        ("«saveNote(\"a\")»", says(T017::DroppedResult {})),
        ("«noteOf(\"1\", \"a\")»", says(T017::DroppedResult {})),
    ];
    table.errors(&[EXPOSED, TEST], rows);
    table.errors(
        &[TEST],
        vec![
            // The failure of a call that gives nothing.
            ("«clearNotes()»", says(T017::DroppedResult {})),
            ("«listNotes()»", says(T017::DroppedResult {})),
        ],
    );
    table.assert_no_row_is_wrong();
}

#[test]
#[ignore = "waits for the types of handlers in markup"]
fn a_result_is_never_dropped_in_a_handler() {
    let mut table = Table::default();
    table.errors(
        &[HANDLER],
        vec![("«noteOf(\"1\", \"a\")»", says(T017::DroppedResult {}))],
    );
    // As all that a handler does.
    table.errors(
        &[COMPONENT],
        vec![(
            "<button on:click=@{() => «noteOf(\"1\", \"a\")»}>a</button>",
            says(T017::DroppedResult {}),
        )],
    );
    table.assert_no_row_is_wrong();
}
