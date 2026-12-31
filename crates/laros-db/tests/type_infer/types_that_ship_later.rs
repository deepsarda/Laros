//! `Component<P>` "ships later, so it isn't available in this version", wherever the type is written (Language
//! specification → Types → Markup types), and so does `Locale` (Effects and contexts → Provided values).

use laros_diagnostics::Message;
use laros_diagnostics::messages::S035;

use crate::rows_in_a_project::assert_files;

const COMPONENT: &str = "ui/a.component.lr";
const LR: &str = "lib/a.lr";

/// Checks each program, where a component file has a component `Card` too.
#[track_caller]
fn assert_errors(rows: Vec<(&str, &str, Vec<Message>)>) {
    let files = rows.into_iter().map(|(path, program, says)| {
        let card = "component Card(string title) { <p>@{title}</p> }\n";
        let above = if path == COMPONENT { card } else { "" };
        (path, format!("{above}{program}\n"), says)
    });
    let files: Vec<_> = files.collect();
    let files = files.iter();
    let files = files.map(|(path, marked, says)| (*path, marked.as_str(), says.clone()));
    assert_files(&[], files.collect());
}

fn later() -> Vec<Message> {
    vec![S035::Component {}.into()]
}

#[test]
fn a_type_for_a_component_is_an_error_wherever_it_is_written() {
    assert_errors(vec![
        (
            COMPONENT,
            "component Shelf(«Component<Card>» shown) { <p>Shelf</p> }",
            later(),
        ),
        (
            COMPONENT,
            "component Shelf(List<«Component<Card>»> shown) { <p>@{shown.length}</p> }",
            later(),
        ),
        (
            COMPONENT,
            "component Shelf(«Component<Card>»? shown) { <p>Shelf</p> }",
            later(),
        ),
        (
            COMPONENT,
            "record Tab { string name; «Component<Card>» shown }",
            later(),
        ),
        (
            COMPONENT,
            "union Widget = Shown(«Component<Card>» shown) | Hidden",
            later(),
        ),
        (
            LR,
            "function void show(«Component<string>» shown) { log.info(\"a\") }",
            later(),
        ),
        (
            LR,
            "function «Component<string>» pick() { return todo() }",
            later(),
        ),
        // Without what it takes.
        (
            COMPONENT,
            "component Shelf(«Component» shown) { <p>Shelf</p> }",
            later(),
        ),
    ]);
}

fn no_locale() -> Vec<Message> {
    vec![S035::Type { name: "Locale" }.into()]
}

#[test]
fn the_type_of_the_visitors_language_is_an_error_too() {
    assert_errors(vec![
        (
            LR,
            "function string greet(«Locale» locale) { return \"Hello\" }",
            no_locale(),
        ),
        (
            COMPONENT,
            "component Greeting() uses «Locale» { <p>Hello</p> }",
            no_locale(),
        ),
        // In code too, and what it gives there isn't known.
        (
            COMPONENT,
            "component Greeting() uses «Locale» { <p>@{if («Locale».code == \"hi\") \"नमस्ते\" else \"Hello\"}</p> }",
            [no_locale(), no_locale()].concat(),
        ),
    ]);
}

#[test]
fn a_match_that_names_each_component_and_a_type_of_that_name_are_right() {
    assert_errors(vec![
        (
            COMPONENT,
            "\
union Widget = Titled(string title) | Hidden
component Shelf(Widget widget) {
  match (widget) {
    Titled(title) => <Card title=@{title} />
    Hidden => nothing
  }
}",
            vec![],
        ),
        (
            COMPONENT,
            "component Shelf(Markup shown, Markup row(string title)) { <div>@{shown} @{row(\"a\")}</div> }",
            vec![],
        ),
        (
            LR,
            "record Component { string name }\nfunction string nameOf(Component part) { return part.name }",
            vec![],
        ),
    ]);
}
