//! How each body gets at the value: `await` and `match` for a live one, `?`, `match` and `.orBug` for a call that's
//! waited for, `match`, `==` and `.orBug` in a test.

use laros_db::{ItemId, body};
use laros_hir::Expr;
use laros_types::{PlainTrySite, print_ty};

use super::{Body, COMPONENT, EXPOSED, HANDLER, TEST, Table, assert_no_row_is_wrong, assert_types};
use crate::{infer_named, item_key, make_db, render_diags};

const PAGE: Body = Body {
    path: "routes/a/page.lr",
    item: "A",
    source: "Note one = Note { id: \"n\", text: \"t\" }\npage A() {\n  HERE\n  <p>a</p>\n}\n",
};

#[test]
fn await_gives_what_a_live_value_holds() {
    let mut table = Table::default();
    table.types(
        &[COMPONENT, PAGE],
        &[
            (
                "derived List<Note> x = await listNotes()",
                &[
                    "listNotes(): Async<List<Note>>",
                    "await listNotes(): List<Note>",
                ],
            ),
            (
                "derived Note? x = await findNote(\"1\")",
                &[
                    "\"1\": string",
                    "findNote(\"1\"): Async<Note?>",
                    "await findNote(\"1\"): Note?",
                ],
            ),
            // Its own errors go where the platform's go, to the nearest boundary.
            (
                "derived Note x = await openNote(one.id)",
                &[
                    "one: Note",
                    "one.id: string",
                    "openNote(one.id): Async<Note, NoteError>",
                    "await openNote(one.id): Note",
                ],
            ),
            (
                "derived number x = await countWords()",
                &[
                    "countWords(): Async<number, never, Progress>",
                    "await countWords(): number",
                ],
            ),
            (
                "derived List<Note> x = await searchNotes(\"a\")",
                &[
                    "\"a\": string",
                    "searchNotes(\"a\"): Async<List<Note>>",
                    "await searchNotes(\"a\"): List<Note>",
                ],
            ),
        ],
    );
    // One that a parent has started.
    table.types(
        &[COMPONENT],
        &[(
            "derived Note x = await shown",
            &["shown: Async<Note, NoteError>", "await shown: Note"],
        )],
    );
    table.assert_no_row_is_wrong();
}

#[test]
fn a_match_on_a_live_value_has_what_each_state_holds() {
    assert_types(
        &[COMPONENT, PAGE],
        &[
            (
                "derived Async<Note, NoteError> opened = openNote(\"1\")
                 match (opened) {
                   Pending => <p>wait</p>
                   Failed(App(Taken(by))) => <p>@{by}</p>
                   Failed(App(Empty)) => <p>empty</p>
                   Failed(e) => raise e
                   Done(note) => <p>@{note.text}</p>
                 }",
                &[
                    "\"1\": string",
                    "openNote(\"1\"): Async<Note, NoteError>",
                    "opened: Async<Note, NoteError>",
                    "<p>wait</p>: Markup",
                    "by: string",
                    "<p>@{by}</p>: Markup",
                    "<p>empty</p>: Markup",
                    "e: RequestError<NoteError>",
                    "raise e: never",
                    "note: Note",
                    "note.text: string",
                    "<p>@{note.text}</p>: Markup",
                    "match (opened) { Pending => <p>wait</p> Failed(App(Taken(by))) => <p>@{by}</p> Failed(App(Empty)) => <p>empty</p> Failed(e) => raise e Done(note) => <p>@{note.text}</p> }: Markup",
                ],
            ),
            (
                "derived Stream<string, NoteError> read = readAloud(\"1\")
                 match (read) {
                   Pending(p) => <p>@{p.partial.join(\" \")}</p>
                   Failed(e, f) => <p>@{f.partial.join(\" \")}</p>
                   Done(words) => <p>@{words.join(\" \")}</p>
                 }",
                &[
                    "\"1\": string",
                    "readAloud(\"1\"): Stream<string, NoteError>",
                    "read: Stream<string, NoteError>",
                    "p.partial: List<string>",
                    "\" \": string",
                    "p.partial.join(\" \"): string",
                    "<p>@{p.partial.join(\" \")}</p>: Markup",
                    "f.partial: List<string>",
                    "\" \": string",
                    "f.partial.join(\" \"): string",
                    "<p>@{f.partial.join(\" \")}</p>: Markup",
                    "words: List<string>",
                    "\" \": string",
                    "words.join(\" \"): string",
                    "<p>@{words.join(\" \")}</p>: Markup",
                    "match (read) { Pending(p) => <p>@{p.partial.join(\" \")}</p> Failed(e, f) => <p>@{f.partial.join(\" \")}</p> Done(words) => <p>@{words.join(\" \")}</p> }: Markup",
                ],
            ),
        ],
    );
}

#[test]
fn a_match_on_a_live_value_has_the_progress_that_its_function_reports() {
    assert_types(
        &[COMPONENT, PAGE],
        &[(
            "derived Async<number, never, Progress> counted = countWords()
                 match (counted) {
                   Pending(p) => <p>@{p.partial.percent}</p>
                   Failed(e) => raise e
                   Done(n) => <p>@{n}</p>
                 }",
            &[
                "countWords(): Async<number, never, Progress>",
                "counted: Async<number, never, Progress>",
                "p.partial: Progress",
                "p.partial.percent: number",
                "<p>@{p.partial.percent}</p>: Markup",
                "e: RequestError<never>",
                "raise e: never",
                "n: number",
                "<p>@{n}</p>: Markup",
                "match (counted) { Pending(p) => <p>@{p.partial.percent}</p> Failed(e) => raise e Done(n) => <p>@{n}</p> }: Markup",
            ],
        )],
    );
}

/// `Failed` is always the platform's failure there, so the function's own errors are arms of their own.
#[test]
fn a_match_on_a_call_that_is_waited_for_has_the_arms_of_its_value_and_failed() {
    assert_types(
        &[EXPOSED],
        &[
            (
                "string x = match (listNotes()) {
                   List<Note> all => all.first?.text ?? \"none\"
                   Failed(why) => if (why is GaveUp) \"late\" else \"gone\"
                 }",
                &[
                    "listNotes(): List<Note>",
                    "all: List<Note>",
                    "all.first: Note?",
                    "all.first?.text: string?",
                    "\"none\": string",
                    "all.first?.text ?? \"none\": string",
                    "why: RequestError<never>",
                    "why is GaveUp: boolean",
                    "\"late\": string",
                    "\"gone\": string",
                    "if (why is GaveUp) \"late\" else \"gone\": string",
                    "match (listNotes()) { List<Note> all => all.first?.text ?? \"none\" Failed(why) => if (why is GaveUp) \"late\" else \"gone\" }: string",
                ],
            ),
            (
                "string x = match (findNote(\"1\")) { null => \"none\"; Note found => found.text; Failed => raise }",
                &[
                    "\"1\": string",
                    "findNote(\"1\"): Note?",
                    "\"none\": string",
                    "found: Note",
                    "found.text: string",
                    "raise: never",
                    "match (findNote(\"1\")) { null => \"none\"; Note found => found.text; Failed => raise }: string",
                ],
            ),
            (
                "string x = match (openNote(\"1\")) {
                   Ok(note) => note.text
                   Err(Taken(by)) => by
                   Err(Empty) => \"none\"
                   Failed(GaveUp(Timeout)) => \"late\"
                   Failed => raise
                 }",
                &[
                    "\"1\": string",
                    "openNote(\"1\"): Result<Note, NoteError>",
                    "note: Note",
                    "note.text: string",
                    "by: string",
                    "\"none\": string",
                    "\"late\": string",
                    "raise: never",
                    "match (openNote(\"1\")) { Ok(note) => note.text Err(Taken(by)) => by Err(Empty) => \"none\" Failed(GaveUp(Timeout)) => \"late\" Failed => raise }: string",
                ],
            ),
        ],
    );
}

#[test]
fn a_test_looks_into_the_result_of_its_call() {
    assert_types(
        &[TEST],
        &[
            (
                "assert listNotes() == Ok([one])",
                &[
                    "listNotes(): Result<List<Note>, RequestError<never>>",
                    "one: Note",
                    "[one]: List<Note>",
                    "Ok([one]): Result<List<Note>, RequestError<never>>",
                    "listNotes() == Ok([one]): boolean",
                ],
            ),
            (
                "assert openNote(\"1\") == Err(App(Empty))",
                &[
                    "\"1\": string",
                    "openNote(\"1\"): Result<Note, RequestError<NoteError>>",
                    "Empty: NoteError",
                    "App(Empty): RequestError<NoteError>",
                    "Err(App(Empty)): Result<Note, RequestError<NoteError>>",
                    "openNote(\"1\") == Err(App(Empty)): boolean",
                ],
            ),
            (
                "assert clearNotes() == Err(Denied(Forbidden))",
                &[
                    "clearNotes(): Result<void, RequestError<never>>",
                    "Forbidden: Denial",
                    "Denied(Forbidden): RequestError<never>",
                    "Err(Denied(Forbidden)): Result<void, RequestError<never>>",
                    "clearNotes() == Err(Denied(Forbidden)): boolean",
                ],
            ),
            (
                "Note x = openNote(\"1\").orBug(\"it's there\")",
                &[
                    "\"1\": string",
                    "openNote(\"1\"): Result<Note, RequestError<NoteError>>",
                    "\"it's there\": string",
                    "openNote(\"1\").orBug(\"it's there\"): Note",
                ],
            ),
        ],
    );
}

#[test]
fn a_test_asks_which_failure_it_is() {
    assert_types(
        &[TEST],
        &[(
            "string x = match (openNote(\"1\")) {
                   Ok(note) => note.text
                   Err(App(Taken(by))) => by
                   Err(App(Empty)) => \"empty\"
                   Err(e) => if (e is Bug) \"bug\" else \"no\"
                 }",
            &[
                "\"1\": string",
                "openNote(\"1\"): Result<Note, RequestError<NoteError>>",
                "note: Note",
                "note.text: string",
                "by: string",
                "\"empty\": string",
                "e: RequestError<NoteError>",
                "e is Bug: boolean",
                "\"bug\": string",
                "\"no\": string",
                "if (e is Bug) \"bug\" else \"no\": string",
                "match (openNote(\"1\")) { Ok(note) => note.text Err(App(Taken(by))) => by Err(App(Empty)) => \"empty\" Err(e) => if (e is Bug) \"bug\" else \"no\" }: string",
            ],
        )],
    );
}

/// A helper in a test's file can return a `Result`, so it can pass the error on.
#[test]
fn a_helper_of_a_test_passes_an_error_on() {
    let helper = Body {
        path: "lib/a.test.lr",
        item: "a",
        source: "function Result<Note, RequestError<NoteError>> a() {\n  HERE\n  return Ok(x)\n}\ntest \"a note\" { assert a() is Ok }\n",
    };
    assert_types(
        &[helper],
        &[(
            "Note x = openNote(\"1\")?",
            &[
                "\"1\": string",
                "openNote(\"1\"): Result<Note, RequestError<NoteError>>",
                "openNote(\"1\")?: Note",
                "x: Note",
            ],
        )],
    );
}

#[test]
fn a_call_that_does_something_may_stand_alone() {
    let mut table = Table::default();
    table.types(
        &[EXPOSED],
        &[
            (
                "saveNote(\"a\")?",
                &[
                    "\"a\": string",
                    "saveNote(\"a\"): Result<Note, NoteError>",
                    "saveNote(\"a\")?: Note",
                ],
            ),
            (
                "saveNote(\"a\").orBug(\"it has text\")?",
                &[
                    "\"a\": string",
                    "saveNote(\"a\"): Result<Note, NoteError>",
                    "\"it has text\": string",
                    "saveNote(\"a\").orBug(\"it has text\"): Note",
                    "saveNote(\"a\").orBug(\"it has text\")?: Note",
                ],
            ),
        ],
    );
    table.types(
        &[TEST],
        &[
            (
                "saveNote(\"a\").orBug(\"it has text\")",
                &[
                    "\"a\": string",
                    "saveNote(\"a\"): Result<Note, RequestError<NoteError>>",
                    "\"it has text\": string",
                    "saveNote(\"a\").orBug(\"it has text\"): Note",
                ],
            ),
            (
                "clearNotes().orBug(\"nothing is locked\")",
                &[
                    "clearNotes(): Result<void, RequestError<never>>",
                    "\"nothing is locked\": string",
                    "clearNotes().orBug(\"nothing is locked\"): void",
                ],
            ),
        ],
    );
    // A handler starts a read, and leaves it to whoever shows it.
    table.types(
        &[HANDLER],
        &[("listNotes()", &["listNotes(): Async<List<Note>>"])],
    );
    table.assert_no_row_is_wrong();
}

/// Whether such a call can fail at all is known only once every function is. Until then, `infer` keeps each `?` that
/// has no `Err` to return, with the type of the value in front of it.
#[test]
fn a_question_mark_behind_a_plain_value_is_kept_for_later() {
    let rows: [(&str, &[&str]); 7] = [
        ("List<Note> x = listNotes()?", &["List<Note>"]),
        ("Note? x = findNote(\"1\")?", &["Note?"]),
        ("clearNotes()?", &["void"]),
        ("number x = listNotes().length?", &["number"]),
        ("List<Note> x = db.notes.all()?", &["List<Note>"]),
        ("Note x = openNote(\"1\").orBug(\"it's there\")?", &["Note"]),
        // This one returns an `Err`, and so has its meaning already.
        ("Note x = openNote(\"1\")?", &[]),
    ];
    let mut wrong = Vec::new();
    for (line, values) in rows {
        let source = EXPOSED.source(line);
        let mut files = super::project::FILES.to_vec();
        files.push((EXPOSED.path, &source));
        let db = make_db(&files);
        let key = item_key(&db, EXPOSED.path, EXPOSED.item);
        let body = body(&db, ItemId::new(&db, key));
        let result = infer_named(&db, EXPOSED.path, EXPOSED.item);
        let is_its_operand = |site: &PlainTrySite| matches!(body.exprs[site.try_expr], Expr::Try(e) if e == site.operand_expr);
        assert!(
            result.block.plain_try_sites.iter().all(is_its_operand),
            "{line}"
        );
        let types = result
            .block
            .plain_try_sites
            .iter()
            .map(|s| print_ty(&s.value_ty));
        let kept: Vec<String> = types.map(Into::into).collect();
        let errors = render_diags(&db, &result.diagnostics);
        if kept != values || !errors.is_empty() {
            wrong.push(format!(
                "`{line}`\n  keeps {kept:?}, with the errors {errors:#?}"
            ));
        }
    }
    assert_no_row_is_wrong(rows.len(), &wrong);
}
