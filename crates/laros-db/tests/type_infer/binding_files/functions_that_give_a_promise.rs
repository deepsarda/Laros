//! A function of a package that gives a promise of its value. Laros code waits for a promise "on its line" where it can
//! wait (API reference → 7.3 → How JavaScript's types cross), and JavaScript doesn't: it would take the promise for the
//! value.

use laros_diagnostics::messages::T010;

use crate::packages::{assert_actions_shown, needs_an_action};
use crate::programs::{Says, does_not_fit};
use crate::rows_in_a_project::InProject;

/// A row is a whole function `work`.
const TITLES: InProject<'static> = InProject {
    path: "lib/titles.server.lr",
    item: "work",
    before: "\
import { title, load, first, each, eachLater, eachOfBoth, eachOfAny, visit, draw } from \"~/bindings/titles.ts\"
import { Load, Shelf } from \"~/bindings/titles.ts\"
function string written((number) => string write) { return write(1) }",
    after: "",
    beside: &[("bindings/titles.ts", include_str!("titles.ts"))],
    without_a_type: &[],
};

/// A row is a part of a component.
const IN_A_COMPONENT: InProject<'static> = InProject {
    path: "lib/titles.component.lr",
    item: "Titles",
    before: "\
import { title, load, first, rename, calm, Load, Shelf } from \"~/bindings/titles.ts\"
record Todo { number id }
component Titles(Load next, Shelf shelf, string name, List<Todo> todos) {
  mut number count = 1",
    after: "  <p>Titles</p>\n}",
    ..TITLES
};

#[test]
fn a_function_that_gives_a_promise_goes_where_one_is_expected_or_nothing_is() {
    TITLES.assert_right(&[
        "function Result<void, JsError> work() { return eachLater(load) }",
        "function Result<void, JsError> work() { return eachLater(first) }",
        "function Result<void, JsError> work() { return eachOfBoth(load) }",
        "function Result<void, JsError> work() { return eachOfAny(load) }",
        "function Result<void, JsError> work() { return visit(load) }",
        "function Result<void, JsError> work() { return draw({ title: title, later: load }) }",
        // JavaScript waits for a plain value too.
        "function Result<void, JsError> work() { return eachLater(title) }",
        "function Result<void, JsError> work() { return eachLater((number at) => \"@{at}\") }",
        "function Result<void, JsError> work() { return eachOfBoth((number at) => \"@{at}\") }",
    ]);
}

/// JavaScript calls these, and it doesn't wait.
#[test]
fn a_function_that_gives_a_promise_goes_nowhere_as_a_callback_that_gives_a_plain_value() {
    let row = |mistake, right| {
        let says = does_not_fit("(number) => Promise<string>", "(number) => string");
        (mistake, Says::from(says), right)
    };
    TITLES.assert_mistakes(vec![
        row(
            "function Result<void, JsError> work() { return each(«load») }",
            "function Result<void, JsError> work() { return each(title) }",
        ),
        // Its type has a name of its own.
        row(
            "function Result<void, JsError> work() { return each(«first») }",
            "function Result<void, JsError> work() { return eachLater(first) }",
        ),
    ]);
    TITLES.assert_mistakes(vec![(
        "function Result<void, JsError> work() { return draw({ title: «load» }) }",
        does_not_fit("(number) => Promise<string>", "((number) => string)?").into(),
        "function Result<void, JsError> work() { return draw({ later: load }) }",
    )]);
}

/// A function of Laros takes one of a package only for what it gives, and a lambda waits for that.
#[test]
fn where_laros_calls_it_a_lambda_waits_for_the_promise() {
    let row = |mistake, right| {
        let example = "(number at) => load(at).orBug(\"…\")";
        (mistake, Says::from(T010::NobodyWaits { example }), right)
    };
    TITLES.assert_mistakes(vec![
        row(
            "function string work() { (number) => string write = «load»\n return write(3) }",
            "function string work() { (number) => string write = (number at) => load(at).orBug(\"each has one\")\n return write(3) }",
        ),
        row(
            "function string work() { return written(«load») }",
            "function string work() { return written((number at) => load(at).orBug(\"each has one\")) }",
        ),
        row(
            "function List<string> work() { return [1, 2].map(«load») }",
            "function List<string> work() { return [1, 2].map((number at) => load(at).orBug(\"each has one\")) }",
        ),
    ]);
}

/// "A promise: waited for on its line, in server code", also where the function came as a value.
#[test]
fn a_call_that_gives_a_promise_has_its_value_where_code_waits() {
    TITLES.assert_types(&[
        (
            "function Result<string, JsError> work(Load next) { return next(3) }",
            &["3: number", "next(3): Result<string, JsError>"],
        ),
        (
            "function Result<string, JsError> work(Shelf shelf) { return shelf.load(3) }",
            &[
                "shelf: Shelf",
                "3: number",
                "shelf.load(3): Result<string, JsError>",
            ],
        ),
    ]);
}

/// "A handler never waits", and neither does an `effect`. The action that's shown has the call as it's written.
#[test]
fn a_call_that_gives_a_promise_is_refused_where_nothing_waits() {
    assert_actions_shown(
        &IN_A_COMPONENT,
        &[
            (
                "effect { log.info(\"title\", text: «load(3)») }",
                "load",
                "Action<void, string, JsError>",
                "() => load(3)",
            ),
            (
                "effect { log.info(\"title\", text: «first(3)») }",
                "first",
                "Action<void, string, JsError>",
                "() => first(3)",
            ),
            (
                "effect { log.info(\"title\", text: «next(3)») }",
                "next",
                "Action<void, string, JsError>",
                "() => next(3)",
            ),
            (
                "effect { log.info(\"title\", text: «shelf.load(3)») }",
                "shelf.load",
                "Action<void, string, JsError>",
                "() => shelf.load(3)",
            ),
            (
                "function void show() { log.info(\"title\", text: «next(3)») }",
                "next",
                "Action<void, string, JsError>",
                "() => next(3)",
            ),
            (
                "<button on:click=@{() => «rename(3, title: name)»}>Rename</button>",
                "rename",
                "Action<void, number, JsError>",
                "() => rename(3, title: name)",
            ),
            // One marked `@nothrow` can't fail.
            (
                "<button on:click=@{() => «calm(3)»}>Load</button>",
                "calm",
                "Action<void, string>",
                "() => calm(3)",
            ),
            // An action reads the component's own values, one that changes too.
            (
                "<button on:click=@{() => «load(count)»}>Load</button>",
                "load",
                "Action<void, string, JsError>",
                "() => load(count)",
            ),
        ],
    );
    IN_A_COMPONENT.assert_right(&[
        "effect { log.info(\"title\", text: title(3)) }",
        "mount Async<string, JsError> loaded = load(3)",
    ]);
}

/// No `todo` stands beside the action, so the action takes it, as the help says.
#[test]
fn a_call_with_the_item_of_a_loop_needs_an_action_that_takes_it() {
    IN_A_COMPONENT.assert_mistakes(vec![(
        "<ul>@for (Todo todo of todos; key todo.id) { <li><button on:click=@{() => «load(todo.id)»}>Load</button></li> }</ul>",
        needs_an_action(
            "load",
            "Action<void, string, JsError>",
            "() => load(todo.id)",
        ),
        "Action<Todo, string, JsError> start = action((Todo todo) => load(todo.id))
           <ul>@for (Todo todo of todos; key todo.id) { <li><button on:click=@{() => start.run(todo)}>Load</button></li> }</ul>",
    )]);
}
