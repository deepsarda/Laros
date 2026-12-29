//! The same calls from every kind of body.

use super::{Body, COMPONENT, EXPOSED, HANDLER, TEST, assert_types};

/// Bodies on the server where calls are waited for.
const ON_THE_SERVER: &[Body] = &[
    EXPOSED,
    Body {
        path: "routes/a.server.lr",
        item: "a",
        source: "function void a(Note one) {\n  HERE\n}\n",
    },
    Body {
        path: "routes/a.server.lr",
        item: "a",
        source: "export function void a(Note one) {\n  HERE\n}\n",
    },
    // A job.
    Body {
        path: "jobs/a.server.lr",
        item: "daily",
        source: "Note one = Note { id: \"n\", text: \"t\" }\n@schedule(\"0 7 * * *\")\nfunction void daily() {\n  HERE\n}\n",
    },
];

/// Lambdas, which have the kind of the body around them. A failure inside goes on to the call that has the lambda.
const LAMBDAS: &[Body] = &[
    Body {
        path: "routes/a.server.lr",
        item: "a",
        source: "function void a(List<Note> notes) {\n  notes.forEach((Note one) => {\n    HERE\n  })?\n}\n",
    },
    Body {
        path: "lib/a.lr",
        item: "a",
        source: "function void a(List<Note> notes) {\n  notes.forEach((Note one) => {\n    HERE\n  })?\n}\n",
    },
];

/// Top-level functions of other files, whose calls are waited for too.
const TOP_LEVEL: &[Body] = &[
    Body {
        path: "lib/a.lr",
        item: "a",
        source: "function void a(Note one) {\n  HERE\n}\n",
    },
    Body {
        path: "lib/a.client.lr",
        item: "a",
        source: "export function void a(Note one) {\n  HERE\n}\n",
    },
    Body {
        path: "ui/a.component.lr",
        item: "a",
        source: "function void a(Note one) {\n  HERE\n}\ncomponent A() { <p>a</p> }\n",
    },
    Body {
        path: "routes/a/page.lr",
        item: "a",
        source: "function void a(Note one) {\n  HERE\n}\npage A() { <p>a</p> }\n",
    },
];

/// Tasks: what an action runs.
const TASKS: &[Body] = &[
    Body {
        path: "ui/a.component.lr",
        item: "A",
        source: "component A(Note one) {\n  Action<void, void> run = action(() => {\n    HERE\n  })\n  <p>a</p>\n}\n",
    },
    // The name of a function of the same body.
    Body {
        path: "ui/a.component.lr",
        item: "A",
        source: "component A(Note one) {\n  function void load() {\n    HERE\n  }\n  Action<void, void> run = action(load)\n  <p>a</p>\n}\n",
    },
];

/// Bodies with a lifetime, where a read may be a constant.
const INITIALIZERS: &[Body] = &[
    COMPONENT,
    Body {
        path: "routes/a/page.lr",
        item: "A",
        source: "Note one = Note { id: \"n\", text: \"t\" }\npage A() {\n  HERE\n  <p>a</p>\n}\n",
    },
    Body {
        path: "routes/a/layout.lr",
        item: "A",
        source: "Note one = Note { id: \"n\", text: \"t\" }\nlayout A(Markup children) {\n  HERE\n  children\n}\n",
    },
    Body {
        path: "lib/a.store.lr",
        item: "A",
        source: "Note one = Note { id: \"n\", text: \"t\" }\nstore A {\n  HERE\n}\n",
    },
];

/// Code with a lifetime that runs after its body has started.
const LATER: &[Body] = &[
    HANDLER,
    // A function of the body that isn't a task.
    Body {
        path: "ui/a.component.lr",
        item: "A",
        source: "component A(Note one) {\n  function void again() {\n    HERE\n  }\n  <button on:click=@{() => again()}>a</button>\n}\n",
    },
    Body {
        path: "ui/a.component.lr",
        item: "A",
        source: "component A(Note one) {\n  every(5s) {\n    HERE\n  }\n  <p>a</p>\n}\n",
    },
    // What an action does when it's done.
    Body {
        path: "ui/a.component.lr",
        item: "A",
        source: "component A(Note one) {\n  Action<void, void> run = action(clearNotes, onDone: () => {\n    HERE\n  })\n  <p>a</p>\n}\n",
    },
    // A handler in a function whose own calls are waited for.
    Body {
        path: "ui/a.component.lr",
        item: "again",
        source: "function Markup again(Note one) {\n  return <button on:click=@{() => {\n    HERE\n  }}>a</button>\n}\ncomponent A(Note one) { again(one) }\n",
    },
];

const IN_TESTS: &[Body] = &[
    TEST,
    // A helper in a test's file.
    Body {
        path: "lib/a.test.lr",
        item: "a",
        source: "function void a(Note one) {\n  HERE\n}\ntest \"a note\" { a(Note { id: \"n\", text: \"t\" }) }\n",
    },
    // A test beside the code it's about.
    Body {
        path: "lib/a.lr",
        item: "a note",
        source: "test \"a note\" {\n  Note one = Note { id: \"n\", text: \"t\" }\n  HERE\n}\n",
    },
    // A lambda in a test.
    Body {
        path: "lib/a.test.lr",
        item: "a note",
        source: "test \"a note\" {\n  [Note { id: \"n\", text: \"t\" }].forEach((Note one) => {\n    HERE\n  })\n}\n",
    },
];

fn all(groups: &[&[Body]]) -> Vec<Body> {
    groups.concat()
}

#[test]
fn a_server_function_gives_its_value_where_calls_are_waited_for() {
    assert_types(
        &all(&[ON_THE_SERVER, TOP_LEVEL, TASKS, LAMBDAS]),
        &[
            (
                "List<Note> x = listNotes()?",
                &["listNotes(): List<Note>", "listNotes()?: List<Note>"],
            ),
            (
                "Note? x = findNote(one.id)?",
                &[
                    "one: Note",
                    "one.id: string",
                    "findNote(one.id): Note?",
                    "findNote(one.id)?: Note?",
                ],
            ),
            (
                "Note x = openNote(\"1\").orBug(\"it's there\")?",
                &[
                    "\"1\": string",
                    "openNote(\"1\"): Result<Note, NoteError>",
                    "\"it's there\": string",
                    "openNote(\"1\").orBug(\"it's there\"): Note",
                    "openNote(\"1\").orBug(\"it's there\")?: Note",
                ],
            ),
            (
                "clearNotes()?",
                &["clearNotes(): void", "clearNotes()?: void"],
            ),
            // What it reports has no reader here.
            (
                "number x = countWords()?",
                &["countWords(): number", "countWords()?: number"],
            ),
            // A handle on what's still coming, for one `for`.
            (
                "Stream<string, NoteError> x = readAloud(\"1\")",
                &[
                    "\"1\": string",
                    "readAloud(\"1\"): Stream<string, NoteError>",
                ],
            ),
        ],
    );
}

#[test]
fn a_function_that_only_the_server_calls_gives_its_value() {
    assert_types(
        ON_THE_SERVER,
        &[
            (
                "number x = countNotes()?",
                &["countNotes(): number", "countNotes()?: number"],
            ),
            (
                "List<Note> x = db.notes.all()?",
                &["db.notes.all(): List<Note>", "db.notes.all()?: List<Note>"],
            ),
            (
                "Note? x = db.notes.byId(\"1\")?",
                &[
                    "\"1\": string",
                    "db.notes.byId(\"1\"): Note?",
                    "db.notes.byId(\"1\")?: Note?",
                ],
            ),
            (
                "Note x = db.notes.add(one).orBug(\"it's new\")?",
                &[
                    "one: Note",
                    "db.notes.add(one): Result<Note, Conflict>",
                    "\"it's new\": string",
                    "db.notes.add(one).orBug(\"it's new\"): Note",
                    "db.notes.add(one).orBug(\"it's new\")?: Note",
                ],
            ),
        ],
    );
}

#[test]
fn a_function_of_the_database_gives_its_value_to_another() {
    let tags = Body {
        path: "db/tags.lr",
        item: "a",
        source: "tag Tags\n@reads(Tags)\nfunction number a() {\n  HERE\n  return 1\n}\n",
    };
    assert_types(
        &[tags],
        &[(
            "List<Note> x = db.notes.all()?",
            &["db.notes.all(): List<Note>", "db.notes.all()?: List<Note>"],
        )],
    );
}

#[test]
fn a_function_that_runs_in_the_browser_gives_its_value_to_a_task() {
    let mut browser = TASKS.to_vec();
    browser.push(TOP_LEVEL[1]);
    assert_types(
        &browser,
        &[
            ("string x = nickname()", &["nickname(): string"]),
            (
                "copyText(\"a\").orBug(\"it may copy\")?",
                &[
                    "\"a\": string",
                    "copyText(\"a\"): Result<void, JsError>",
                    "\"it may copy\": string",
                    "copyText(\"a\").orBug(\"it may copy\"): void",
                    "copyText(\"a\").orBug(\"it may copy\")?: void",
                ],
            ),
            (
                "List<Note> x = searchNotes(\"a\")?",
                &[
                    "\"a\": string",
                    "searchNotes(\"a\"): List<Note>",
                    "searchNotes(\"a\")?: List<Note>",
                ],
            ),
            (
                "Note x = readNote(\"a\").orBug(\"it has text\")?",
                &[
                    "\"a\": string",
                    "readNote(\"a\"): Result<Note, NoteError>",
                    "\"it has text\": string",
                    "readNote(\"a\").orBug(\"it has text\"): Note",
                    "readNote(\"a\").orBug(\"it has text\")?: Note",
                ],
            ),
        ],
    );
}

#[test]
fn a_read_gives_a_live_value_to_a_body_with_a_lifetime() {
    assert_types(
        &all(&[INITIALIZERS, LATER]),
        &[
            (
                "Async<List<Note>> x = listNotes()",
                &["listNotes(): Async<List<Note>>"],
            ),
            (
                "Async<Note?> x = findNote(\"1\")",
                &["\"1\": string", "findNote(\"1\"): Async<Note?>"],
            ),
            (
                "Async<Note, NoteError> x = openNote(\"1\")",
                &["\"1\": string", "openNote(\"1\"): Async<Note, NoteError>"],
            ),
            (
                "Async<number, never, Progress> x = countWords()",
                &["countWords(): Async<number, never, Progress>"],
            ),
            (
                "Stream<string, NoteError> x = readAloud(\"1\")",
                &[
                    "\"1\": string",
                    "readAloud(\"1\"): Stream<string, NoteError>",
                ],
            ),
        ],
    );
}

#[test]
fn a_function_of_a_worker_gives_a_live_value_to_a_body_with_a_lifetime() {
    assert_types(
        &all(&[INITIALIZERS, LATER]),
        &[
            (
                "Async<List<Note>> x = searchNotes(\"a\")",
                &["\"a\": string", "searchNotes(\"a\"): Async<List<Note>>"],
            ),
            (
                "Async<Note, NoteError> x = readNote(\"a\")",
                &["\"a\": string", "readNote(\"a\"): Async<Note, NoteError>"],
            ),
        ],
    );
}

#[test]
fn a_read_that_depends_on_what_changes_is_live_too() {
    assert_types(
        INITIALIZERS,
        &[
            (
                "derived Async<List<Note>> x = listNotes()",
                &["listNotes(): Async<List<Note>>"],
            ),
            (
                "derived Async<Note, NoteError> x = openNote(one.id)",
                &[
                    "one: Note",
                    "one.id: string",
                    "openNote(one.id): Async<Note, NoteError>",
                ],
            ),
        ],
    );
}

#[test]
fn a_call_from_a_test_arrives_like_the_browsers() {
    assert_types(
        IN_TESTS,
        &[
            (
                "Result<List<Note>, RequestError<never>> x = listNotes()",
                &["listNotes(): Result<List<Note>, RequestError<never>>"],
            ),
            (
                "Result<Note?, RequestError<never>> x = findNote(\"1\")",
                &[
                    "\"1\": string",
                    "findNote(\"1\"): Result<Note?, RequestError<never>>",
                ],
            ),
            (
                "Result<Note, RequestError<NoteError>> x = openNote(\"1\")",
                &[
                    "\"1\": string",
                    "openNote(\"1\"): Result<Note, RequestError<NoteError>>",
                ],
            ),
            (
                "Result<void, RequestError<never>> x = clearNotes()",
                &["clearNotes(): Result<void, RequestError<never>>"],
            ),
            (
                "Result<number, RequestError<never>> x = countWords()",
                &["countWords(): Result<number, RequestError<never>>"],
            ),
            // The test waits for the end, and has every chunk.
            (
                "Result<List<string>, RequestError<NoteError>> x = readAloud(\"1\")",
                &[
                    "\"1\": string",
                    "readAloud(\"1\"): Result<List<string>, RequestError<NoteError>>",
                ],
            ),
        ],
    );
}

#[test]
fn every_other_function_gives_a_test_its_value() {
    assert_types(
        IN_TESTS,
        &[
            // The platform's failure is the test's own.
            ("number x = countNotes()", &["countNotes(): number"]),
            (
                "List<Note> x = db.notes.all()",
                &["db.notes.all(): List<Note>"],
            ),
            (
                "Result<Note, Conflict> x = db.notes.add(one)",
                &["one: Note", "db.notes.add(one): Result<Note, Conflict>"],
            ),
            ("db.notes.clear()", &["db.notes.clear(): void"]),
            (
                "List<Note> x = searchNotes(\"a\")",
                &["\"a\": string", "searchNotes(\"a\"): List<Note>"],
            ),
            (
                "Result<Note, NoteError> x = readNote(\"a\")",
                &["\"a\": string", "readNote(\"a\"): Result<Note, NoteError>"],
            ),
        ],
    );
}

#[test]
fn a_plain_function_gives_the_same_everywhere() {
    assert_types(
        &all(&[
            ON_THE_SERVER,
            TOP_LEVEL,
            TASKS,
            INITIALIZERS,
            LATER,
            IN_TESTS,
        ]),
        &[
            (
                "string x = titleOf(one)",
                &["one: Note", "titleOf(one): string"],
            ),
            (
                "Result<Note, NoteError> x = noteOf(\"1\", \"a\")",
                &[
                    "\"1\": string",
                    "\"a\": string",
                    "noteOf(\"1\", \"a\"): Result<Note, NoteError>",
                ],
            ),
        ],
    );
}
