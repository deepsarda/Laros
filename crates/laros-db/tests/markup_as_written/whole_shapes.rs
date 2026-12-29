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
template
  Branch(If): if (open)
    hr Html: <hr />
  section Html: <section class="all" on:click=@{() => count += 1}>
    Text { blank: false }: "Hi "
    TextHole: @{name}
    Text { blank: false }: ", "
    b Html: <b>
      Text { blank: false }: "you"
    Text { blank: false }: "&nbsp; "
    Placeholder(Value): @{children}
    Placeholder(SafeHtml): @{html}
    Text { blank: true }: " "
    Branch(If): @if (open)
      i Html: <i>
        Text { blank: false }: "a"
      u Html: <u>
        Text { blank: false }: "b"
      Placeholder(Use): <Panel title="c">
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
      Placeholder(Use): <Panel title="Top">
      Text { blank: true }: " "
      p Html: <p>
        Text { blank: false }: "Not now."
template
  Text { blank: false }: "d"
template
  em Html: <em>
    Text { blank: false }: "In"
  Text { blank: true }: " "
template
  button Html: <button>
    Text { blank: false }: "Save"
template
  h2 Html: <h2>
    TextHole: @{title}
  Placeholder(Value): @{children}
  Branch(If): if (footer != null)
    Placeholder(Value): @{footer}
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
template
  header Html: <header>
    Text { blank: false }: "Top"
  Text { blank: true }: " "
  main Html: <main>
    Placeholder(Value): @{children}
"#,
    );
}

/// A prop's default, a constant, what a function gives back, inside of the body too, and what's kept in state.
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
template
template
  tr Html: <tr>
    td Html: <td>
      TextHole: @{c.name}
template
template
  i Html: <i>
    Text { blank: false }: "new"
template
  table Html: <table>
    tbody Html: <tbody>
      Placeholder(Value): @{row}
      tr Html: <tr>
        Placeholder(Value): @{cell("a")}
  Placeholder(Value): @{greeting}
  Placeholder(Value): @{badge}
  Branch(If): if (shown != null)
    Placeholder(Value): @{shown}
  button Html: <button on:click=@{show}>
    Text { blank: false }: "Show"
template
  p Html: <p>
    Text { blank: false }: "Hello"
template
  td Html: <td>
    TextHole: @{text}
template
  b Html: <b>
    Text { blank: false }: "now"
"#,
    );
}
