//! A component in the elements around its tag: what's at its top, and what's deeper in it.

use super::{assert_uses, mistakes_in};

const TABLE_PARTS: &str = "component Row(string name) {
  <tr><td>@{name}</td></tr>
}

component Cell(string name) {
  <td>@{name}</td>
}

component Item(string name) {
  <li>@{name}</li>
}

component Rows() {
  <Row name=\"a\" />
  <Row name=\"b\" />
}

component Items() {
  <ul><Item name=\"a\" /></ul>
}

component Marked() {
  <span><Item name=\"a\" /></span>
}
";

#[test]
fn a_row_and_a_cell_of_a_table() {
    assert_uses(
        TABLE_PARTS,
        &[
            // Both go into one `<tbody>`, so it's one mistake.
            (
                r#"<table><Row name="a" /><Row name="b" /></table>"#,
                &[
                    r#"Shown: Added tbody: <Row name="a" /> + <Row name="b" />, which starts with <tr>, by <table>"#,
                ],
                r#"<table><tbody><Row name="a" /><Row name="b" /></tbody></table>"#,
            ),
            (
                "<table>@for (string s of xs; key s) { <Row name=@{s} /> }</table>",
                &["Shown: Added tbody: <Row name=@{s} />, which starts with <tr>, by <table>"],
                "<table><tbody>@for (string s of xs; key s) { <Row name=@{s} /> }</tbody></table>",
            ),
            (
                r#"<div><Row name="a" /></div>"#,
                &[r#"Shown: Dropped: <Row name="a" />, which starts with <tr>, by <div>"#],
                r#"<div><table><tbody><Row name="a" /></tbody></table></div>"#,
            ),
            (
                r#"<table><tbody><Cell name="a" /></tbody></table>"#,
                &[r#"Shown: Added tr: <Cell name="a" />, which starts with <td>, by <tbody>"#],
                r#"<table><tbody><tr><Cell name="a" /><td>b</td></tr></tbody></table>"#,
            ),
            (
                r#"<table><Cell name="a" /></table>"#,
                &[
                    r#"Shown: Added tbody, tr: <Cell name="a" />, which starts with <td>, by <table>"#,
                ],
                r#"<table><tbody><tr><Cell name="a" /></tr></tbody></table>"#,
            ),
            (
                r#"<ul><Cell name="a" /></ul>"#,
                &[r#"Shown: Dropped: <Cell name="a" />, which starts with <td>, by <ul>"#],
                r#"<ul><Item name="a" /></ul>"#,
            ),
            // Through a second component.
            (
                "<div><Rows /></div>",
                &["Shown: Dropped: <Rows />, which starts with <tr> of Row, by <div>"],
                "<table><tbody><Rows /></tbody></table>",
            ),
        ],
    );
}

#[test]
fn an_item_of_a_list() {
    assert_uses(
        TABLE_PARTS,
        &[
            (
                r#"<ul><li>a <Item name="b" /></li></ul>"#,
                &[r#"Shown: Closed: <Item name="b" />, which starts with <li>, by <li>"#],
                r#"<ul><li>a <ul><Item name="b" /></ul></li></ul>"#,
            ),
            // The parser leaves this as it's written, though a list belongs around it.
            (
                r#"<ul><li><span><Item name="b" /></span></li></ul>"#,
                &[r#"Shown: Closed: <Item name="b" />, which starts with <li>, by <li>"#],
                r#"<div><Item name="b" /></div>"#,
            ),
            // Through a second component, whose own list keeps the two items apart, or whose `<span>` doesn't.
            (
                "<ul><li>a <Marked /></li></ul>",
                &["Shown: Closed: <Marked />, which holds <li> of Item, by <li>"],
                "<ul><li>a <Items /></li></ul>",
            ),
        ],
    );
}

#[test]
fn what_a_table_moves_out() {
    let components = r#"component Box(string name) {
  <div>@{name}</div>
}

component Hello() {
  "Hello"
}

component Search() {
  <input type="text" />
}

component Id() {
  <input type="hidden" name="id" />
}
"#;
    assert_uses(
        components,
        &[
            (
                r#"<table><tbody><tr><Box name="a" /></tr></tbody></table>"#,
                &[r#"Shown: Moved: <Box name="a" />, which starts with <div>, by <table>"#],
                r#"<table><tbody><tr><td><Box name="a" /></td></tr></tbody></table>"#,
            ),
            // A row on its own, without the table that's around it in the end.
            (
                r#"<tr><Box name="a" /></tr>"#,
                &[r#"Shown: Moved: <Box name="a" />, which starts with <div>, by <tr>"#],
                r#"<tr><td><Box name="a" /></td></tr>"#,
            ),
            (
                "<table><tbody><tr><Hello /></tr></tbody></table>",
                &["Shown: Moved: <Hello />, which starts with text, by <table>"],
                "<table><tbody><tr><td><Hello /></td></tr></tbody></table>",
            ),
            // Only an input that nobody sees may stand there.
            (
                "<table><Search /><tbody></tbody></table>",
                &[r#"Shown: Moved: <Search />, which starts with <input type="text">, by <table>"#],
                "<table><Id /><tbody></tbody></table>",
            ),
        ],
    );
}

#[test]
fn a_paragraph_around_a_component() {
    let components = "component Badge(string label) {
  <div class=\"badge\">@{label}</div>
}

component Tag(string label) {
  <span class=\"badge\">@{label}</span>
}

component Features(List<string> names) {
  <ul>@for (string name of names; key name) { <li>@{name}</li> }</ul>
}

component State(boolean open) {
  if (open) { <span>Open</span> } else { <div>Closed</div> }
}

component Line(string label) {
  <b><Badge label=@{label} /></b>
}
";
    assert_uses(
        components,
        &[
            // The example of the rule itself.
            (
                r#"<p>New: <Badge label="Sale" /></p>"#,
                &[r#"Shown: Closed: <Badge label="Sale" />, which starts with <div>, by <p>"#],
                r#"<p>New: <Tag label="Sale" /></p>"#,
            ),
            (
                "<p>It has: <Features names=@{xs} /></p>",
                &["Shown: Closed: <Features names=@{xs} />, which starts with <ul>, by <p>"],
                "<div>It has: <Features names=@{xs} /></div>",
            ),
            (
                r#"<p><b><i><Badge label="Sale" /></i></b></p>"#,
                &[r#"Shown: Closed: <Badge label="Sale" />, which starts with <div>, by <p>"#],
                r#"<p><b><i><Tag label="Sale" /></i></b></p>"#,
            ),
            // In every branch, also when only one has it.
            (
                "<p>The shop is <State open=@{b} /></p>",
                &["Shown: Closed: <State open=@{b} />, which starts with <div>, by <p>"],
                "<div>The shop is <State open=@{b} /></div>",
            ),
            (
                r#"<p>@if (b) { <Badge label="Sale" /> } else { <Tag label="New" /> }</p>"#,
                &[r#"Shown: Closed: <Badge label="Sale" />, which starts with <div>, by <p>"#],
                r#"<p>@if (b) { <Tag label="Sale" /> } else { <Tag label="New" /> }</p>"#,
            ),
            // Through a second component, which has an element of its own around it.
            (
                r#"<p><Line label="Sale" /></p>"#,
                &[r#"Shown: Closed: <Line label="Sale" />, which holds <div> of Badge, by <p>"#],
                r#"<section><Line label="Sale" /></section>"#,
            ),
            // In a `<button>`, a new part of the page begins.
            (
                r#"<p><span><Badge label="Sale" /></span></p>"#,
                &[r#"Shown: Closed: <Badge label="Sale" />, which starts with <div>, by <p>"#],
                r#"<p><button><Badge label="Sale" /></button></p>"#,
            ),
        ],
    );
}

#[test]
fn a_component_with_one_in_it_of_what_is_around_it() {
    let components = r#"component PriceTag(number amount) {
  <span class="price">@{amount} <a href="/help/prices">?</a></span>
}

component Total(number amount) {
  <div>Total: <PriceTag amount=@{amount} /></div>
}

component Price(number amount) {
  <span class="price">@{amount}</span>
}

component Save() {
  <button>Save</button>
}

component Search() {
  <form><input name="q" /></form>
}

component Title(string text) {
  <h2>@{text}</h2>
}

component Marked() {
  <span><h2>Home</h2></span>
}
"#;
    assert_uses(
        components,
        &[
            // The example of the check itself.
            (
                r#"<a href="/plans" class="tile"><h3>Pro</h3><PriceTag amount=@{5} /></a>"#,
                &["Shown: Closed: <PriceTag amount=@{5} />, which holds <a>, by <a>"],
                r#"<a href="/plans" class="tile"><h3>Pro</h3><Price amount=@{5} /></a>"#,
            ),
            (
                r#"<div><a href="/plans">Plans</a> <a href="/pro"><PriceTag amount=@{5} /></a></div>"#,
                &["Shown: Closed: <PriceTag amount=@{5} />, which holds <a>, by <a>"],
                r#"<div><a href="/plans">Plans</a> <PriceTag amount=@{5} /></div>"#,
            ),
            // Through a second component.
            (
                r#"<a href="/cart"><b><Total amount=@{5} /></b></a>"#,
                &["Shown: Closed: <Total amount=@{5} />, which holds <a> of PriceTag, by <a>"],
                r#"<div><a href="/cart">Cart</a> <Total amount=@{5} /></div>"#,
            ),
            (
                "<button><Save /></button>",
                &["Shown: Closed: <Save />, which starts with <button>, by <button>"],
                "<div><Save /></div>",
            ),
            (
                "<form><div><Search /></div></form>",
                &["Shown: Dropped: <Search />, which starts with <form>, by <form>"],
                "<div><form></form><Search /></div>",
            ),
            (
                r#"<h1><Title text="Home" /></h1>"#,
                &[r#"Shown: Closed: <Title text="Home" />, which starts with <h2>, by <h1>"#],
                r#"<h1><span><Title text="Home" /></span></h1>"#,
            ),
            // The `<button>` keeps the `<h2>` from the `<p>`, and the `<span>` of `Marked` keeps it from the `<h1>`.
            (
                r#"<p><button><h1><Title text="Home" /></h1></button></p>"#,
                &[r#"Shown: Closed: <Title text="Home" />, which starts with <h2>, by <h1>"#],
                "<p><button><h1><Marked /></h1></button></p>",
            ),
        ],
    );
}

#[test]
fn a_part_of_a_picture_and_a_field_for_text() {
    let components = r#"component Dot() {
  <circle r="1" />
}

component Badge() {
  <div>New</div>
}
"#;
    assert_uses(
        components,
        &[
            (
                "<div><Dot /></div>",
                &["Shown: Kind: <Dot />, which starts with <circle>, by <div>"],
                "<svg><g><Dot /></g></svg>",
            ),
            (
                "<svg><Badge /></svg>",
                &["Shown: Closed: <Badge />, which starts with <div>, by <svg>"],
                "<svg><foreignObject><Badge /></foreignObject></svg>",
            ),
            // No component can stand there, whatever it holds, so nothing's said of what this one holds.
            (
                "<textarea><Badge /></textarea>",
                &["Shown: Text: <Badge />, by <textarea>"],
                "<div><Badge /> <textarea>New</textarea></div>",
            ),
        ],
    );
}

/// Each component in a file of its own, as they are in a project.
#[test]
fn a_component_that_another_file_declares() {
    let badge = "component Badge(string label) {\n  <div class=\"badge\">@{label}</div>\n}\n";
    let card = r#"import { Badge } from "./badge.component"

component ProductCard(string name) {
  <h2>@{name}</h2>
  <p>New: <Badge label="Sale" /></p>
}
"#;
    let page = r#"import { ProductCard } from "~/components/product-card.component"

page Products() {
  <a href="/products/1"><ProductCard name="Lamp" /></a>
}
"#;
    assert_eq!(
        mistakes_in(&[
            ("components/badge.component.lr", badge),
            ("components/product-card.component.lr", card),
            ("routes/products/page.lr", page),
        ]),
        [r#"ProductCard: Closed: <Badge label="Sale" />, which starts with <div>, by <p>"#],
    );
}
