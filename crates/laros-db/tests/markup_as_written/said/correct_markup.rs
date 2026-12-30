//! Everyday markup that a browser builds as it's written. An error on any of it would be the worst that the check could
//! do, so each piece is what looks most like a mistake: a link around a box, a list in an item, rows from a component.

use super::assert_right;

/// Components that are used below, each in an element that can hold it.
const COMPONENTS: &str = "\
record Plan { string id; string name; number price; boolean isOpen }

component Row(Plan plan) {
  <tr><th scope=\"row\">@{plan.name}</th><Price plan=@{plan} /></tr>
}

component Price(Plan plan) {
  <td>@{plan.price}</td>
}

component Item(string name) {
  <li>@{name}</li>
}

component Choice(string name) {
  <option value=@{name}>@{name}</option>
}

component Term(string name) {
  <dt>@{name}</dt>
  <dd>What it means</dd>
}

component Icon() {
  <svg viewBox=\"0 0 8 8\" aria-hidden=\"true\"><Dot /></svg>
}

component Dot() {
  <circle cx=\"4\" cy=\"4\" r=\"4\" />
}

component Card(Markup children) {
  <article class=\"card\">@{children}</article>
}

component Quiet(Markup children) {
  <small>@{children}</small>
}

component Grid(Markup head, Markup children) {
  <table><thead>@{head}</thead><tbody>@{children}</tbody></table>
}

component Search() {
  <form action=\"/search\"><input name=\"q\" /></form>
}
";

#[test]
fn text_with_marks_and_links_in_a_paragraph() {
    assert_right(
        COMPONENTS,
        &[
            r#"<p>Read <a href="/help">the <b>help</b></a>, or <span>call <i>@{x}</i></span>.</p>"#,
            r#"<p><img src="/a.png" alt="A tree" /><br /><label>Name <input name="a" /></label></p>"#,
            "<p><button><Icon /> Open</button> <Quiet>@{x}</Quiet></p>",
            "<p>@if (b) { <em>@{x}</em> } else { \"None\" }</p>",
            "<p>@for (string s of xs; key s) { <code>@{s}</code> }</p>",
            "<p>@{children}</p>",
            "<blockquote><p>Good</p><footer><cite>Asha</cite></footer></blockquote>",
            "<p>One</p>\n  <p>Two</p>\n  <div>Three</div>",
            "<ruby>漢<rp>(</rp><rt>kan</rt><rp>)</rp>字<rp>(</rp><rt>ji</rt><rp>)</rp></ruby>",
        ],
    );
}

#[test]
fn a_link_and_a_button_around_other_elements() {
    assert_right(
        COMPONENTS,
        &[
            r#"<a href="/plans"><div><h2>Pro</h2><p>All of it</p></div></a>"#,
            r#"<a href="/plans"><Card><p>Pro</p></Card></a>"#,
            r#"<a href="/plans"><Icon /></a>
  <a href="/help">Help</a>"#,
            r#"<button><svg viewBox="0 0 8 8"><path d="M0 0h8" /></svg> Open</button>"#,
            "<button><Icon /></button>\n  <button><div>Close</div></button>",
            r#"<nav><ul><li><a href="/">Home</a></li><li><a href="/plans">Plans</a></li></ul></nav>"#,
            "<h2><span>Plans</span> <small>All</small></h2>",
        ],
    );
}

#[test]
fn lists_in_items_and_groups_of_terms() {
    assert_right(
        COMPONENTS,
        &[
            "<ul><li>Tea<ul><li>Green</li><li>Black</li></ul></li></ul>",
            r#"<ol><li><p>One</p><ul><Item name="a" /></ul></li></ol>"#,
            "<ul>@for (string s of xs; key s) { <Item name=@{s} /> }</ul>",
            "<ul>@if (xs.length == 0) { <li>None</li> }@for (string s of xs; key s) { <li>@{s}</li> }</ul>",
            "<dl><dt>Price</dt><dd>5</dd><dd>6</dd></dl>",
            "<dl><div><dt>Price</dt><dd>5</dd></div><div><dt>Size</dt><dd>6</dd></div></dl>",
            "<dl>@for (string s of xs; key s) { <div><Term name=@{s} /></div> }<Term name=\"b\" /></dl>",
            "<details><summary>More <Icon /></summary><p>All of it</p><ul><li>One</li></ul></details>",
            "<figure><picture><source srcset=\"/a.avif\" type=\"image/avif\" /><img src=\"/a.png\" alt=\"A tree\" /></picture><figcaption><p>A tree</p></figcaption></figure>",
        ],
    );
}

#[test]
fn a_table_with_all_of_its_parts() {
    let plans = r#"List<Plan> plans = [Plan { id: "a", name: "Pro", price: 5, isOpen: true }]"#;
    let with_plans = |markup: &str| format!("{plans}\n  {markup}");
    assert_right(
        COMPONENTS,
        &[
            r#"<table>
    <caption>Plans <small>All</small></caption>
    <colgroup><col /><col span="2" /></colgroup>
    <thead><tr><th>Name</th><th colspan="2">Price</th></tr></thead>
    <tbody><tr><th>Pro</th><td>5</td><td><p>All</p><ul><li>One</li></ul></td></tr></tbody>
    <tbody><tr><td colspan="3"><table><tbody><tr><td>1</td></tr></tbody></table></td></tr></tbody>
    <tfoot><tr><td>Total</td><td colspan="2">5</td></tr></tfoot>
  </table>"#,
            &with_plans(
                "<table><tbody>@for (Plan plan of plans; key plan.id) { <Row plan=@{plan} /> }</tbody></table>",
            ),
            &with_plans(
                "<table><tbody>@for (Plan plan of plans; key plan.id) { <tr><Price plan=@{plan} />@if (plan.isOpen) { <td>Open</td> } else { <td></td> }</tr> }</tbody></table>",
            ),
            &with_plans(
                "<Grid head=@{<tr><th>Name</th><th>Price</th></tr>}>@for (Plan plan of plans; key plan.id) { <Row plan=@{plan} /> }</Grid>",
            ),
            "<table><tbody>@if (xs.length == 0) { <tr><td>None</td></tr> } else { <tr><td>@{xs.length}</td></tr> }</tbody></table>",
            "<table><tbody>@{children}</tbody></table>",
            "<table>@{children}</table>",
            r#"<table><tbody><tr><td><form action="/a"><input name="a" /></form></td></tr></tbody></table>"#,
        ],
    );
}

#[test]
fn forms_side_by_side_with_their_fields() {
    assert_right(
        COMPONENTS,
        &[
            r#"<Search />
  <form action="/a"><fieldset><legend>Name</legend><label>First <input name="a" /></label></fieldset></form>"#,
            r#"<div><form action="/a"><button>Save</button></form><div><Search /></div></div>"#,
            r#"<select name="a">@for (string s of xs; key s) { <option value=@{s}>@{s}</option> }</select>"#,
            r#"<select name="a"><option value="">None</option><optgroup label="More">@for (string s of xs; key s) { <Choice name=@{s} /> }</optgroup><hr /></select>"#,
            r#"<input name="a" list="names" />
  <datalist id="names">@for (string s of xs; key s) { <Choice name=@{s} /> }</datalist>"#,
            r#"<textarea name="a">Hello @{x}</textarea>"#,
        ],
    );
}

#[test]
fn a_drawing_with_html_in_a_foreign_object() {
    assert_right(
        COMPONENTS,
        &[
            r#"<svg viewBox="0 0 8 8"><title>A dot</title><g><Dot /><text x="1" y="1">Hello <tspan>@{x}</tspan></text></g></svg>"#,
            r#"<svg viewBox="0 0 8 8"><foreignObject width="8" height="8"><div><p>@{x}</p><ul><li>One</li></ul></div></foreignObject></svg>"#,
            r#"<svg viewBox="0 0 8 8"><a href="/plans"><Dot /></a>@for (string s of xs; key s) { <rect width="1" height="1" /> }</svg>"#,
            r#"<svg viewBox="0 0 8 8"><defs><linearGradient id="a"><stop offset="0" /></linearGradient></defs><circle cx="4" cy="4" r="4" fill="url(#a)" /></svg>"#,
        ],
    );
}

/// A part whose surroundings stand in the component that shows it.
#[test]
fn a_part_at_the_top_of_a_component() {
    assert_right(
        COMPONENTS,
        &[
            "<tr><td>@{x}</td></tr>",
            "<td>@{x}</td>\n  <td>@{xs.length}</td>",
            "<thead><tr><th>@{x}</th></tr></thead>",
            "<li>@{x}</li>",
            "<option>@{x}</option>",
            "<dt>@{x}</dt>\n  <dd>@{x}</dd>",
            r#"<rect width="1" height="1" />"#,
            "if (b) { <tr><td>@{x}</td></tr> } else { <div>@{x}</div> }",
        ],
    );
}
