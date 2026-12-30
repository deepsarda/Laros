//! Values and tags on a line of their own that no one gets to see (Language specification → Markup → Markup statements,
//! rules 4 and 6). A component shows each tag and text in its body, and a function gives only its last value.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T011, T028};

use crate::rows_in_a_project::InProject;

const SHOWN: InProject<'_> = InProject {
    path: "ui/a.component.lr",
    item: "Shown",
    before: "\
record User { string name; number age }
union Plan = Free | Pro
function Markup line(string text) { return <p>@{text}</p> }
function string title(string text) { return text.trim() }
component Card(Markup children) { <div>@{children}</div> }
component Shown(
  User user, number total, boolean done, Plan plan, string label, Markup greeting, List<string> names, PlainDate day,
  number? left, string? hint
) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

/// Each of these stands on a line of its own, and is on the page.
#[test]
fn a_body_shows_its_tags_its_texts_and_its_markup() {
    SHOWN.assert_types(&[
        ("<p>a</p>\n<p>@{label}</p>", &["label: string"]),
        ("label", &["label: string"]),
        ("\"Nothing to do.\"", &["\"Nothing to do.\": string"]),
        ("user.name", &["user: User", "user.name: string"]),
        ("greeting", &["greeting: Markup"]),
        ("nothing", &["nothing: Markup"]),
        ("line(label)", &["label: string", "line(label): Markup"]),
        ("title(label)", &["label: string", "title(label): string"]),
    ]);
}

#[test]
fn a_value_that_is_no_text_isnt_shown_on_a_line_of_its_own() {
    // `@{ }` shows what's written, or it's an example.
    let not_shown = |found, shown| T028::NotOnItsOwn { found, shown }.into();
    SHOWN.assert_mistakes(vec![
        ("«total»", not_shown("number", "total"), "<p>@{total}</p>"),
        (
            "<p>a</p>\n«total + 1»",
            not_shown("number", "total + 1"),
            "<p>a</p>\n<p>@{total + 1}</p>",
        ),
        (
            "«names.length»",
            not_shown("number", "names.length"),
            "<p>@{names.length}</p>",
        ),
        (
            "«left»",
            not_shown("number?", "count"),
            "<p>@{left ?? 0}</p>",
        ),
        ("«user»", not_shown("User", "count"), "user.name"),
        (
            "«names»",
            not_shown("List<string>", "names"),
            "<p>@{names}</p>",
        ),
        ("«day»", not_shown("PlainDate", "count"), "format.date(day)"),
        (
            "«done»",
            not_shown("boolean", "count"),
            "if (done) { \"Done\" }",
        ),
        (
            "«total == 1»",
            not_shown("boolean", "count"),
            "if (total == 1) { \"One\" }",
        ),
        // In every block that shows what's in it.
        (
            "if (done) { «total» }",
            not_shown("number", "total"),
            "if (done) { <b>@{total}</b> }",
        ),
        (
            "if (done) { \"Done\" } else { «total» }",
            not_shown("number", "total"),
            "if (done) { \"Done\" } else { <b>@{total}</b> }",
        ),
        (
            "for (string name of names; key name) { «name.length» }",
            not_shown("number", "name.length"),
            "for (string name of names; key name) { name }",
        ),
        (
            "match (plan) {\n  Free => «total»\n  Pro => nothing\n}",
            not_shown("number", "total"),
            "match (plan) {\n  Free => <b>@{total}</b>\n  Pro => nothing\n}",
        ),
        (
            "match (plan) {\n  Free => { «total» }\n  Pro => nothing\n}",
            not_shown("number", "total"),
            "match (plan) {\n  Free => { <b>@{total}</b> }\n  Pro => nothing\n}",
        ),
        (
            "<div>@if (done) { «total» }</div>",
            not_shown("number", "total"),
            "<div>@if (done) { <b>@{total}</b> }</div>",
        ),
    ]);
}

/// As in React. The `&&` has its error, and "a `boolean` on a line of its own isn't shown" would only lead away from it.
#[test]
fn a_tag_behind_two_ampersands_has_one_error() {
    let and_for_if = || T011::AndForIf {}.into();
    SHOWN.assert_mistakes(vec![
        (
            "hint && «<p>Hello</p>»",
            and_for_if(),
            "if (hint != null) { <p>Hello</p> }",
        ),
        (
            "done && «<p>Hello</p>»",
            and_for_if(),
            "if (done) { <p>Hello</p> }",
        ),
        (
            "<div>@{hint && «<p>Hello</p>»}</div>",
            and_for_if(),
            "<div>@if (hint is string) { <p>Hello</p> }</div>",
        ),
    ]);
}

#[test]
fn a_page_and_a_layout_show_what_a_component_shows() {
    for (path, item, header) in [
        (
            "routes/page.lr",
            "Home",
            "page Home() {\n  number total = 1",
        ),
        (
            "routes/layout.lr",
            "Root",
            "layout Root(Markup children) {\n  number total = 1\n  <main>@{children}</main>",
        ),
    ] {
        let file = InProject {
            path,
            item,
            before: header,
            ..SHOWN
        };
        file.assert_mistakes(vec![(
            "«total»",
            T028::NotOnItsOwn {
                found: "number",
                shown: "total",
            }
            .into(),
            "<p>@{total}</p>",
        )]);
    }
}

fn not_used() -> Message {
    T028::TagNotUsed {}.into()
}

const FUNCTION: InProject<'_> = InProject {
    path: "ui/a.component.lr",
    item: "card",
    before: "\
component Rule() { <hr /> }
function Markup card(boolean open, List<string> names) {",
    after: "}\n",
    beside: &[],
    without_a_type: &[],
};

#[test]
fn a_function_gives_only_its_last_tag() {
    FUNCTION.assert_mistakes(vec![
        (
            "«<h2>Tea</h2>»\n<p>Green</p>",
            not_used().into(),
            "<div>\n  <h2>Tea</h2>\n  <p>Green</p>\n</div>",
        ),
        (
            "«<h2>Tea</h2>»\nreturn <p>Green</p>",
            not_used().into(),
            "return <div><h2>Tea</h2><p>Green</p></div>",
        ),
        ("«<Rule />»\n<p>Green</p>", not_used().into(), "<Rule />"),
        // Without its `return`, the first one is lost.
        (
            "if (open) { «<p>Open</p>» }\n<p>Closed</p>",
            not_used().into(),
            "if (open) { return <p>Open</p> }\n<p>Closed</p>",
        ),
        (
            "if (open) { «<p>Open</p>» }\nreturn <p>Closed</p>",
            not_used().into(),
            "return if (open) { <p>Open</p> } else { <p>Closed</p> }",
        ),
        (
            "for (string name of names) { «<li>@{name}</li>» }\n<p>Names</p>",
            not_used().into(),
            "<ul>@for (string name of names; key name) { <li>@{name}</li> }</ul>",
        ),
        // A branch that gives a value.
        (
            "Markup line = if (open) {\n  «<b>Open</b>»\n  <i>now</i>\n} else { <i>Closed</i> }\nline",
            not_used().into(),
            "Markup line = if (open) { <i>now</i> } else { <i>Closed</i> }\nline",
        ),
    ]);
}

#[test]
fn a_function_without_a_value_shows_no_tag() {
    let void = InProject {
        item: "notify",
        before: "function void notify(boolean open) {",
        ..FUNCTION
    };
    void.assert_mistakes(vec![
        ("«<p>Saved</p>»", not_used().into(), "log.info(\"Saved\")"),
        (
            "if (open) { «<p>Saved</p>» }",
            not_used().into(),
            "if (open) { log.info(\"Saved\") }",
        ),
    ]);
}

/// What a handler does is seen only where the body shows it.
#[test]
fn a_handler_shows_no_tag() {
    let handler = InProject {
        item: "Save",
        before: "component Save() {\n  mut boolean saved = false\n  mut number left = 3",
        after: "  if (saved) { <p>Saved, @{left}</p> }\n}\n",
        ..FUNCTION
    };
    handler.assert_mistakes(vec![
        (
            "<button on:click=@{() => { «<p>Saved</p>» }}>Save</button>",
            not_used().into(),
            "<button on:click=@{() => { saved = true }}>Save</button>",
        ),
        (
            "<button on:click=@{() => {\n  while (left > 0) {\n    «<p>One</p>»\n    left -= 1\n  }\n}}>Save</button>",
            not_used().into(),
            "<button on:click=@{() => {\n  while (left > 0) { left -= 1 }\n}}>Save</button>",
        ),
        (
            "function void save() {\n  saved = true\n  «<p>Saved</p>»\n}\n<button on:click=@{save}>Save</button>",
            not_used().into(),
            "function void save() { saved = true }\n<button on:click=@{save}>Save</button>",
        ),
    ]);
}
