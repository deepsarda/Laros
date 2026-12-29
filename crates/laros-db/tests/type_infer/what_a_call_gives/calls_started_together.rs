//! `Async.all` and `Async.settled` (Language specification → Expressions → Calls in server code, under "Starting calls
//! together", and Types → Live types, under "Combining reads").

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T010, T015, T017, T018, T019};

use super::{Body, COMPONENT, TEST, assert_errors, assert_types};
use crate::programs::Says;

const SERVER: Body = Body {
    path: "routes/a.server.lr",
    item: "a",
    source: "@public\nexpose function Result<Note, NoteError> a(Note one, List<Note> notes, List<string> ids, List<List<Note>> groups) {\n  HERE\n  return Ok(one)\n}\n",
};

/// A function whose own `?` can only pass on a failure of the platform.
const WITHOUT_AN_ERROR: Body = Body {
    path: "routes/a.server.lr",
    item: "a",
    source: "@public\nexpose function number a(List<string> ids) {\n  HERE\n  return 1\n}\n",
};

const IN_THE_BROWSER: Body = Body {
    path: "lib/a.client.lr",
    item: "a",
    source: "export function void a(List<string> ids) {\n  HERE\n}\n",
};

const STREAM: Body = Body {
    path: "routes/a.server.lr",
    item: "a",
    source: "@public\nexpose function Stream<string> a(List<string> ids) {\n  HERE\n  send(\"c\")\n}\n",
};

fn says(message: impl Into<Message>) -> Vec<Says> {
    vec![Says::Sentence(message.into())]
}

/// The same sentence at two places.
fn twice(message: impl Fn() -> Message) -> Vec<Says> {
    vec![Says::Sentence(message()), Says::Sentence(message())]
}

#[test]
fn async_all_gives_a_list_of_what_each_call_gives_on_its_own_line() {
    assert_types(
        &[SERVER],
        &[
            (
                "List<Note> x = Async.all(saveNote(\"a\")?, openNote(\"b\")?)",
                &[
                    "\"a\": string",
                    "saveNote(\"a\"): Result<Note, NoteError>",
                    "saveNote(\"a\")?: Note",
                    "\"b\": string",
                    "openNote(\"b\"): Result<Note, NoteError>",
                    "openNote(\"b\")?: Note",
                    "Async.all(saveNote(\"a\")?, openNote(\"b\")?): List<Note>",
                ],
            ),
            (
                "List<Note> x = Async.all(notes, (Note note) => saveNote(note.text)?)",
                &[
                    "notes: List<Note>",
                    "note: Note",
                    "note.text: string",
                    "saveNote(note.text): Result<Note, NoteError>",
                    "saveNote(note.text)?: Note",
                    "(Note note) => saveNote(note.text)?: (Note) => Note",
                    "Async.all(notes, (Note note) => saveNote(note.text)?): List<Note>",
                ],
            ),
            // Several steps, each with its `?`.
            (
                "List<Note> x = Async.all(ids, (string id) => {\n    clearNotes()?\n    return openNote(id)?\n  })",
                &[
                    "ids: List<string>",
                    "clearNotes(): void",
                    "clearNotes()?: void",
                    "id: string",
                    "openNote(id): Result<Note, NoteError>",
                    "openNote(id)?: Note",
                    "(string id) => { clearNotes()? return openNote(id)? }: (string) => Note",
                    "Async.all(ids, (string id) => { clearNotes()? return openNote(id)? }): List<Note>",
                ],
            ),
            // `noteOf` can fail only with its own error, so a `Result` may be kept.
            (
                "List<Result<Note, NoteError>> x = Async.all(noteOf(\"1\", \"a\"), noteOf(\"2\", \"b\"))",
                &[
                    "\"1\": string",
                    "\"a\": string",
                    "noteOf(\"1\", \"a\"): Result<Note, NoteError>",
                    "\"2\": string",
                    "\"b\": string",
                    "noteOf(\"2\", \"b\"): Result<Note, NoteError>",
                    "Async.all(noteOf(\"1\", \"a\"), noteOf(\"2\", \"b\")): List<Result<Note, NoteError>>",
                ],
            ),
            // The `?` leaves the lambda of `map`, and the one behind `map` takes the failure on.
            (
                "List<List<Note>> x = groups.map((List<Note> group) => Async.all(group, (Note note) => newestNote()?))?",
                &[
                    "groups: List<List<Note>>",
                    "group: List<Note>",
                    "newestNote(): Note",
                    "newestNote()?: Note",
                    "(Note note) => newestNote()?: (Note) => Note",
                    "Async.all(group, (Note note) => newestNote()?): List<Note>",
                    "(List<Note> group) => Async.all(group, (Note note) => newestNote()?): (List<Note>) => List<Note>",
                    "groups.map((List<Note> group) => Async.all(group, (Note note) => newestNote()?)): List<List<Note>>",
                    "groups.map((List<Note> group) => Async.all(group, (Note note) => newestNote()?))?: List<List<Note>>",
                ],
            ),
        ],
    );
    assert_types(
        &[IN_THE_BROWSER],
        &[(
            "List<List<Note>> x = Async.all(listNotes()?, listNotes()?)",
            &[
                "listNotes(): List<Note>",
                "listNotes()?: List<Note>",
                "listNotes(): List<Note>",
                "listNotes()?: List<Note>",
                "Async.all(listNotes()?, listNotes()?): List<List<Note>>",
            ],
        )],
    );
}

/// "Unless the `Async.all` stands on a line of its own and nothing keeps its value."
#[test]
fn calls_of_two_types_start_together_where_nothing_keeps_the_list() {
    assert_types(
        &[SERVER],
        &[
            (
                "Async.all(saveNote(\"a\")?, clearNotes()?)",
                &[
                    "\"a\": string",
                    "saveNote(\"a\"): Result<Note, NoteError>",
                    "saveNote(\"a\")?: Note",
                    "clearNotes(): void",
                    "clearNotes()?: void",
                    "Async.all(saveNote(\"a\")?, clearNotes()?): void",
                ],
            ),
            (
                "Async.all(ids, (string id) => { openNote(id)? })",
                &[
                    "ids: List<string>",
                    "id: string",
                    "openNote(id): Result<Note, NoteError>",
                    "openNote(id)?: Note",
                    "(string id) => { openNote(id)? }: (string) => Note",
                    "Async.all(ids, (string id) => { openNote(id)? }): void",
                ],
            ),
        ],
    );
    assert_errors(
        &[SERVER],
        vec![
            (
                "List<Note> x = «Async.all(saveNote(\"a\")?, listNotes()?)»",
                says(T010::CallsOfTwoTypes {
                    first: "Note",
                    second: "List<Note>",
                }),
            ),
            (
                "number x = «Async.all(saveNote(\"a\")?, clearNotes()?)».length",
                says(T010::CallsOfTwoTypes {
                    first: "Note",
                    second: "void",
                }),
            ),
            // The failure of each call would be lost.
            (
                "Async.all(«noteOf(\"1\", \"a\")», «noteOf(\"2\", \"b\")»)",
                twice(|| T017::DroppedResult {}.into()),
            ),
            (
                "Async.all(ids, (string id) => «openNote(id)»)",
                says(T017::DroppedResult {}),
            ),
        ],
    );
}

#[test]
fn async_settled_gives_a_result_for_each_call() {
    assert_types(
        &[SERVER],
        &[
            (
                "List<Result<Note, RequestError<NoteError>>> x = Async.settled(saveNote(\"a\"), openNote(\"b\"))",
                &[
                    "\"a\": string",
                    "saveNote(\"a\"): Result<Note, NoteError>",
                    "\"b\": string",
                    "openNote(\"b\"): Result<Note, NoteError>",
                    "Async.settled(saveNote(\"a\"), openNote(\"b\")): List<Result<Note, RequestError<NoteError>>>",
                ],
            ),
            (
                "List<Result<Note, RequestError<never>>> x = Async.settled(newestNote(), newestNote())",
                &[
                    "newestNote(): Note",
                    "newestNote(): Note",
                    "Async.settled(newestNote(), newestNote()): List<Result<Note, RequestError<never>>>",
                ],
            ),
            // One with an error of its own, and one without.
            (
                "List<Result<Note, RequestError<NoteError>>> x = Async.settled(newestNote(), openNote(\"b\"))",
                &[
                    "newestNote(): Note",
                    "\"b\": string",
                    "openNote(\"b\"): Result<Note, NoteError>",
                    "Async.settled(newestNote(), openNote(\"b\")): List<Result<Note, RequestError<NoteError>>>",
                ],
            ),
            (
                "List<Result<Note, RequestError<NoteError>>> x = Async.settled(ids, (string id) => openNote(id))",
                &[
                    "ids: List<string>",
                    "id: string",
                    "openNote(id): Result<Note, NoteError>",
                    "(string id) => openNote(id): (string) => Result<Note, NoteError>",
                    "Async.settled(ids, (string id) => openNote(id)): List<Result<Note, RequestError<NoteError>>>",
                ],
            ),
            // It holds the call that the lambda returns, and an earlier step leaves the function.
            (
                "List<Result<Note, RequestError<NoteError>>> x = Async.settled(ids, (string id) => {\n    clearNotes()?\n    return openNote(id)\n  })",
                &[
                    "ids: List<string>",
                    "clearNotes(): void",
                    "clearNotes()?: void",
                    "id: string",
                    "openNote(id): Result<Note, NoteError>",
                    "(string id) => { clearNotes()? return openNote(id) }: (string) => Result<Note, NoteError>",
                    "Async.settled(ids, (string id) => { clearNotes()? return openNote(id) }): List<Result<Note, RequestError<NoteError>>>",
                ],
            ),
        ],
    );
    assert_errors(
        &[SERVER],
        vec![
            (
                "number x = «Async.settled(openNote(\"a\"), listNotes())».length",
                says(T010::SettledOfTwoTypes {
                    first: "Note",
                    second: "List<Note>",
                }),
            ),
            (
                "number x = «Async.settled(openNote(\"a\"), addNote(one))».length",
                says(T010::CallsOfTwoErrors {
                    callee: "Async.settled",
                    first: "NoteError",
                    second: "Conflict",
                }),
            ),
            (
                "number x = Async.settled(«saveNote(\"a\")?», «openNote(\"b\")?»).length",
                twice(|| T019::InSettled {}.into()),
            ),
            (
                "number x = Async.settled(ids, (string id) => «openNote(id)?»).length",
                says(T019::InSettled {}),
            ),
            (
                "number x = Async.settled(ids, (string id) => {\n    clearNotes()?\n    return «openNote(id)?»\n  }).length",
                says(T019::InSettled {}),
            ),
            (
                "«Async.settled(saveNote(\"a\"), openNote(\"b\"))»",
                says(T017::DroppedSettled {}),
            ),
        ],
    );
}

/// "A `?` in it leaves the function, not the lambda", so it's the function's error type that counts.
#[test]
fn a_question_mark_among_calls_started_together_leaves_the_function() {
    assert_types(
        &[SERVER],
        &[(
            "Async.all(notes, (Note note) => { addNote(note).mapError((Conflict c) => Taken(\"b\"))? })",
            &[
                "notes: List<Note>",
                "note: Note",
                "addNote(note): Result<Note, Conflict>",
                "\"b\": string",
                "Taken(\"b\"): NoteError",
                "(Conflict c) => Taken(\"b\"): (Conflict) => NoteError",
                "addNote(note).mapError((Conflict c) => Taken(\"b\")): Result<Note, NoteError>",
                "addNote(note).mapError((Conflict c) => Taken(\"b\"))?: Note",
                "(Note note) => { addNote(note).mapError((Conflict c) => Taken(\"b\"))? }: (Note) => Note",
                "Async.all(notes, (Note note) => { addNote(note).mapError((Conflict c) => Taken(\"b\"))? }): void",
            ],
        )],
    );
    assert_types(
        &[WITHOUT_AN_ERROR],
        &[(
            "List<Note> x = Async.all(ids, (string id) => newestNote()?)",
            &[
                "ids: List<string>",
                "newestNote(): Note",
                "newestNote()?: Note",
                "(string id) => newestNote()?: (string) => Note",
                "Async.all(ids, (string id) => newestNote()?): List<Note>",
            ],
        )],
    );
    assert_errors(
        &[SERVER],
        vec![
            (
                "List<Note> x = Async.all(notes, (Note note) => «addNote(note)?»)",
                says(T019::ErrMismatch {
                    found: "Conflict",
                    expected: "NoteError",
                }),
            ),
            (
                "List<Note> x = «Async.all(saveNote(\"a\"), openNote(\"b\"))?»",
                says(T019::BehindAll {}),
            ),
        ],
    );
    assert_errors(
        &[WITHOUT_AN_ERROR],
        vec![
            (
                "List<Note> x = Async.all(ids, (string id) => «openNote(id)?»)",
                says(T019::OutsideResultFn {}),
            ),
            (
                "List<Note> x = Async.all(newestNote()?, «openNote(\"b\")?»)",
                says(T019::OutsideResultFn {}),
            ),
        ],
    );
}

/// "Which is a `Result<T, RequestError<E>>` for an exposed function."
#[test]
fn both_give_the_same_list_in_a_test() {
    assert_types(
        &[TEST],
        &[
            (
                "List<Result<Note, RequestError<NoteError>>> x = Async.all(saveNote(\"a\"), saveNote(\"a\"))",
                &[
                    "\"a\": string",
                    "saveNote(\"a\"): Result<Note, RequestError<NoteError>>",
                    "\"a\": string",
                    "saveNote(\"a\"): Result<Note, RequestError<NoteError>>",
                    "Async.all(saveNote(\"a\"), saveNote(\"a\")): List<Result<Note, RequestError<NoteError>>>",
                ],
            ),
            (
                "List<Result<Note, RequestError<NoteError>>> x = Async.settled(saveNote(\"a\"), saveNote(\"a\"))",
                &[
                    "\"a\": string",
                    "saveNote(\"a\"): Result<Note, RequestError<NoteError>>",
                    "\"a\": string",
                    "saveNote(\"a\"): Result<Note, RequestError<NoteError>>",
                    "Async.settled(saveNote(\"a\"), saveNote(\"a\")): List<Result<Note, RequestError<NoteError>>>",
                ],
            ),
            (
                "List<Note> x = Async.all([\"1\", \"2\"], (string id) => openNote(id).orBug(\"it's there\"))",
                &[
                    "\"1\": string",
                    "\"2\": string",
                    "[\"1\", \"2\"]: List<string>",
                    "id: string",
                    "openNote(id): Result<Note, RequestError<NoteError>>",
                    "\"it's there\": string",
                    "openNote(id).orBug(\"it's there\"): Note",
                    "(string id) => openNote(id).orBug(\"it's there\"): (string) => Note",
                    "Async.all([\"1\", \"2\"], (string id) => openNote(id).orBug(\"it's there\")): List<Note>",
                ],
            ),
        ],
    );
}

#[test]
fn async_all_of_reads_in_a_component_is_one_async() {
    assert_types(
        &[COMPONENT],
        &[
            (
                "Async<List<Note>, NoteError> x = Async.all(openNote(\"1\"), openNote(\"2\"))",
                &[
                    "\"1\": string",
                    "openNote(\"1\"): Async<Note, NoteError>",
                    "\"2\": string",
                    "openNote(\"2\"): Async<Note, NoteError>",
                    "Async.all(openNote(\"1\"), openNote(\"2\")): Async<List<Note>, NoteError>",
                ],
            ),
            (
                "Async<List<Note>> x = Async.all(newestNote(), newestNote())",
                &[
                    "newestNote(): Async<Note>",
                    "newestNote(): Async<Note>",
                    "Async.all(newestNote(), newestNote()): Async<List<Note>>",
                ],
            ),
            // One read with an error of its own, and one without.
            (
                "derived Async<List<Note>, NoteError> x = Async.all(newestNote(), shown)",
                &[
                    "newestNote(): Async<Note>",
                    "shown: Async<Note, NoteError>",
                    "Async.all(newestNote(), shown): Async<List<Note>, NoteError>",
                ],
            ),
            (
                "derived List<Note> x = await Async.all(openNote(\"1\"), openNote(\"2\"))",
                &[
                    "\"1\": string",
                    "openNote(\"1\"): Async<Note, NoteError>",
                    "\"2\": string",
                    "openNote(\"2\"): Async<Note, NoteError>",
                    "Async.all(openNote(\"1\"), openNote(\"2\")): Async<List<Note>, NoteError>",
                    "await Async.all(openNote(\"1\"), openNote(\"2\")): List<Note>",
                ],
            ),
        ],
    );
    assert_errors(
        &[COMPONENT],
        vec![
            (
                "derived List<Note> x = await «Async.all(openNote(\"1\"), listNotes())»",
                says(T010::ReadsOfTwoTypes {
                    first: "Note",
                    second: "List<Note>",
                }),
            ),
            (
                "derived List<Note> x = await «Async.all(openNote(\"1\"), addNote(one))»",
                says(T010::CallsOfTwoErrors {
                    callee: "Async.all",
                    first: "NoteError",
                    second: "Conflict",
                }),
            ),
            (
                "derived List<Note> x = await Async.all([\"1\", \"2\"], «(string id) => openNote(id)»)",
                says(T018::AllOfListInComponent {}),
            ),
            (
                "Async<List<Note>, NoteError> x = «Async.settled(openNote(\"1\"), openNote(\"2\"))»",
                says(T018::SettledInComponent {}),
            ),
        ],
    );
}

/// "Chunks sent from calls started together would arrive in whatever order they finish."
#[test]
fn a_chunk_is_not_sent_among_calls_started_together() {
    let together = || {
        T018::SendTogether {
            callee: "Async.all",
        }
        .into()
    };
    // The body has a `send` of its own behind the row.
    assert_types(
        &[STREAM],
        &[(
            "List<Note> x = Async.all(newestNote()?, newestNote()?)",
            &[
                "newestNote(): Note",
                "newestNote()?: Note",
                "newestNote(): Note",
                "newestNote()?: Note",
                "Async.all(newestNote()?, newestNote()?): List<Note>",
            ],
        )],
    );
    assert_errors(
        &[STREAM],
        vec![
            (
                "Async.all(ids, (string id) => { «send(id)» })",
                vec![Says::Sentence(together())],
            ),
            ("Async.all(«send(\"a\")», «send(\"b\")»)", twice(together)),
        ],
    );
}

#[test]
fn there_has_to_be_a_call_and_none_has_a_name() {
    assert_errors(
        &[SERVER],
        vec![
            (
                "number x = «Async.all()».length",
                says(T015::WrongArgCount {
                    callee: "Async.all",
                    expected: "at least 1 argument",
                    found: "0",
                }),
            ),
            (
                "List<Note> x = Async.all(first: «saveNote(\"a\")?»)",
                says(T015::UnknownArgName {
                    callee: "Async.all",
                    name: "first",
                }),
            ),
        ],
    );
}
