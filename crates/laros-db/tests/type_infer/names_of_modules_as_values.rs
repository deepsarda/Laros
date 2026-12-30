//! `string a = math`: the library's modules only have their names in front of a dot (Language specification → Modules →
//! What's in scope with no import: "Its **modules**, like `math`, `time`, `log`, `http` and `dom`").

use laros_diagnostics::Message;
use laros_diagnostics::messages::T010;

use crate::rows_in_a_project::{InProject, assert_files};

const IN_SHOW: InProject<'static> = InProject {
    path: "lib/a.server.lr",
    item: "show",
    before: "\
function void run(string name) { log.info(\"seen\", name: name) }
function void show(number size, boolean isOpen) {",
    after: "}\n",
    beside: &[],
    without_a_type: &["log", "math", "time"],
};

fn module(name: &str) -> Message {
    T010::ModuleForAValue { name }.into()
}

#[test]
fn a_module_is_no_value_in_each_place_where_one_goes() {
    let rows = [
        ("string a = «math»", "number a = math.max(1, 2)"),
        ("number a = «math»", "number a = math.round(2.5)"),
        ("run(«math»)", "run(\"@{math.max(1, 2)}\")"),
        (
            "log.info(\"seen\", size: «math»)",
            "log.info(\"seen\", size: math.max(1, 2))",
        ),
        (
            "string a = \"@{«math»}\"",
            "string a = \"@{math.max(1, 2)}\"",
        ),
        (
            "List<number> all = [1, «math»]",
            "List<number> all = [1, math.max(1, 2)]",
        ),
        (
            "Map<string, number> all = { \"a\": «math» }",
            "Map<string, number> all = { \"a\": math.max(1, 2) }",
        ),
        (
            "boolean same = size == «math»",
            "boolean same = size == math.max(1, 2)",
        ),
        (
            "number a = if (isOpen) size else «math»",
            "number a = if (isOpen) size else math.max(1, 2)",
        ),
        (
            "function number largest() { return «math» }",
            "function number largest() { return math.max(1, 2) }",
        ),
    ];
    IN_SHOW.assert_mistakes(
        rows.map(|(row, right)| (row, module("math").into(), right))
            .into(),
    );
}

#[test]
fn each_module_of_the_library_is_called_one() {
    #[rustfmt::skip]
    let everywhere = [
        "Idempotency", "Optimistic", "content", "crypto", "db", "dom", "env", "format", "html", "http", "json", "log",
        "math", "push", "random", "serverFiles", "session", "sources", "text", "time",
    ];
    let in_a_test = [
        "browser", "clock", "device", "identity", "network", "outbox", "privacy",
    ];
    let rows = everywhere.map(|name| {
        let text = format!("function void show() {{ string a = «{name}» }}\n");
        ("lib/a.server.lr", text, vec![module(name)])
    });
    let tests = in_a_test.map(|name| {
        let text = format!("test \"named\" {{ string a = «{name}»; assert a == \"\" }}\n");
        ("tests/a.test.lr", text, vec![module(name)])
    });
    let rows = rows.iter().chain(&tests);
    assert_files(
        &[],
        rows.map(|(path, text, says)| (*path, text.as_str(), says.clone()))
            .collect(),
    );
}

/// What stands behind the dot is about the project's own types then, and the name is still none of a value.
#[test]
fn a_module_of_a_project_with_a_session_is_called_one_too() {
    let above = "\
record SessionData { string userId }
@maxAge(30d)
session SessionData
record Viewer { string userId }
@identity(user: userId)
function Viewer? currentViewer(SessionData data) { return Viewer { userId: data.userId } }
";
    let of = |line: &str| format!("{above}{line}\n");
    let rows = [
        (
            of("function void show() { SessionData? data = «session» }"),
            vec![module("session")],
        ),
        (
            of("function void show() { string text = \"@{«session»}\" }"),
            vec![module("session")],
        ),
        (of("function void show() { session.clear() }"), vec![]),
        (
            of("test \"named\" { Viewer? it = «identity» }"),
            vec![module("identity")],
        ),
        (
            of("test \"named\" { Viewer? it = «privacy» }"),
            vec![module("privacy")],
        ),
    ];
    let rows = rows.iter();
    assert_files(
        &[],
        rows.map(|(text, says)| ("identity.server.lr", text.as_str(), says.clone()))
            .collect(),
    );
}

#[test]
fn a_module_in_front_of_a_dot_is_right() {
    IN_SHOW.assert_types(&[
        (
            "log.info(\"seen\")",
            &["\"seen\": string", "log.info(\"seen\"): void"],
        ),
        (
            "number a = math.max(1, 2)",
            &["1: number", "2: number", "math.max(1, 2): number"],
        ),
        ("Instant at = time.now()", &["time.now(): Instant"]),
    ]);
}

/// A variable takes the name from the module (Language specification → Declarations → Scope).
#[test]
fn a_variable_called_like_a_module_is_a_value() {
    IN_SHOW.assert_right(&[
        "string text = \"Asha\"\nrun(text)",
        "string format = \"short\"\nrun(format)",
    ]);
}
