//! "A layout puts `children` exactly once, outside every branch", so that the page never disappears because of a
//! condition (Language specification → Markup → Slots, rule 6). A component may put its own wherever it likes.

use laros_diagnostics::messages::S208;

use crate::{Expected, assert_errors, assert_no_errors, error};

const ROOT: &str = "routes/layout.lr";
const INNER: &str = "routes/(app)/layout.lr";
const COMPONENT: &str = "ui/panel.component.lr";

fn inside(branch: &str) -> Expected {
    error(S208::ChildrenInABranch { branch })
}

#[test]
fn a_layout_that_puts_its_page_in_a_branch_is_an_error() {
    let rows = [
        (
            "  if (open) { <main>@{«children»}</main> }",
            inside("an `if`"),
        ),
        (
            "  if (open) { <p>Menu</p> } else { <main>@{«children»}</main> }",
            inside("an `if`"),
        ),
        (
            "  <main>@if (open) { <div>@{«children»}</div> }</main>",
            inside("an `@if`"),
        ),
        (
            "  <main>@{if (open) «children» else nothing}</main>",
            inside("an `if`"),
        ),
        (
            "  match (plan) {\n    Free => <p>Free</p>\n    Pro => <main>@{«children»}</main>\n  }",
            inside("a `match`"),
        ),
        (
            "  <main>@match (plan) { Free => <p>Free</p>; Pro => <div>@{«children»}</div> }</main>",
            inside("a `@match`"),
        ),
        (
            "  <ul>@for (string name of names; key name) { <li>@{«children»}</li> }</ul>",
            inside("a `@for`"),
        ),
    ];
    for (row, expected) in rows {
        for path in [ROOT, INNER] {
            let file = layout(row);
            println!("{path}\n{file}");
            assert_errors(&[(path, &file)], std::slice::from_ref(&expected));
        }
    }
}

fn layout(body: &str) -> String {
    format!(
        "\
union Plan = Free | Pro
layout Shell(Markup children) {{
  mut boolean open = true
  mut Plan plan = Free
  List<string> names = [\"a\"]
  <button on:click=@{{() => {{ open = !open; plan = Pro }}}}>@{{names.length}}</button>
{body}
}}
component Card(Markup children, Markup? title) {{ <div>@{{title ?? nothing}} @{{children}}</div> }}
"
    )
}

#[test]
fn a_layout_may_have_branches_beside_its_page() {
    for body in [
        "  <main>@{children}</main>",
        "  if (open) { <nav>Menu</nav> }\n  <main>@{children}</main>",
        "  <main>@if (open) { <nav>Menu</nav> } @{children}</main>",
        "  match (plan) {\n    Free => <p>Free</p>\n    Pro => nothing\n  }\n  <main>@{children}</main>",
        "  <ul>@for (string name of names; key name) { <li>@{name}</li> }</ul>\n  <main>@{children}</main>",
        // The class changes, and the page stays.
        "  <main class:open=@{open}>@{children}</main>",
        "  <main class=@{if (open) \"open\" else \"shut\"}>@{children}</main>",
        // "The rule follows `children` into a component the layout hands them to", and this one puts them once.
        "  <Card title=@{if (open) <b>Open</b> else null}>@{children}</Card>",
        "  <Card title=@{if (open) <b>Open</b> else null} children=@{children} />",
        "  <Boundary>\n    <main>@{children}</main>\n    @catch (err, ctx) { <p>Something went wrong.</p> }\n  </Boundary>",
        // The branch's own component has children of its own.
        "  if (open) { <Card>Menu</Card> }\n  <main>@{children}</main>",
    ] {
        for path in [ROOT, INNER] {
            let file = layout(body);
            println!("{path}\n{file}");
            assert_no_errors(&[(path, &file)]);
        }
    }
}

#[test]
fn a_component_may_put_its_children_in_a_branch() {
    for body in [
        "  if (open) { <div>@{children}</div> }",
        "  <div>@if (open) { <p>@{children}</p> }</div>",
        "  <div>@{if (open) children else nothing}</div>",
    ] {
        let file = format!(
            "component Panel(Markup children) {{\n  mut boolean open = true\n  <button on:click=@{{() => open = !open}}>Open</button>\n{body}\n}}\n"
        );
        println!("{file}");
        assert_no_errors(&[(COMPONENT, &file)]);
    }
}
