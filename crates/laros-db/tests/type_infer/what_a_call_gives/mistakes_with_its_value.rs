//! A live value or a `Result` used as if it were what it holds, and `?` or `await` where neither has a meaning.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T014, T017, T018, T019};

use super::{Body, COMPONENT, EXPOSED, HANDLER, TEST, Table, assert_errors};
use crate::programs::{Says, does_not_fit};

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
    says(does_not_fit(found, expected))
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
            ("derived Note x = «shown»", not_here_yet("Note")),
            // A worker's.
            (
                "List<Note> x = «searchNotes(\"a\")»",
                not_here_yet("List<Note>"),
            ),
            // An argument.
            ("derived string x = titleOf(«shown»)", not_here_yet("Note")),
            // In front of a member of the value.
            (
                "number x = «listNotes()».length",
                not_here_yet("List<Note>"),
            ),
            ("<p>@{«shown».text}</p>", not_here_yet("Note")),
            // In front of a fallback, which is only for a `null`.
            (
                "List<Note> x = «listNotes()» ?? []",
                not_here_yet("List<Note>"),
            ),
            // What a loop goes over.
            (
                "<ul>@for (Note note of «listNotes()»; key note.id) { <li>@{note.text}</li> }</ul>",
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
                "derived string x = «shown.title»",
                says(T014::FieldNotOnLive {
                    r#type: "Async<Note, NoteError>",
                    name: "title",
                }),
            ),
        ],
    );
}

/// "`is` on a live value is a plain test, and **never narrows**. Only `match` unpacks a live value" (Language
/// specification → Expressions → is, rule 7).
#[test]
fn a_test_with_is_gets_nothing_out_of_a_live_value() {
    let value_of = |r#type| {
        let name = "value";
        says(T014::FieldNotOnLive { r#type, name })
    };
    assert_errors(
        &[COMPONENT],
        vec![
            (
                "derived boolean x = shown is Done && «shown.value».text == \"a\"",
                value_of("Async<Note, NoteError>"),
            ),
            (
                "derived boolean x = match (shown) { Done(value) => value.text == \"a\"; Pending | Failed => false }",
                vec![],
            ),
            (
                "function string first() {\n  if (shown is Done) { return «shown.value».text }\n  return \"\"\n}",
                value_of("Async<Note, NoteError>"),
            ),
            (
                "function string first() { return match (shown) { Done(value) => value.text; Pending | Failed => \"\" } }",
                vec![],
            ),
            (
                "Stream<string, NoteError> words = readAloud(\"1\")\nderived boolean x = words is Done && «words.value».isEmpty",
                value_of("Stream<string, NoteError>"),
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
                "for (Note note of «listNotes()») { log.info(\"seen\", text: note.text) }",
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

/// Neither `!= null` nor `.length > 0`, which the ordinary error proposes, works on a `Result` or a read.
#[test]
fn a_result_or_a_read_as_a_condition_says_how_to_get_at_its_value() {
    let function = Body {
        path: "lib/a.lr",
        item: "a",
        source: "\
function Result<number, string> count() { return Ok(1) }
function Result<boolean, string> isOpen() { return Ok(true) }
function Result<number, string> a() {
  HERE
  return Ok(1)
}
",
    };
    let component = Body {
        path: "ui/a.component.lr",
        item: "A",
        source: "\
function Result<boolean, string> isOpen() { return Ok(true) }
component A(Async<boolean> open) {
  HERE
}
",
    };
    let mut table = Table::default();
    table.errors(
        &[function],
        vec![
            (
                "if («count()») { log.info(\"x\") }",
                still_in_result("number"),
            ),
            (
                "if («isOpen()») { log.info(\"x\") }",
                still_in_result("boolean"),
            ),
            (
                "string word = if («isOpen()») \"yes\" else \"no\"",
                still_in_result("boolean"),
            ),
        ],
    );
    table.types(
        &[function],
        &[
            (
                "if (count()? > 0) { log.info(\"x\") }",
                &[
                    "count(): Result<number, string>",
                    "count()?: number",
                    "0: number",
                    "count()? > 0: boolean",
                    "log: no type",
                    "\"x\": string",
                    "log.info(\"x\"): void",
                ],
            ),
            (
                "string word = if (isOpen()?) \"yes\" else \"no\"",
                &[
                    "isOpen(): Result<boolean, string>",
                    "isOpen()?: boolean",
                    "\"yes\": string",
                    "\"no\": string",
                    "if (isOpen()?) \"yes\" else \"no\": string",
                ],
            ),
        ],
    );
    table.errors(
        &[component],
        vec![
            (
                "<p>@if («isOpen()») { <b>a</b> }</p>",
                still_in_result("boolean"),
            ),
            ("<p>@if («open») { <b>a</b> }</p>", not_here_yet("boolean")),
            ("if («open») { <b>a</b> }", not_here_yet("boolean")),
        ],
    );
    table.types(
        &[component],
        &[
            (
                "match (isOpen()) {\n  Ok(yes) => if (yes) { <b>a</b> }\n  Err(_) => nothing\n}",
                &[
                    "isOpen(): Result<boolean, string>",
                    "yes: boolean",
                    "nothing: Markup",
                    "match (isOpen()) { Ok(yes) => if (yes) { <b>a</b> } Err(_) => nothing }: Markup",
                ],
            ),
            (
                "match (open) {\n  Pending => nothing\n  Failed => raise\n  Done(yes) => if (yes) { <b>a</b> }\n}",
                &[
                    "open: Async<boolean>",
                    "nothing: Markup",
                    "raise: never",
                    "yes: boolean",
                    "match (open) { Pending => nothing Failed => raise Done(yes) => if (yes) { <b>a</b> } }: Markup",
                ],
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
    table.errors(
        &[EXPOSED],
        vec![
            ("«saveNote(\"a\")»", says(T017::DroppedResult {})),
            ("«noteOf(\"1\", \"a\")»", says(T017::DroppedResult {})),
        ],
    );
    // A test has no caller that would take the error.
    table.errors(
        &[TEST],
        vec![
            ("«saveNote(\"a\")»", says(T017::DroppedWithoutCaller {})),
            (
                "«noteOf(\"1\", \"a\")»",
                says(T017::DroppedWithoutCaller {}),
            ),
            // The failure of a call that gives nothing.
            ("«clearNotes()»", says(T017::DroppedWithoutCaller {})),
            ("«listNotes()»", says(T017::DroppedWithoutCaller {})),
        ],
    );
    table.assert_no_row_is_wrong();
}
