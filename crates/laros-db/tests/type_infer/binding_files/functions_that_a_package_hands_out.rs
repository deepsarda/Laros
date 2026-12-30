//! "A function that a package hands you gives a `Result` too, so there's always an `Err` to decide about", held as well as
//! called, and "a type that hides it is a compile error, like `() => void stop`" (API reference → 7.3 npm packages and
//! JavaScript → Calling package values, tagged strings and callbacks).

use laros_diagnostics::messages::{T010, T017, T018, T019};

use crate::packages::CHART_KIT;
use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const SOCKETS: (&str, &str) = ("bindings/sockets.ts", include_str!("sockets.ts"));

/// A row is a whole function `work`.
pub(crate) const WORK: InProject<'static> = InProject {
    path: "lib/work.lr",
    item: "work",
    before: "\
import { door, slug, isLong, load, quiet, hush, each, run, using, Socket } from \"~/bindings/sockets.ts\"
record Stops { () => void stop }
record MayStop { () => Result<void, JsError> stop }
record Shuts { () => void shut; string name }
record MayShut { () => Result<void, JsError> shut; string name }
function void show() { log.info(\"shown\") }
function string upper(string from) { return from.toUpperCase() }
function string written((string) => string write) { return write(\"tea\") }
function List<U> eachIn<T, U>(List<T> many, (T) => U make) { return many.map(make) }",
    after: "",
    beside: &[SOCKETS],
    without_a_type: &[],
};

/// A row is a part of a component.
const BELL: InProject<'static> = InProject {
    path: "ui/bell.component.lr",
    item: "Bell",
    before: "\
import Chart from \"chart-kit\"
import { slug, beep, hush, quiet, Socket } from \"~/bindings/sockets.ts\"
component Knob(void turned()) { <button on:click=@{() => turned()}>Turn</button> }
component Heading((string) => string write) { <h2>@{write(\"tea\")}</h2> }
component Bell(Chart chart, Socket socket) {",
    after: "  <p>Bell</p>\n}",
    beside: &[SOCKETS, CHART_KIT],
    ..WORK
};

fn hidden(expected: &'static str, right: &'static str, example: &'static str) -> Says {
    T010::HiddenError {
        expected,
        right,
        example,
    }
    .into()
}

/// One that takes nothing and gives nothing, which `example` calls.
fn hidden_stop(example: &'static str) -> Says {
    hidden("() => void", "() => Result<void, JsError>", example)
}

/// One that writes a text, which `example` calls.
fn hidden_write(example: &'static str) -> Says {
    hidden(
        "(string) => string",
        "(string) => Result<string, JsError>",
        example,
    )
}

#[test]
fn a_type_that_hides_that_a_function_can_fail_is_an_error() {
    WORK.assert_mistakes(vec![
        (
            "function Result<void, JsError> work(Socket socket) { () => void stop = «socket.on(\"message\", show)?»\n stop()\n return Ok() }",
            hidden_stop("() => stop().orBug(\"…\")"),
            "function Result<void, JsError> work(Socket socket) { () => Result<void, JsError> stop = socket.on(\"message\", show)?\n return stop() }",
        ),
        // A field.
        (
            "function Stops work(Socket socket) { return Stops { stop: «socket.close» } }",
            hidden_stop("() => socket.close().orBug(\"…\")"),
            "function MayStop work(Socket socket) { return MayStop { stop: socket.close } }",
        ),
        // A parameter.
        (
            "function string work() { return written(«slug») }",
            hidden_write("(string from) => slug(from).orBug(\"…\")"),
            "function string work() { return written((string from) => slug(from).orBug(\"it has letters\")) }",
        ),
        // The test of `filter` is shown as one that gives a `boolean`, as in any other error.
        (
            "function List<string> work(List<string> names) { return names.filter(«isLong») }",
            hidden(
                "(string) => boolean",
                "(string) => Result<boolean, JsError>",
                "(string from) => isLong(from).orBug(\"…\")",
            ),
            "function List<string> work(List<string> names) { return names.filter((string from) => isLong(from).orBug(\"it has letters\")) }",
        ),
        // What a function gives back.
        (
            "function (string) => string work() { return «slug» }",
            hidden_write("(string from) => slug(from).orBug(\"…\")"),
            "function (string) => Result<string, JsError> work() { return slug }",
        ),
        (
            "function (() => void)? work(Socket socket) { return «socket.stop» }",
            hidden_stop("() => socket.stop().orBug(\"…\")"),
            "function (() => Result<void, JsError>)? work(Socket socket) { return socket.stop }",
        ),
    ]);
}

/// A handler and a prop hold a function too. In a handler "a package call gives its value directly" (API reference → 7.3
/// → A package call returns a `Result`, rule 3), so the lambda for one needs no `orBug`.
#[test]
fn a_component_takes_a_function_that_can_fail_inside_a_lambda() {
    BELL.assert_mistakes(vec![
        (
            "<button on:click=@{«chart.update»}>Draw</button>",
            hidden_stop("() => chart.update()"),
            "<button on:click=@{() => chart.update()}>Draw</button>",
        ),
        (
            "<button on:click=@{«beep»}>Ring</button>",
            hidden_stop("() => beep()"),
            "<button on:click=@{() => beep()}>Ring</button>",
        ),
        (
            "<Knob on:turned=@{«socket.close»} />",
            hidden_stop("() => socket.close()"),
            "<Knob on:turned=@{() => socket.close()} />",
        ),
        (
            "<Heading write=@{«slug»} />",
            hidden_write("(string from) => slug(from).orBug(\"…\")"),
            "<Heading write=@{(string from) => slug(from).orBug(\"it has letters\")} />",
        ),
        // Once it's held, it's a function that gives a `Result`, in an `effect` too.
        (
            "effect { () => void stop = «socket.on(\"message\", () => chart.update())»\n stop() }",
            hidden_stop("() => stop().orBug(\"…\")"),
            "effect { () => Result<void, JsError> stop = socket.on(\"message\", () => chart.update())\n stop().orBug(\"it listens\") }",
        ),
        (
            "mount () => void stop = «socket.on(\"message\", () => chart.update())» cleanup { stop() }",
            hidden_stop("() => stop().orBug(\"…\")"),
            "mount () => Result<void, JsError> stop = socket.on(\"message\", () => chart.update()) cleanup { stop().orBug(\"it listens\") }",
        ),
    ]);
}

/// "A function that a binding file marks `@nothrow` gives its value, held as well as called."
#[test]
fn a_function_that_never_throws_gives_its_value() {
    WORK.assert_types(&[
        (
            "function string work() { return quiet(\"tea\") }",
            &["\"tea\": string", "quiet(\"tea\"): string"],
        ),
        (
            "function string work() { (string) => string write = quiet\n return write(\"tea\") }",
            &["quiet: quiet", "\"tea\": string", "write(\"tea\"): string"],
        ),
        (
            "function List<string> work(List<string> names) { return names.map(quiet) }",
            &[
                "names: List<string>",
                "quiet: quiet",
                "names.map(quiet): List<string>",
            ],
        ),
        (
            "function void work() { () => void go = hush\n go() }",
            &["hush: hush", "go(): void"],
        ),
    ]);
    BELL.assert_right(&[
        "<button on:click=@{hush}>Ring</button>",
        "<Knob on:turned=@{hush} />",
        "<Heading write=@{quiet} />",
    ]);
}

#[test]
fn a_list_made_with_a_function_that_can_fail_holds_results() {
    let hidden_in_a_list = || {
        let results = "List<Result<string, JsError>>";
        let example = "(string from) => slug(from).orBug(\"…\")";
        hidden("List<string>", results, example)
    };
    WORK.assert_right(&[
        "function List<Result<string, JsError>> work(List<string> names) { return names.map(slug) }",
        "function List<Result<string, JsError>> work(List<string> names) { return eachIn(names, slug) }",
    ]);
    WORK.assert_mistakes(vec![
        (
            "function List<string> work(List<string> names) { return «names.map(slug)» }",
            hidden_in_a_list(),
            "function List<string> work(List<string> names) { return names.map((string from) => slug(from).orBug(\"it has letters\")) }",
        ),
        (
            "function List<string> work(List<string> names) { return «eachIn(names, slug)» }",
            hidden_in_a_list(),
            "function List<string> work(List<string> names) { return eachIn(names, (string from) => slug(from).orBug(\"it has letters\")) }",
        ),
    ]);
}

/// The type says that it can fail, so its calls are like any other that gives a `Result`.
#[test]
fn a_call_of_a_function_that_is_held_needs_a_decision() {
    WORK.assert_mistakes(vec![
        (
            "function void work(MayStop it) { «it.stop()» }",
            T017::DroppedResult {}.into(),
            "function void work(MayStop it) { it.stop().orBug(\"it was open\") }",
        ),
        (
            "function string work() { (string) => Result<string, JsError> write = slug\n return «write(\"tea\")» }",
            T019::StillInResult { value: "string" }.into(),
            "function string work() { (string) => Result<string, JsError> write = slug\n return write(\"tea\").orBug(\"it has letters\") }",
        ),
    ]);
}

/// "A callable value … the package handed you can be handed back as itself", and one of yours goes in as before.
#[test]
fn a_function_goes_into_a_package_as_it_is() {
    WORK.assert_right(&[
        "function Result<void, JsError> work() { return each(slug) }",
        "function Result<void, JsError> work() { return each(quiet) }",
        "function Result<void, JsError> work() { return each(upper) }",
        "function Result<void, JsError> work(Socket socket) { return run(socket.stop) }",
        "function Result<void, JsError> work(Socket socket) { return run(socket.close) }",
        "function Result<void, JsError> work() { return run(show) }",
    ]);
}

/// What JavaScript gives a lambda of yours, and what an object of its holds, are handed out too.
#[test]
fn a_function_inside_something_else_that_javascript_gives_can_fail_too() {
    WORK.assert_mistakes(vec![
        (
            "function Result<void, JsError> work() { return using((() => void «next») => next()) }",
            T010::LambdaParam {
                name: "next",
                written: "() => void",
                given: "() => Result<void, JsError>",
            }
            .into(),
            "function Result<void, JsError> work() { return using((() => Result<void, JsError> next) => next().orBug(\"it's there\")) }",
        ),
        (
            "function Result<Shuts, JsError> work() { return «door()» }",
            T010::FieldDiffers {
                from: "Door",
                field: "shut",
                found: "() => Result<void, JsError>",
                to: "Shuts",
                expected: "() => void",
            }
            .into(),
            "function Result<MayShut, JsError> work() { return door() }",
        ),
    ]);
}

/// JavaScript would go on before it's done, and nobody would hear of its failure.
#[test]
fn a_function_that_gives_a_promise_goes_nowhere_as_one_that_does_something() {
    WORK.assert_mistakes(vec![(
        "function void work() { (string) => void go = «load»\n go(\"tea\") }",
        T010::NobodyWaits {
            example: "(string from) => load(from).orBug(\"…\")",
        }
        .into(),
        "function void work() { (string) => void go = (string from) => load(from).orBug(\"it's there\")\n go(\"tea\") }",
    )]);
    BELL.assert_mistakes(vec![(
        "<button on:click=@{«socket.later»}>Load</button>",
        T018::PromiseInHandler {
            call: "socket.later",
        }
        .into(),
        "Action<void, string, JsError> start = action(() => socket.later())\n <button on:click=@{() => start.run()}>Load</button>",
    )]);
}
