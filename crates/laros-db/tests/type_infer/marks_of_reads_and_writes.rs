//! `@reads` and `@writes` (API reference → 8. Data and 7. Other services): every function in `db/` has one of them,
//! and so has a function whose own body calls another service. No other function has one.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T035;
use laros_diagnostics::words::{Place, row};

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
            (
                SERVER,
                "\
function Result<void, Gone> tell(PushSubscription to, PushNotification message) {
  return «push.send(to, message)»
}",
                calls("tell", "push.send"),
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

/// Functions with the right marks, which others call.
const MARKED: [(&str, &str); 2] = [
    (
        "db/lists.lr",
        "@reads()\nfunction List<string> names() { return [] }",
    ),
    (
        "lib/rates.server.lr",
        "\
@reads()
export function Result<number, HttpError> rate() {
  return Ok(http.get<number>(\"https://rates.example/latest\")?)
}
@writes()
export function Result<void, HttpError> report(number latest) {
  return http.post<void>(\"https://rates.example/reports\", body: latest)
}",
    ),
];

/// "A function that only calls `currentRate` can't repeat it: outside `db/`, `@reads` or `@writes` on a function that
/// calls no service itself is a compile error" (The Guide → Call outside services).
#[test]
fn a_mark_does_not_repeat_the_one_of_a_function_that_is_called() {
    let repeats = |function, mark, called, does| {
        let error = T035::RepeatsAMark {
            function,
            mark,
            called,
            does,
        };
        vec![error.into()]
    };
    assert_files(
        &MARKED,
        vec![
            (
                SERVER,
                "\
import { rate } from \"~/lib/rates.server\"
«@reads()»
function Result<string, HttpError> shown() { return Ok(\"@{rate()?} INR\") }",
                repeats("shown", "reads", "rate", "reads"),
            ),
            (
                SERVER,
                "\
import { rate } from \"~/lib/rates.server\"
«@writes()»
function Result<string, HttpError> shown() { return Ok(\"@{rate()?} INR\") }",
                repeats("shown", "writes", "rate", "reads"),
            ),
            // Of two, the help names the one with the same mark.
            (
                SERVER,
                "\
import { rate, report } from \"~/lib/rates.server\"
«@writes()»
function Result<void, HttpError> refresh() { return report(rate()?) }",
                repeats("refresh", "writes", "report", "writes"),
            ),
            (
                SERVER,
                "\
«@reads()»
function number count() {
  List<string> names = db.lists.names()?
  return names.length
}",
                repeats("count", "reads", "db.lists.names", "reads"),
            ),
            // "The functions it calls bring their own reads, writes and tags."
            (
                SERVER,
                "\
import { rate, report } from \"~/lib/rates.server\"
function Result<void, HttpError> refresh() {
  List<string> names = db.lists.names()?
  return report((rate()?) * names.length)
}",
                vec![],
            ),
            // One that calls a service itself, too.
            (
                SERVER,
                "\
import { rate } from \"~/lib/rates.server\"
@reads()
function Result<number, HttpError> change() {
  return Ok((rate()?) - (http.get<number>(\"https://rates.example/yesterday\")?))
}",
                vec![],
            ),
            // In `db/`, each function has its mark.
            (
                DATABASE,
                "\
@reads() function List<string> titles() { return [] }
@reads() function number count() { return titles().length }",
                vec![],
            ),
        ],
    );
}

#[test]
fn a_function_that_calls_no_service_has_no_mark() {
    let needless = |function, mark| vec![T035::NeedsNoMark { function, mark }.into()];
    assert_files(
        &[],
        vec![
            (
                SERVER,
                "«@reads()»\nfunction string short(string title) { return title.trim() }",
                needless("short", "reads"),
            ),
            (
                SERVER,
                "tag Notes\n«@writes(Notes)»\nfunction void told() { log.info(\"sent\") }",
                needless("told", "writes"),
            ),
            (
                SERVER,
                "function string short(string title) { return title.trim() }",
                vec![],
            ),
            // "`push.send` makes its function `@writes(push)`."
            (
                SERVER,
                "\
@writes(push)
function Result<void, Gone> tell(PushSubscription to, PushNotification message) {
  return push.send(to, message)
}",
                vec![],
            ),
            (
                DATABASE,
                "@reads()\nfunction string short(string title) { return title.trim() }",
                vec![],
            ),
            // The call that it's for is still to be mended, and then the mark is right.
            (
                SERVER,
                "@reads()\nfunction void load() { «fetch»(\"https://rates.example/latest\") }",
                vec![Message::of_word(
                    row("fetch", Place::Name).expect("a row"),
                    "fetch",
                )],
            ),
        ],
    );
}

/// "On any function whose own body calls another service (`http`, or a package a destination names)" (API reference →
/// 8. Data). Which package calls one isn't known here.
#[test]
fn a_function_that_calls_a_package_may_have_a_mark() {
    assert_files(
        &[(
            ".laros/npm/better-sqlite3.json",
            include_str!("../correct_programs/apps/clinic/.laros/npm/better-sqlite3.json"),
        )],
        vec![(
            SERVER,
            "\
import Database from \"better-sqlite3\"
@writes()
function void save(Database db) { db.prepare(\"insert\").run(\"tea\").orBug(\"It's saved\") }",
            vec![],
        )],
    );
}
