//! "A value whose type mentions a type parameter can't go through a step that needs its real type" (Language
//! specification → Types → Where a type parameter can't go): masking a log line, and decoding what arrives or is
//! read back. What goes to a package is in `packages/values_of_an_open_type`.

use laros_diagnostics::Message;
use laros_diagnostics::messages::T038;

use crate::rows_in_a_project::{File, assert_files};

const LIBRARY: &str = "lib/lists.lr";
const COMPONENT: &str = "ui/card.component.lr";
const SERVER: &str = "notes.server.lr";

fn is_right<'a>(path: &'a str, text: &'a str) -> File<'a> {
    (path, text, vec![])
}

/// "Masking by type: a `log` call."
#[test]
fn a_log_line_takes_no_value_whose_type_is_open() {
    let logged = |ty, function, param| -> Vec<Message> {
        vec![
            T038::Logged {
                ty,
                function,
                param,
            }
            .into(),
        ]
    };
    assert_files(
        &[],
        vec![
            (
                LIBRARY,
                "\
function List<T> firstN<T>(List<T> items, number count = 10) {
  log.info(\"taking\", items: «items»)
  return items.take(count)
}",
                logged("List<T>", "firstN", "T"),
            ),
            (
                LIBRARY,
                "\
function void remember<K, V>(K key, V value) {
  log.warn(\"seen twice\", times: 2, value: «value»)
}",
                logged("V", "remember", "V"),
            ),
            (
                LIBRARY,
                "\
function void each<T>(List<T> items) {
  items.forEach((T item) => log.debug(\"next\", item: «item»))
}",
                logged("T", "each", "T"),
            ),
            (
                LIBRARY,
                "\
record Box<T> { T value }
function void open<T>(Box<T> box) { log.info(\"opened\", box: «box») }",
                logged("Box<T>", "open", "T"),
            ),
            (
                COMPONENT,
                "\
component Card<T>(T value) {
  <button on:click=@{() => log.info(\"picked\", value: «value»)}>Pick</button>
}",
                logged("T", "Card", "T"),
            ),
            // What's known about the value, whatever `T` is.
            is_right(
                LIBRARY,
                "\
interface Named { function string name() }
function List<T> firstN<T>(List<T> items, T first) where T is Named {
  log.info(\"taking\", length: items.length, first: first.name())
  return items.take(10)
}",
            ),
            // "Log it in the caller, where T is a real type."
            is_right(
                LIBRARY,
                "\
function List<T> firstN<T>(List<T> items) { return items.take(10) }
function void show(List<string> names) { log.info(\"taking\", names: firstN(names)) }",
            ),
        ],
    );
}

/// "A decoding call like `req.json<T>()`."
#[test]
fn a_request_isnt_decoded_into_an_open_type() {
    let decoded =
        |call, ty, function| -> Vec<Message> { vec![T038::Decoded { call, ty, function }.into()] };
    assert_files(
        &[],
        vec![
            (
                SERVER,
                "function Result<T, never> body<T>(Request req) { return Ok(«req.json<T>()»?) }",
                decoded("req.json", "T", "body"),
            ),
            (
                SERVER,
                "function Result<List<T>, never> rows<T>(Request req) { return «req.form<List<T>>()» }",
                decoded("req.form", "List<T>", "rows"),
            ),
            is_right(
                SERVER,
                "\
record Todo { string title }
function Result<List<T>, never> added<T>(Request req, List<T> items, T read(Todo todo)) {
  Todo todo = req.json<Todo>()?
  return Ok(items.appended(read(todo)))
}",
            ),
        ],
    );
}

/// "The input and the result of an exposed function."
#[test]
fn an_exposed_function_takes_and_returns_no_open_type() {
    let exposed = |function| -> Vec<Message> {
        vec![
            T038::Exposed {
                function,
                param: "T",
            }
            .into(),
        ]
    };
    assert_files(
        &[],
        vec![
            (
                SERVER,
                "@public\nexpose function void save<T>(«T» value) {}",
                exposed("save"),
            ),
            (
                SERVER,
                "@public\nexpose function number count<T>(string name, «List<T>» items) { return items.length }",
                exposed("count"),
            ),
            (
                SERVER,
                "@public\nexpose function «T?» latest<T>() { return null }",
                exposed("latest"),
            ),
            // One error, though the result has it as well.
            (
                SERVER,
                "@public\nexpose function T echo<T>(«T» value) { return value }",
                exposed("echo"),
            ),
            // Only the server calls this one, and the exposed one gives it a real type.
            is_right(
                SERVER,
                "\
function T echo<T>(T value) { return value }
@public
expose function string shown(string text) { return echo(text) }",
            ),
        ],
    );
}

/// "A `local` field" is read back from the browser.
#[test]
fn a_local_field_has_no_open_type() {
    let local = |ty| -> Vec<Message> { vec![T038::Local { ty, param: "T" }.into()] };
    assert_files(
        &[],
        vec![
            (
                COMPONENT,
                "\
component Card<T>(T value) {
  local mut «T?» kept = null
  <button on:click=@{() => kept = value}>Keep</button>
}",
                local("T?"),
            ),
            (
                COMPONENT,
                "\
component Card<T>(T value) {
  local mut «List<T>» kept = []
  <button on:click=@{() => kept = [value]}>Keep</button>
}",
                local("List<T>"),
            ),
            is_right(
                COMPONENT,
                "\
component Card<T>(T value) {
  mut T? kept = null
  local mut boolean isOpen = false
  <button on:click=@{() => kept = value}>Keep</button>
  <button on:click=@{() => isOpen = true}>Open</button>
}",
            ),
        ],
    );
}

/// "Everything else that generic code does with a `T` is allowed."
#[test]
fn generic_code_hands_an_open_value_on() {
    assert_files(
        &[],
        vec![
            is_right(
                COMPONENT,
                "component Card<T>(T value, Markup body(T value)) { <article>@{body(value)}</article> }",
            ),
            is_right(
                COMPONENT,
                "\
component Table<T>(List<T> rows, string label(T row), void picked(T row)) {
  for (T row of rows; key label(row)) {
    <button on:click=@{() => picked(row)}>@{label(row)}</button>
  }
}",
            ),
            is_right(
                LIBRARY,
                "function List<T> twice<T>(List<T> items) { return items.appendedAll(items) }",
            ),
        ],
    );
}
