//! Where a `<slot>` may stand, and which prop it fills (Language specification → Markup → Slots, rules 1 to 5). Each
//! mistake is one error: a prop that the slot was meant for isn't missing too.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{S083, S208, T023};

use crate::rows_in_a_project::assert_files;

const COMPONENT: &str = "ui/show.component.lr";

/// Checks each row as the markup of a component `Show`, below the components that it uses.
#[track_caller]
fn assert_in_show(rows: Vec<(&str, Option<Message>)>) {
    let text = |row: &str| {
        format!(
            "\
component Card(string title, Markup children) {{ <section><h2>@{{title}}</h2>@{{children}}</section> }}
component Frame(Markup header, Markup children) {{ <section>@{{header}}@{{children}}</section> }}
component Panel(string title, Markup? footer, Markup? children) {{
  <section><h2>@{{title}}</h2>@{{footer ?? nothing}}@{{children ?? nothing}}</section>
}}
component Plain(string title) {{ <h2>@{{title}}</h2> }}
component Body(Markup body) {{ <main>@{{body}}</main> }}
component Show(boolean editing, List<string> names, Markup? rest) {{
  {row}
}}
"
        )
    };
    let files: Vec<_> = rows.iter().map(|(row, says)| (text(row), says)).collect();
    let files = files.iter();
    let files =
        files.map(|(text, says)| (COMPONENT, text.as_str(), says.iter().cloned().collect()));
    assert_files(&[], files.collect());
}

fn in_no_component(prop: &str) -> Message {
    S208::SlotInNoComponent { prop }.into()
}

/// "A `<slot>` stands directly between a component's tags … It can't sit inside an `@if`, a `match` arm or an `@for`
/// row." In Vue, Svelte and Astro, a component shows its content with one.
#[test]
fn a_slot_that_is_not_directly_in_a_component_is_an_error() {
    let rows = [
        ("<section><«slot» /></section>", "children"),
        ("<section><«slot»>Nothing</slot></section>", "children"),
        ("<«slot» />", "children"),
        ("<section><«slot» name=\"header\" /></section>", "header"),
        ("<section><«slot» header /></section>", "header"),
        (
            "<Panel title=\"a\">@if (editing) { <«slot» footer>Hi</slot> }</Panel>",
            "footer",
        ),
        (
            "<Panel title=\"a\">@for (string name of names; key name) { <«slot» footer>@{name}</slot> }</Panel>",
            "footer",
        ),
        (
            "<Panel title=\"a\">@match (rest) { null => <«slot» footer>Hi</slot>; Markup it => it }</Panel>",
            "footer",
        ),
        (
            "<Panel title=\"a\"><div><«slot» footer>Hi</slot></div></Panel>",
            "footer",
        ),
        // `header` isn't passed yet, and the sum is wrong. Both wait.
        (
            "<Frame><div><«slot» header>@{3 + true}</slot></div></Frame>",
            "header",
        ),
    ];
    let rows = rows.map(|(row, prop)| (row, Some(in_no_component(prop))));
    assert_in_show(rows.into());
    // Once the `<p>` is closed, the slot stands directly in the component.
    let (name, outer) = ("p", "Frame");
    let still_open = S083::StillOpen { name, outer }.into();
    let row = "<Frame><p><slot header>A</slot>Hi«</Frame>»";
    assert_in_show(vec![(row, Some(still_open))]);
    let says = || vec![in_no_component("children")];
    let function = "function Markup row(string name) { return <li><«slot» />@{name}</li> }\n";
    let page = "page Home() { <main><«slot» /></main> }\n";
    assert_files(
        &[],
        vec![
            (COMPONENT, function, says()),
            ("routes/page.lr", page, says()),
        ],
    );
}

/// "`<slot name>...</slot>` fills the `Markup` prop called `name`." In HTML, it's `<slot name="header">`.
#[test]
fn a_slot_that_names_no_prop_is_an_error() {
    let rows = [
        ("<Frame><«slot»>Head</slot>Hi</Frame>", "header"),
        (
            "<Frame><«slot» name=\"header\">Head</slot>Hi</Frame>",
            "header",
        ),
        ("<Panel title=\"a\"><«slot»>Foot</slot></Panel>", "footer"),
    ];
    let rows = rows.map(|(row, prop)| (row, Some(T023::SlotWithoutAProp { prop }.into())));
    assert_in_show(rows.into());
}

/// "Once per prop, and never beside an attribute for the same prop", and `children` "can also be written as an
/// attribute … but not both on one tag".
#[test]
fn a_prop_that_is_filled_twice_is_an_error() {
    let rows = [
        (
            "<Frame><slot header>A</slot><slot «header»>B</slot>Hi</Frame>",
            "Frame",
            "header",
        ),
        (
            "<Frame header=@{<b>A</b>}><slot «header»>B</slot>Hi</Frame>",
            "Frame",
            "header",
        ),
        (
            "<Card title=\"a\" children=@{<b>A</b>}><slot «children»>B</slot></Card>",
            "Card",
            "children",
        ),
        (
            "<«Card» title=\"a\" children=@{<b>A</b>}>Hi</Card>",
            "Card",
            "children",
        ),
        (
            "<«Card» title=\"a\"><slot children>A</slot>Hi</Card>",
            "Card",
            "children",
        ),
    ];
    let rows = rows.map(|(row, component, prop)| {
        let says = T023::FilledTwice { component, prop };
        (row, Some(says.into()))
    });
    assert_in_show(rows.into());
}

/// "The content between a component's tags is its `children` prop", which `Body` and `Plain` don't have.
#[test]
fn content_for_a_component_without_children_is_an_error_that_shows_the_slot_it_may_go_in() {
    let (component, prop) = ("Body", "body");
    let for_body = || Some(T023::ContentWithoutSlot { component, prop }.into());
    let takes_none = |component| Some(T023::TakesNoContent { component }.into());
    assert_in_show(vec![
        ("<«Body»><p>Hi</p></Body>", for_body()),
        ("<«Body»>Hi</Body>", for_body()),
        // `body` is filled already.
        ("<«Body»><slot body>A</slot>Hi</Body>", takes_none("Body")),
        ("<«Plain» title=\"a\">Hi</Plain>", takes_none("Plain")),
    ]);
}

#[test]
fn a_slot_directly_in_a_component_fills_its_prop_wherever_the_component_stands() {
    let rows = [
        "<Panel title=\"a\"><slot footer>Hi</slot>Text</Panel>",
        "<Panel title=\"a\" footer=@{if (editing) <b>Save</b> else null}>Hi</Panel>",
        "<div>@if (editing) { <Panel title=\"a\"><slot footer>Hi</slot></Panel> }</div>",
        "<Frame><slot header><Panel title=\"b\"><slot footer>Hi</slot></Panel></slot>Hi</Frame>",
        "<Body><slot body><p>Hi</p></slot></Body>",
        "<Card title=\"a\"><slot children>A</slot></Card>",
        "<Card title=\"a\" children=@{<b>A</b>}> </Card>",
    ];
    assert_in_show(rows.map(|row| (row, None)).into());
}
