//! Markup that one body hands to another: what's written between its tags, in a slot or in a prop. The error is at that
//! markup, and says who puts it where it doesn't fit.

use super::assert_uses;

const NOTES: &str = "component Badge(string label) {
  <div class=\"badge\">@{label}</div>
}

component Tag(string label) {
  <span class=\"badge\">@{label}</span>
}

component Note(Markup children) {
  <p class=\"note\">@{children}</p>
}

component Help(Markup children) {
  <section><h2>Help</h2><Note>@{children}</Note></section>
}

component Loud(Markup children) {
  <Note><b>@{children}</b></Note>
}
";

#[test]
fn what_stands_between_the_tags_of_a_component() {
    assert_uses(
        NOTES,
        &[
            // The example of the check itself.
            (
                "<div><Note>Prices are monthly.</Note><Note><ul><li>Cancel at any time.</li></ul></Note></div>",
                &["Shown: Closed: <ul>, by <p> of Note"],
                "<div><Note>Prices are monthly.</Note><Note><b>Cancel at any time.</b></Note></div>",
            ),
            (
                r#"<Note><b><Badge label="New" /></b></Note>"#,
                &[
                    r#"Shown: Closed: <Badge label="New" />, which starts with <div>, by <p> of Note"#,
                ],
                r#"<Note><b><Tag label="New" /></b></Note>"#,
            ),
            // `Help` hands it on to `Note`, and `Loud` with an element of its own around it.
            (
                "<Help><div>Call us.</div></Help>",
                &["Shown: Closed: <div>, by <p> of Note"],
                "<Help><i>Call us.</i></Help>",
            ),
            (
                "<Loud><div>Call us.</div></Loud>",
                &["Shown: Closed: <div>, by <p> of Note"],
                "<Loud><i>Call us.</i></Loud>",
            ),
        ],
    );
}

#[test]
fn the_content_of_a_component_that_is_a_link_or_stands_in_one() {
    let components = r#"component Tile(Markup children) {
  <a href="/plans"><div class="tile">@{children}</div></a>
}

component Box(Markup children) {
  <div class="box">@{children}</div>
}
"#;
    assert_uses(
        components,
        &[
            (
                r#"<Tile>Pro <a href="/help">?</a></Tile>"#,
                &[r#"Shown: Closed: <a href="/help">, by <a> of Tile"#],
                r#"<Box>Pro <a href="/help">?</a></Box>"#,
            ),
            // `Box` is no link, but there's one around it.
            (
                r#"<a href="/plans"><Box>Pro <a href="/help">?</a></Box></a>"#,
                &[r#"Shown: Closed: <a href="/help">, by <a>"#],
                r#"<a href="/plans"><Box>Pro <b>?</b></Box></a>"#,
            ),
            // Whatever stands in `Tile`, it can't stand in a link itself.
            (
                r#"<a href="/plans"><Tile>Pro</Tile></a>"#,
                &["Shown: Closed: <Tile>, which starts with <a>, by <a>"],
                r#"<a href="/plans"><Box>Pro</Box></a>"#,
            ),
        ],
    );
}

#[test]
fn the_rows_of_a_table() {
    let components = "component Bare(Markup children) {
  <table>@{children}</table>
}

component Grid(Markup children) {
  <table><tbody>@{children}</tbody></table>
}

component Line(Markup children) {
  <tr class=\"line\">@{children}</tr>
}

component Row(string name) {
  <tr><td>@{name}</td></tr>
}
";
    assert_uses(
        components,
        &[
            (
                r#"<Bare><tr class="a"><td>1</td></tr><tr class="b"><td>2</td></tr></Bare>"#,
                &[r#"Shown: Added tbody: <tr class="a"> + <tr class="b">, by <table> of Bare"#],
                r#"<Bare><tbody><tr class="a"><td>1</td></tr><tr class="b"><td>2</td></tr></tbody></Bare>"#,
            ),
            (
                r#"<Bare><Row name="a" /></Bare>"#,
                &[
                    r#"Shown: Added tbody: <Row name="a" />, which starts with <tr>, by <table> of Bare"#,
                ],
                r#"<Grid><Row name="a" /><tr><td>2</td></tr></Grid>"#,
            ),
            (
                "<Grid>Nothing yet</Grid>",
                &[r#"Shown: Moved: "Nothing yet", by <table> of Grid"#],
                "<Grid><tr><td>Nothing yet</td></tr></Grid>",
            ),
            // The table is around `Line` only where that's used.
            (
                "<Line><div>1</div></Line>",
                &["Shown: Moved: <div>, by <tr> of Line"],
                "<Line><td>1</td></Line>",
            ),
        ],
    );
}

#[test]
fn a_slot_and_a_prop() {
    let components = "component Badge(string label) {
  <div class=\"badge\">@{label}</div>
}

component Panel(Markup title, Markup children, Markup? footer = null) {
  <h2>@{title}</h2>
  <div>@{children}</div>
  <p>@{footer ?? nothing}</p>
}

component Hint(Markup? text = null) {
  <p>@{text ?? <i>None</i>}</p>
}

component Empty(Markup? text = null) {
  <div>@{text ?? <p>None</p>}</div>
}
";
    assert_uses(
        components,
        &[
            // The same `<div>` fits as the content, and not in the slot.
            (
                "<Panel title=@{<i>Plans</i>}>Pro<slot footer><div>Monthly</div></slot></Panel>",
                &["Shown: Closed: <div>, by <p> of Panel"],
                "<Panel title=@{<i>Plans</i>}><div>Pro</div><slot footer><b>Monthly</b></slot></Panel>",
            ),
            (
                "<Panel title=@{<h3>Plans</h3>}>Pro</Panel>",
                &["Shown: Closed: <h3>, by <h2> of Panel"],
                "<Panel title=@{<i>Plans</i>}><h3>Pro</h3></Panel>",
            ),
            (
                r#"<Panel title=@{<i>Plans</i>} footer=@{<Badge label="New" />}>Pro</Panel>"#,
                &[
                    r#"Shown: Closed: <Badge label="New" />, which starts with <div>, by <p> of Panel"#,
                ],
                r#"<Panel title=@{<i>Plans</i>} footer=@{<b>New</b>}><Badge label="New" /></Panel>"#,
            ),
            (
                "<Hint text=@{<div>Monthly</div>} />",
                &["Shown: Closed: <div>, by <p> of Hint"],
                "<Hint />",
            ),
            // What a component shows where nothing's handed over is markup of its own.
            (
                "<p><Empty /></p>",
                &["Shown: Closed: <Empty />, which starts with <div>, by <p>"],
                "<div><Empty /></div>",
            ),
        ],
    );
}

#[test]
fn a_function_that_gives_a_row() {
    let components = "component Contacts(List<string> names, ((string) => Markup) row) {
  <table><tbody>@for (string name of names; key name) { row(name) }</tbody></table>
}

component Row(string name) {
  <tr><td>@{name}</td></tr>
}

function Markup line(string name) {
  return <div>@{name}</div>
}

function Markup cells(string name) {
  return <tr><td>@{name}</td></tr>
}
";
    assert_uses(
        components,
        &[
            (
                "<Contacts names=@{xs} row=@{(string s) => <div>@{s}</div>} />",
                &["Shown: Moved: <div>, by <table> of Contacts"],
                "<Contacts names=@{xs} row=@{(string s) => <tr><td>@{s}</td></tr>} />",
            ),
            (
                "<Contacts names=@{xs} row=@{(string s) => <td>@{s}</td>} />",
                &["Shown: Added tr: <td>, by <tbody> of Contacts"],
                "<Contacts names=@{xs} row=@{(string s) => <Row name=@{s} />} />",
            ),
            // Handed over by its name.
            (
                "<Contacts names=@{xs} row=@{line} />",
                &["Shown: Moved: @{line}, which starts with <div>, by <table> of Contacts"],
                "<Contacts names=@{xs} row=@{cells} />",
            ),
            // The same with a function of the body.
            (
                "function Markup own(string s) { return <div>@{s}</div> }\n<Contacts names=@{xs} row=@{own} />",
                &["Shown: Moved: <div>, by <table> of Contacts"],
                "function Markup own(string s) { return <tr><td>@{s}</td></tr> }\n<Contacts names=@{xs} row=@{own} />",
            ),
        ],
    );
}
