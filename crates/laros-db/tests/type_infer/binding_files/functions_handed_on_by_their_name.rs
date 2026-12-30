//! `titles.map(slug)`, where `slug` is a function of a package. It may throw, and it may give a promise. A call of it
//! settles both, and its name neither, so what's said shows the lambda with the call, and each right row is that lambda.

use laros_diagnostics::messages::{T010, T013};

use crate::packages::assert_actions_shown;
use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const SHELF: &str = r#"
export async function load(id: string): Promise<string> { return id; }
/** @nothrow */
export async function calm(id: string): Promise<string> { return id; }
export async function drop(id: string): Promise<void> {}
export async function refresh(): Promise<void> {}
export function slug(title: string): string { return title; }
export interface Shelf { find(id: string): Promise<string>; name(id: string): string }
"#;

/// A row is a whole function `work`.
const SERVER: InProject<'static> = InProject {
    path: "lib/work.server.lr",
    item: "work",
    before: "\
import { load, calm, drop, slug, Shelf } from \"~/bindings/shelf.ts\"
record Job { (string) => Result<string, JsError> run }
record Sure { (string) => string run }
function List<U> eachIn<T, U>(List<T> many, (T) => U make) { return many.map(make) }",
    after: "",
    beside: &[("bindings/shelf.ts", SHELF)],
    without_a_type: &[],
};

/// A row is a part of a component.
const SHELVES: InProject<'static> = InProject {
    path: "ui/shelves.component.lr",
    item: "Shelves",
    before: "\
import { load, slug, refresh, Shelf } from \"~/bindings/shelf.ts\"
component Heading((string) => string write) { <h2>@{write(\"tea\")}</h2> }
component Shelves(List<string> ids, Shelf shelf) {",
    after: "  <p>Shelves</p>\n}",
    ..SERVER
};

/// `work`, which gives a list that `body` makes.
fn results(body: &str) -> String {
    format!(
        "function List<Result<string, JsError>> work(List<string> ids, Shelf shelf) {{ return {body} }}"
    )
}

/// The same for a list of the values themselves.
fn values(body: &str) -> String {
    format!("function List<string> work(List<string> ids, Shelf shelf) {{ return {body} }}")
}

fn nobody_waits(example: &'static str) -> Says {
    T010::NobodyWaits { example }.into()
}

/// JavaScript would go on with the promise, so a function of Laros makes the call, on a line that waits.
#[test]
fn one_that_gives_a_promise_goes_in_a_lambda_where_a_result_is_expected() {
    SERVER.assert_mistakes(vec![
        (
            &results("ids.map(«load»)"),
            nobody_waits("(string id) => load(id)"),
            &results("ids.map((string id) => load(id))"),
        ),
        (
            &results("ids.map(«shelf.find»)"),
            nobody_waits("(string a) => shelf.find(a)"),
            &results("ids.map((string a) => shelf.find(a))"),
        ),
        (
            &results("eachIn(ids, «shelf.find»)"),
            nobody_waits("(string a) => shelf.find(a)"),
            &results("eachIn(ids, (string a) => shelf.find(a))"),
        ),
        (
            "function Job work() { return Job { run: «load» } }",
            nobody_waits("(string id) => load(id)"),
            "function Job work() { return Job { run: (string id) => load(id) } }",
        ),
    ]);
    // One that gives no promise says by its name what a call gives.
    SERVER.assert_right(&[
        &results("ids.map(slug)"),
        &results("ids.map(shelf.name)"),
        &results("eachIn(ids, shelf.name)"),
    ]);
}

/// Then the lambda says what happens when the call fails too.
#[test]
fn one_that_gives_a_promise_goes_in_a_lambda_where_its_value_is_expected() {
    let load = || nobody_waits("(string id) => load(id).orBug(\"…\")");
    let sure = "(string id) => load(id).orBug(\"each has one\")";
    SERVER.assert_mistakes(vec![
        (
            &values("ids.map(«load»)"),
            load(),
            &values(&format!("ids.map({sure})")),
        ),
        (
            &values("ids.map(«shelf.find»)"),
            nobody_waits("(string a) => shelf.find(a).orBug(\"…\")"),
            &values("ids.map((string a) => shelf.find(a).orBug(\"each has one\"))"),
        ),
        (
            &values("ids.sortedBy(«load»)"),
            load(),
            &values(&format!("ids.sortedBy({sure})")),
        ),
        (
            "function string work(List<string> ids) { return ids.map(«load»).join(\", \") }",
            load(),
            &format!(
                "function string work(List<string> ids) {{ return ids.map({sure}).join(\", \") }}"
            ),
        ),
        (
            "function Sure work() { return Sure { run: «load» } }",
            load(),
            &format!("function Sure work() {{ return Sure {{ run: {sure} }} }}"),
        ),
        (
            "function void work(string old) { (string) => void run = «drop»\n run(old) }",
            nobody_waits("(string id) => drop(id).orBug(\"…\")"),
            "function void work(string old) { (string) => void run = (string id) => drop(id).orBug(\"it was there\")\n run(old) }",
        ),
        // One marked `@nothrow` can't fail.
        (
            &values("ids.map(«calm»)"),
            nobody_waits("(string id) => calm(id)"),
            &values("ids.map((string id) => calm(id))"),
        ),
    ]);
}

/// "A handler never waits": a call that waits is a compile error there, in an `effect` and in markup (Language
/// specification → Expressions → Calls, rule 8). So a lambda that calls it would be the next error.
#[test]
fn one_that_gives_a_promise_needs_an_action_in_a_component() {
    assert_actions_shown(
        &SHELVES,
        &[
            (
                "<button on:click=@{«refresh»}>Load</button>",
                "refresh",
                "Action<void, void, JsError>",
                "() => refresh()",
            ),
            // The action takes what the function needs.
            (
                "<p>@{ids.map(«load»).join(\", \")}</p>",
                "load",
                "Action<string, string, JsError>",
                "(string id) => load(id)",
            ),
            (
                "<p>@{ids.map(«shelf.find»).join(\", \")}</p>",
                "shelf.find",
                "Action<string, string, JsError>",
                "(string a) => shelf.find(a)",
            ),
            (
                "effect { log.info(\"shown\", names: ids.map(«load»).join(\", \")) }",
                "load",
                "Action<string, string, JsError>",
                "(string id) => load(id)",
            ),
            (
                "<Heading write=@{«load»} />",
                "load",
                "Action<string, string, JsError>",
                "(string id) => load(id)",
            ),
        ],
    );
    SHELVES.assert_right(&[
        "Action<void, void, JsError> start = action(() => refresh())\n <button on:click=@{() => start.run()}>Load</button>",
        "<p>@{ids.map((string title) => slug(title).orBug(\"it has letters\")).join(\", \")}</p>",
        "<Heading write=@{(string title) => slug(title).orBug(\"it has letters\")} />",
        // There "a package call gives its value directly" (API reference → 7.3, rule 3).
        "effect { log.info(\"shown\", names: ids.map((string title) => slug(title)).join(\", \")) }",
    ]);
    SHELVES.assert_mistakes(vec![
        // An action's own function waits, so there it's the lambda.
        (
            "Action<void, string, JsError> start = action(() => { return Ok(ids.map(«load»).join(\", \")) })",
            nobody_waits("(string id) => load(id).orBug(\"…\")"),
            "Action<void, string, JsError> start = action(() => { return Ok(ids.map((string id) => load(id).orBug(\"each has one\")).join(\", \")) })",
        ),
    ]);
}

/// `ids.map(slug)` is right by itself: it's a list of `Result`s. Only the type that it goes into says that nobody meant
/// one.
#[test]
fn a_list_made_with_one_that_can_fail_says_why_it_holds_results() {
    let hidden = |example: &'static str| -> Says {
        T010::HiddenError {
            expected: "List<string>",
            right: "List<Result<string, JsError>>",
            example,
        }
        .into()
    };
    let slug = || hidden("(string title) => slug(title).orBug(\"…\")");
    let sure = "(string title) => slug(title).orBug(\"it has letters\")";
    SERVER.assert_mistakes(vec![
        (
            &values("«ids.map(slug).take(2)»"),
            slug(),
            &values(&format!("ids.map({sure}).take(2)")),
        ),
        (
            &values("«ids.map(shelf.name)»"),
            hidden("(string a) => shelf.name(a).orBug(\"…\")"),
            &values("ids.map((string a) => shelf.name(a).orBug(\"it has letters\"))"),
        ),
        (
            "function string work(List<string> ids) { return «ids.map(slug)».join(\", \") }",
            slug(),
            &format!(
                "function string work(List<string> ids) {{ return ids.map({sure}).join(\", \") }}"
            ),
        ),
        // The type may say it instead.
        (
            &values("«ids.map(slug)»"),
            slug(),
            &results("ids.map(slug)"),
        ),
    ]);
}

/// Nobody can write an `impl Comparable for Result<string, JsError>`.
#[test]
fn an_order_by_one_that_can_fail_needs_a_value_for_a_failure() {
    let says = || -> Says {
        T013::ResultForValue {
            ty: "Result<string, JsError>",
            interface: "Comparable",
            example: "(string title) => slug(title).orBug(\"…\")",
        }
        .into()
    };
    let sure = "(string title) => slug(title).orBug(\"it has letters\")";
    let sorted = values(&format!("ids.sortedBy({sure})"));
    SERVER.assert_mistakes(vec![
        (&values("«ids.sortedBy(slug)»"), says(), &sorted),
        (
            &values("«ids.sortedBy((string title) => slug(title))»"),
            says(),
            &sorted,
        ),
        (
            "function string? work(List<string> ids) { return «ids.maxBy(slug)» }",
            says(),
            &format!("function string? work(List<string> ids) {{ return ids.maxBy({sure}) }}"),
        ),
    ]);
}
