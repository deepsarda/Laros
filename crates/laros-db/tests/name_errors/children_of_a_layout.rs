//! "A layout puts `children` exactly once, outside every branch", so that the page never disappears because of a
//! condition (Language specification → Markup → Slots, rule 6). A component may put its own wherever it likes.

use laros_diagnostics::messages::{S191, S208};

use crate::{Expected, assert_errors, assert_no_errors, error, unknown, unknown_component};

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

fn nowhere() -> Expected {
    error(S208::NoChildren {})
}

#[test]
fn a_layout_that_never_shows_its_page_is_an_error() {
    for file in [
        "layout Root(Markup «children») { <main></main> }",
        "layout Root(Markup «children») {}",
        "layout Root(Markup «children») {\n  <header>Shop</header>\n  <footer>Bye</footer>\n}",
        // Only text: without its `@{…}`, with an `@` alone, or in a comment.
        "layout Root(Markup «children») { <main>children</main> }",
        "layout Root(Markup «children») { <main>@children</main> }",
        "layout Root(Markup «children») {\n  <main></main>\n  <!-- @{children} -->\n}",
        // Without the parameter, at the name.
        "layout «Root»() { <header>Top</header> }",
        "layout «Root»(Markup content) { <main>@{content}</main> }",
        // Its `children` are those of the component beside it.
        "layout Root(Markup «children») { <main></main> }\ncomponent Card(Markup children) { <div>@{children}</div> }",
    ] {
        for path in [ROOT, INNER] {
            println!("{path}\n{file}");
            assert_errors(&[(path, file)], &[nowhere()]);
        }
    }
}

/// As in Astro and in older Svelte. That the page isn't shown is the same mistake, and has no error of its own.
#[test]
fn a_slot_shows_no_page() {
    for file in [
        "layout Root(Markup children) { <main><«slot» /></main> }",
        "layout Root(Markup children) {\n  <main><«slot» /></main>\n}\n",
    ] {
        let prop = "children";
        println!("{file}");
        assert_errors(&[(ROOT, file)], &[error(S208::SlotInNoComponent { prop })]);
    }
}

/// As in React Router: the tag is a name that isn't there, too.
#[test]
fn an_outlet_shows_no_page() {
    let file = "layout Root(Markup «children») { <main><«Outlet» /></main> }";
    assert_errors(&[(ROOT, file)], &[nowhere(), unknown_component("Outlet")]);
}

/// Each names what's missing, or shows that `children` is meant to be there.
#[test]
fn children_with_another_mistake_have_that_error_alone() {
    let name = "children";
    let in_text = error(S191::Name { name }).rewritten_to_do("@{children}");
    // As in React.
    let braces = "layout Root(Markup children) { <main>«{children}»</main> }";
    assert_errors(&[(ROOT, braces)], &[in_text]);

    let no_parameter = "layout Root() { <main>@{«children»}</main> }";
    assert_errors(&[(ROOT, no_parameter)], &[unknown(name, None)]);

    let both = layout(
        "  if (open) { <main>@{«children»}</main> } else {\n    <div>@{«children»}</div>\n  }",
    );
    assert_errors(&[(ROOT, &both)], &[inside("an `if`"), inside("an `if`")]);

    let one_in_a_branch =
        layout("  <main>@{children}</main>\n  if (open) { <aside>@{«children»}</aside> }");
    assert_errors(&[(ROOT, &one_in_a_branch)], &[inside("an `if`")]);
}

#[test]
fn a_layout_that_shows_its_page_twice_is_an_error() {
    let again = || error(S208::ChildrenTwice {});
    let rows = [
        (
            "  <aside>@{children}</aside>\n  <main>@{«children»}</main>",
            vec![again()],
        ),
        (
            "  <aside>@{children}</aside>\n  <main>@{«children»}</main>\n  <footer>@{«children»}</footer>",
            vec![again(), again()],
        ),
        (
            "  <Card title=@{children}>@{«children»}</Card>",
            vec![again()],
        ),
    ];
    for (row, expected) in rows {
        for path in [ROOT, INNER] {
            let file = layout(row);
            println!("{path}\n{file}");
            assert_errors(&[(path, &file)], &expected);
        }
    }
}

/// What a function or a component does with them isn't followed.
#[test]
fn a_layout_shows_its_page_in_any_way() {
    for body in [
        "  children",
        "  <Card title=@{children}>Menu</Card>",
        "  Markup page = children\n  <main>@{page}</main>",
        "  function Markup framed() { return <main>@{children}</main> }\n  <div>@{framed()}</div>",
    ] {
        let file = layout(body);
        println!("{file}");
        assert_no_errors(&[(ROOT, &file)]);
    }
}

#[test]
fn a_component_shows_its_children_as_often_as_it_likes() {
    for body in [
        "<div>@{children}</div>\n  <div>@{children}</div>",
        "<p>Nothing</p>",
    ] {
        let file = format!("component Panel(Markup children) {{\n  {body}\n}}\n");
        println!("{file}");
        assert_no_errors(&[(COMPONENT, &file)]);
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
