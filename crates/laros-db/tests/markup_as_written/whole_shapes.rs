//! What the check reads of a body, all of it: each outline holds every node of every template, with what it was written
//! as behind it.

use crate::shown::outlines_in;

fn assert_outline(files: &[(&str, &str)], expected: &str) {
    let found = outlines_in(files);
    assert_eq!(found.trim_end(), expected.trim(), "is\n{found}");
}

#[test]
fn a_component_with_everything_that_markup_can_hold() {
    let panel = "component Panel(string title, Markup? children = null, Markup? footer = null) {
  <h2>@{title}</h2>
  children
  if (footer != null) { footer }
}
";
    let everything = r#"import { Panel } from "./panel.component"

union Mode = Dark | Light

component Everything(Markup children, SafeHtml html, string name, boolean open, Mode mode, List<string> names) {
  mut number count = 0
  <!-- Two tops, of which one is a branch. -->
  if (open) { <hr /> }
  <section class="all" on:click=@{() => count += 1}>
    Hi @{name}, <b>you</b>&nbsp;
    @{children}@{html}
    @if (open) { <i>a</i> } else if (count > 3) { <u>b</u> } else { <Panel title="c">d</Panel> }
    @for (string n of names; key n) { <li>@{n}</li> }
    @match (mode) { Dark => <svg><circle /></svg>; Light => { <input type="hidden" name="m" /> } }
    <Boundary>
      <Panel title="Top">
        <em>In</em>
        <slot footer><button>Save</button></slot>
      </Panel>
      @catch (err, ctx) { <p>Not now.</p> }
    </Boundary>
  </section>
  style { .all { color: red; } }
}
"#;
    assert_outline(
        &[
            ("components/all.component.lr", everything),
            ("components/panel.component.lr", panel),
        ],
        r#"
template 0
  Branch(If): if (open)
    hr Html: <hr />
  section Html: <section class="all" on:click=@{() => count += 1}>
    Text { blank: false }: "Hi "
    TextHole: @{name}
    Text { blank: false }: ", "
    b Html: <b>
      Text { blank: false }: "you"
    Text { blank: false }: "&nbsp; "
    Insert 0 children: @{children}
    Unchecked: @{html}
    Text { blank: true }: " "
    Branch(If): @if (open)
      i Html: <i>
        Text { blank: false }: "a"
      u Html: <u>
        Text { blank: false }: "b"
      Use Panel children=template 1: <Panel title="c">
    Text { blank: true }: " "
    Branch(For): @for (string n of names; key n)
      li Html: <li>
        TextHole: @{n}
    Text { blank: true }: " "
    Branch(Match): @match (mode)
      svg Svg: <svg>
        circle Svg: <circle />
      input Html type="hidden": <input type="hidden" name="m" />
    Text { blank: true }: " "
    Branch(Boundary): <Boundary>
      Use Panel children=template 2 footer=template 3: <Panel title="Top">
      Text { blank: true }: " "
      p Html: <p>
        Text { blank: false }: "Not now."
template 1
  Text { blank: false }: "d"
template 2
  em Html: <em>
    Text { blank: false }: "In"
  Text { blank: true }: " "
template 3
  button Html: <button>
    Text { blank: false }: "Save"
template 0
  h2 Html: <h2>
    TextHole: @{title}
  Insert 1 children: @{children}
  Branch(If): if (footer != null)
    Insert 2 footer: @{footer}
"#,
    );
}

#[test]
fn the_html_and_the_body_of_the_root_layout_are_no_elements() {
    let root = r#"layout Root(Markup children) {
  head { title: "Home" }
  <html lang="en">
    <body class="page">
      <header>Top</header>
      <main>@{children}</main>
    </body>
  </html>
}
"#;
    assert_outline(
        &[("routes/layout.lr", root)],
        r#"
template 0
  header Html: <header>
    Text { blank: false }: "Top"
  Text { blank: true }: " "
  main Html: <main>
    Insert 0 children: @{children}
"#,
    );
}

/// A prop's default, a constant, what an inner function gives back, and what's kept in state. The template of what's
/// shown comes where the markup first leads to it.
#[test]
fn markup_that_is_written_to_be_shown_elsewhere_has_a_template_of_its_own() {
    let kept = r#"record Contact { string id; string name }

function Markup contactRow(Contact c) {
  return <tr><td>@{c.name}</td></tr>
}

component Kept(Contact first, Markup badge = <i>new</i>) {
  Markup greeting = <p>Hello</p>
  derived Markup row = contactRow(first)
  mut Markup? shown = null
  function Markup cell(string text) { return <td>@{text}</td> }
  function void show() { shown = <b>now</b> }
  <table>
    <tbody>@{row}<tr>@{cell("a")}</tr></tbody>
  </table>
  greeting
  badge
  if (shown != null) { shown }
  <button on:click=@{show}>Show</button>
}
"#;
    assert_outline(
        &[("components/kept.component.lr", kept)],
        r#"
template 0
  tr Html: <tr>
    td Html: <td>
      TextHole: @{c.name}
template 0
template 1
  i Html: <i>
    Text { blank: false }: "new"
template 0
  table Html: <table>
    tbody Html: <tbody>
      Shown(1): @{row}
      tr Html: <tr>
        Shown(2): @{cell("a")}
  Shown(3): @{greeting}
  Insert 1 badge: @{badge}
  Branch(If): if (shown != null)
    Unchecked: @{shown}
  button Html: <button on:click=@{show}>
    Text { blank: false }: "Show"
template 1
  Use contactRow: @{contactRow(first)}
template 2
  td Html: <td>
    TextHole: @{text}
template 3
  p Html: <p>
    Text { blank: false }: "Hello"
template 4
  b Html: <b>
    Text { blank: false }: "now"
"#,
    );
}

/// What a body hands to another one: a function that gives markup, a slot, and an argument of a call, by its place. A
/// store shows its content where its tag stands, and a built-in component is the element that it shows.
#[test]
fn markup_that_is_handed_to_another_body_and_tags_that_show_as_an_element() {
    let cart = "store Cart {\n  mut number count = 0\n}\n";
    let file = r#"import { Cart } from "~/lib/cart.store"

function Markup framed(string title, Markup inside) {
  return <p>@{title}@{inside}</p>
}

component Contacts(List<string> names, ((string) => Markup) row, Markup? none = null) {
  <ul>@for (string name of names; key name) { row(name) }</ul>
  none ?? <i>None</i>
}

component Hands(List<string> names, boolean open, ImageAsset plans) {
  <Contacts names=@{names} row=@{(string name) => <li>@{name}</li>}><slot none><b>No one</b></slot></Contacts>
  framed("Hello", <u>you</u>)
  <Cart><hr /></Cart>
  <Modal open=@{open} label="Plans">Pro</Modal>
  <Image src=@{plans} alt="" />
}
"#;
    assert_outline(
        &[
            ("components/hands.component.lr", file),
            ("lib/cart.store.lr", cart),
        ],
        r#"
template 0
  p Html: <p>
    TextHole: @{title}
    Insert 1 inside: @{inside}
template 0
  ul Html: <ul>
    Branch(For): @for (string name of names; key name)
      Insert 1 row: @{row(name)}
  Branch(If): @{none ?? <i>None</i>}
    Insert 2 none: @{none}
    i Html: <i>
      Text { blank: false }: "None"
template 0
  Use Contacts row=template 1 none=template 2: <Contacts names=@{names} row=@{(string name) => <li>
  Use framed 1=template 3: @{framed("Hello", <u>you</u>)}
  Branch(Store): <Cart>
    hr Html: <hr />
  dialog Html: <Modal open=@{open} label="Plans">
    Text { blank: false }: "Pro"
  img Html: <Image src=@{plans} alt="" />
template 1
  li Html: <li>
    TextHole: @{name}
template 2
  b Html: <b>
    Text { blank: false }: "No one"
template 3
  u Html: <u>
    Text { blank: false }: "you"
"#,
    );
}
