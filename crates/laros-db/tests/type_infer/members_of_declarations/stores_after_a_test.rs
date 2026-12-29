//! What a test of a store's field says, and for how long. A store's field can change while the page is open, so a test
//! narrows it only in markup and in initializers, which run again when it changes (Compiler → 11. Type checking, the
//! table of how long a place stays narrowed; Language specification → Expressions → How long a narrowing lasts, rule 3).

use laros_diagnostics::messages::T016;

use crate::programs::Says;
use crate::rows_in_a_project::InProject;

use super::may_be_null;

const THEME: &str = "\
record Person { string name }
store Theme {
  mut Person? person = null
  function void greet(string name) { person = Person { name: name } }
}
";

const COMPONENT: InProject<'static> = InProject {
    path: "components/greeting.component.lr",
    item: "Greeting",
    before: "import { Theme, Person } from \"~/lib/theme.store\"\ncomponent Greeting(void welcome(Person who)) uses Theme {",
    after: "}\n",
    beside: &[("lib/theme.store.lr", THEME)],
    without_a_type: &[],
};

const TESTED: [&str; 4] = [
    "Theme: Theme",
    "Theme.person: Person?",
    "null: Person?",
    "Theme.person != null: boolean",
];

#[test]
fn a_test_narrows_a_stores_field_in_markup_and_in_initializers() {
    let name = [
        "Theme: Theme",
        "Theme.person: Person",
        "Theme.person.name: string",
    ];
    let markup = [&TESTED[..], &name].concat();
    let value = |whole| [&TESTED[..], &name, &["\"\": string", whole]].concat();
    let short = "if (Theme.person != null) Theme.person.name else \"\": string";
    COMPONENT.assert_types(&[
        (
            "<div>@if (Theme.person != null) { <p>@{Theme.person.name}</p> }</div>",
            &markup,
        ),
        (
            "if (Theme.person != null) { <p>@{Theme.person.name}</p> }",
            &markup,
        ),
        (
            "string name = if (Theme.person != null) Theme.person.name else \"\"",
            &value(short),
        ),
        (
            "derived string name = if (Theme.person != null) Theme.person.name else \"\"",
            &value(short),
        ),
        (
            "<p title=@{if (Theme.person != null) Theme.person.name else \"\"}>Hello</p>",
            &value(short),
        ),
    ]);
}

#[test]
fn a_store_narrows_its_own_field_in_an_initializer() {
    let store = InProject {
        path: "lib/theme.store.lr",
        item: "Theme",
        before: "record Person { string name }\nstore Theme {\n  mut Person? person = null",
        after: "}\n",
        beside: &[],
        without_a_type: &[],
    };
    store.assert_types(&[(
        "derived string name = if (person != null) person.name else \"\"",
        &[
            "null: Person?",
            "person: Person?",
            "null: Person?",
            "person != null: boolean",
            "person: Person",
            "person.name: string",
            "\"\": string",
            "if (person != null) person.name else \"\": string",
        ],
    )]);
    store.assert_mistakes(vec![(
        "derived string name = «person.name»",
        may_be_null("Person", "name"),
        "derived string? name = person?.name",
    )]);
}

#[test]
fn a_stores_field_that_nothing_tested() {
    COMPONENT.assert_mistakes(vec![
        (
            "<p>@{«Theme.person.name»}</p>",
            may_be_null("Person", "name"),
            "<p>@{Theme.person?.name ?? \"\"}</p>",
        ),
        // Below the test, and in its other branch.
        (
            "<div>@if (Theme.person != null) { <p>Hello</p> } @{«Theme.person.name»}</div>",
            may_be_null("Person", "name"),
            "<div>@if (Theme.person != null) { <p>Hello @{Theme.person.name}</p> }</div>",
        ),
        (
            "string name = if (Theme.person == null) «Theme.person.name» else \"\"",
            may_be_null("Person", "name"),
            "string name = if (Theme.person == null) \"\" else Theme.person.name",
        ),
    ]);
}

/// A handler, a function and an `effect` run once, and what was tested can change meanwhile (rule 3).
#[test]
fn a_test_says_nothing_about_a_stores_field_in_code_that_runs_later() {
    let ended = || -> Says {
        T016::NarrowingEndedByHandler {
            name: "Theme.person",
        }
        .into()
    };
    COMPONENT.assert_mistakes(vec![
        (
            "<div>@if (Theme.person != null) { <button on:click=@{() => Theme.greet(«Theme.person.name»)}>Hi</button> }</div>",
            ended(),
            "<div>@match (Theme.person) {\n  null => <p>Nobody</p>\n  Person p => <button on:click=@{() => Theme.greet(p.name)}>Hi</button>\n}</div>",
        ),
        (
            "function void again() {\n  if (Theme.person != null) { Theme.greet(«Theme.person.name») }\n}",
            ended(),
            "function void again() {\n  Person? now = Theme.person\n  if (now != null) { Theme.greet(now.name) }\n}",
        ),
        // The value itself, passed on.
        (
            "function void again() {\n  if (Theme.person != null) { welcome(«Theme.person») }\n}",
            ended(),
            "function void again() {\n  Person? now = Theme.person\n  if (now != null) { welcome(now) }\n}",
        ),
        (
            "effect {\n  if (Theme.person != null) { Theme.greet(«Theme.person.name») }\n}",
            ended(),
            "effect {\n  Person? now = Theme.person\n  if (now != null) { Theme.greet(now.name) }\n}",
        ),
    ]);
}
