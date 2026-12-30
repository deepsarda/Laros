//! A variable of the config's `env { }` never changes while the app runs, so a test of `env.dsn` "stays narrowed to the
//! end of the code the test covers, lambdas written there included" (Language specification → Expressions → How long a
//! narrowing lasts, rule 1).

use laros_diagnostics::messages::T010;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

const CONFIG: (&str, &str) = (
    "app.config.lr",
    "\
config {
  env {
    string? dsn
    string? other
    public string? shown
  }
}
",
);

/// A row is a whole server function `go`, which can read every variable.
const SERVER: InProject<'static> = InProject {
    path: "lib/a.server.lr",
    item: "go",
    before: "\
function string greet(string name) { return name }
function string later(() => string what) { return what() }",
    after: "",
    beside: &[CONFIG],
    without_a_type: &["env"],
};

/// A row is what the component `Card` shows.
const CARD: InProject<'static> = InProject {
    path: "components/card.component.lr",
    item: "Card",
    before: "function string greet(string name) { return name }\ncomponent Card() {",
    after: "}\n",
    ..SERVER
};

fn may_be_null() -> Says {
    T010::MaybeNull { found: "string?" }.into()
}

#[test]
fn a_test_of_a_variable_counts_behind_it() {
    SERVER.assert_types(&[(
        "function string go() { return if (env.dsn != null) greet(env.dsn) else \"\" }",
        &[
            "env.dsn: string?",
            "null: string?",
            "env.dsn != null: boolean",
            "env.dsn: string",
            "greet(env.dsn): string",
            "\"\": string",
            "if (env.dsn != null) greet(env.dsn) else \"\": string",
        ],
    )]);
    SERVER.assert_right(&[
        "function string go() {\n  if (env.dsn == null) { return \"\" }\n  return greet(env.dsn)\n}",
        "function number go() { return if (env.dsn != null) env.dsn.length else 0 }",
        // It never changes, so the test counts in what runs later too.
        "function string go() { return if (env.dsn != null) later(() => greet(env.dsn)) else \"\" }",
    ]);
    CARD.assert_right(&[
        "if (env.shown != null) { <b>@{greet(env.shown)}</b> }",
        "if (env.shown != null) { <button on:click=@{() => log.info(\"a\", shown: greet(env.shown))}>a</button> }",
        "<button on:click=@{() => { if (env.shown != null) { log.info(\"a\", shown: greet(env.shown)) } }}>a</button>",
    ]);
}

#[test]
fn a_variable_that_was_not_tested_may_be_null() {
    SERVER.assert_mistakes(vec![
        (
            "function string go() { return greet(«env.dsn») }",
            may_be_null(),
            "function string go() { return greet(env.dsn ?? \"\") }",
        ),
        (
            "function string go() { return if (env.dsn != null) greet(«env.other») else \"\" }",
            may_be_null(),
            "function string go() { return if (env.other != null) greet(env.other) else \"\" }",
        ),
    ]);
    CARD.assert_mistakes(vec![(
        "<b>@{greet(«env.shown»)}</b>",
        may_be_null(),
        "<b>@{greet(env.shown ?? \"\")}</b>",
    )]);
}
