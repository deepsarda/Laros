//! `@reads` and `@writes` (API reference → 8. Data and 7. Other services): every function in `db/` has one of them,
//! and so has a function whose own body calls another service.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T035;

use crate::rows_in_a_project::assert_files;

const DATABASE: &str = "db/notes.lr";
const SERVER: &str = "notes.server.lr";
const LIBRARY: &str = "lib/notes.lr";

fn no_mark(function: &str) -> Vec<Message> {
    vec![T035::NoMark { function }.into()]
}

fn both(function: &str) -> Vec<Message> {
    vec![T035::BothMarks { function }.into()]
}

/// "Every function in `db/` must say whether it reads or writes, with `@reads` or `@writes`."
#[test]
fn a_function_in_db_says_whether_it_reads_or_writes() {
    assert_files(
        &[],
        vec![
            (
                DATABASE,
                "function List<string> «titles»() { return [] }",
                no_mark("titles"),
            ),
            (
                DATABASE,
                "@trace\nfunction void «clear»() {}",
                no_mark("clear"),
            ),
            // The one that only this file calls has one too.
            (
                DATABASE,
                "\
@reads()
function string shown(string title) { return short(title) }
function string «short»(string title) { return title.trim() }",
                no_mark("short"),
            ),
            (
                DATABASE,
                "tag Notes\n@reads(Notes) function List<string> titles() { return [] }",
                vec![],
            ),
            // "`()` means data with no tags."
            (DATABASE, "@writes()\nfunction void clear() {}", vec![]),
            // "A method in an `impl` block isn't one of these functions."
            (
                DATABASE,
                "\
record Note { string title }
impl Note { function boolean isLong() { return self.title.length > 80 } }",
                vec![],
            ),
            // A function inside a function, and one in a test.
            (
                DATABASE,
                "\
@reads()
function List<string> titles(List<string> all) {
  function string short(string title) { return title.trim() }
  return all.map(short)
}",
                vec![],
            ),
            (
                "db/notes.test.lr",
                "\
function string short(string title) { return title.trim() }
test \"a title has no spaces around it\" { assert short(\" a \") == \"a\" }",
                vec![],
            ),
            // The same functions outside `db/`.
            (
                LIBRARY,
                "function List<string> titles() { return [] }",
                vec![],
            ),
            (
                SERVER,
                "export function List<string> titles() { return [] }",
                vec![],
            ),
        ],
    );
}

/// "One of the two, never both."
#[test]
fn a_function_reads_or_writes_and_never_has_both_marks() {
    assert_files(
        &[],
        vec![
            (
                DATABASE,
                "tag Notes\n@reads(Notes) «@writes(Notes)» function void move() {}",
                both("move"),
            ),
            (
                DATABASE,
                "@writes()\n@trace\n«@reads()»\nfunction void move() {}",
                both("move"),
            ),
            (
                SERVER,
                "\
@reads() «@writes()»
function Result<string, HttpError> greeting() {
  return Ok(http.get<string>(\"https://api.example.com/hello\")?)
}",
                both("greeting"),
            ),
            // A write to two kinds of data.
            (
                DATABASE,
                "tag Notes\ntag Lists\n@writes(Notes, Lists) function void move() {}",
                vec![],
            ),
        ],
    );
}

/// "Without the attribute, it's a compile error, because Laros can't tell from an HTTP call whether it's safe to
/// retry."
#[test]
fn a_function_that_calls_a_service_says_whether_it_reads_or_writes() {
    let calls = |function, call| vec![T035::CallsAService { function, call }.into()];
    assert_files(
        &[],
        vec![
            (
                SERVER,
                "\
@public
expose function Result<string, HttpError> greeting() {
  return Ok(«http.get<string>(\"https://api.example.com/hello\")»?)
}",
                calls("greeting", "http.get"),
            ),
            (
                SERVER,
                "\
export function Result<void, HttpError> send(string text) {
  «http.post<void>(\"https://api.example.com/hello\", body: text)»?
  return Ok()
}",
                calls("send", "http.post"),
            ),
            // The body of a lambda is the function's.
            (
                SERVER,
                "\
function Result<List<string>, HttpError> all(List<string> names) {
  return Ok(Async.all(names, (string name) => «http.get<string>(\"https://api.example.com/@{name}\")»?))
}",
                calls("all", "http.get"),
            ),
            (
                SERVER,
                "\
@public @reads()
expose function Result<string, HttpError> greeting() {
  return Ok(http.get<string>(\"https://api.example.com/hello\")?)
}",
                vec![],
            ),
            // "The attribute goes on the function that makes the call", and not on the one that calls it.
            (
                SERVER,
                "\
@reads()
function Result<string, HttpError> greeting() {
  return Ok(http.get<string>(\"https://api.example.com/hello\")?)
}
@public
expose function Result<string, HttpError> shown() { return Ok(greeting()?) }",
                vec![],
            ),
        ],
    );
}
