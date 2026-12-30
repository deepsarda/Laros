//! Each sentence about markup that one component writes. Inside one body, the first words are "This `<div>`", "This
//! text" or "This value", and the error stands at the tag's name, at the words of a text, or at the value.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{H003, H004, H005, H006};

use super::{assert_said, in_a_paragraph};

/// A tag that ends the one of the same kind around it, or that a browser leaves out in it.
fn one_in_another(tag: &str, does: &str) -> Message {
    H003::OneInAnother {
        what: format!("This `<{tag}>`"),
        around: format!("the `<{tag}>` around it"),
        does,
    }
    .into()
}

/// Something directly in a table: `what` it is at the start of the sentence, and `it` in the middle.
fn in_a_table(what: &str, it: &str) -> Message {
    H003::Table {
        what,
        around: "the `<table>` around it",
        it,
    }
    .into()
}

fn in_a_drawing(tag: &str, does: &str) -> Message {
    H003::Drawing {
        what: format!("This `<{tag}>`"),
        around: "the `<svg>` around it",
        does,
        it: format!("the `<{tag}>`"),
    }
    .into()
}

fn in_a_text(tag: &str, around: &str) -> Message {
    H003::OnlyText {
        what: format!("This `<{tag}>`"),
        around: format!("the `<{around}>` around it"),
        it: format!("the `<{tag}>`"),
        tag: around,
    }
    .into()
}

fn ends_the_one_around(tag: &str, around: &str) -> Message {
    H003::AnythingElse {
        what: format!("This `<{tag}>`"),
        around: format!("the `<{around}>` around it"),
        does: "ends that one too early",
        it: format!("the `<{tag}>`"),
        tag: around,
    }
    .into()
}

#[test]
fn what_ends_a_paragraph() {
    assert_said(
        "",
        &[
            (
                "<p>Ada <«div»>x</div></p>",
                vec![in_a_paragraph("div")],
                "<p>Ada <span>x</span></p>",
            ),
            (
                "<p>It has: <«ul»>@for (string s of xs; key s) { <li>@{s}</li> }</ul></p>",
                vec![in_a_paragraph("ul")],
                "<div>It has: <ul>@for (string s of xs; key s) { <li>@{s}</li> }</ul></div>",
            ),
            // No matter how deep it stands.
            (
                "<p><b>Plans <«table»><tbody><tr><td>Pro</td></tr></tbody></table></b></p>",
                vec![in_a_paragraph("table")],
                "<div><b>Plans <table><tbody><tr><td>Pro</td></tr></tbody></table></b></div>",
            ),
            (
                "<p>Above<«hr» />below</p>",
                vec![in_a_paragraph("hr")],
                "<p>Above<br />below</p>",
            ),
            (
                "<p>One<«p»>Two</p></p>",
                vec![one_in_another("p", "ends that one too early")],
                "<p>One</p>\n  <p>Two</p>",
            ),
            // Two mistakes are two errors.
            (
                "<p>\n    <«h2»>Plans</h2>\n    <i>All</i>\n    <«blockquote»>Good</blockquote>\n  </p>",
                vec![in_a_paragraph("h2"), in_a_paragraph("blockquote")],
                "<div>\n    <h2>Plans</h2>\n    <i>All</i>\n    <blockquote>Good</blockquote>\n  </div>",
            ),
            // In one branch alone.
            (
                "<p>@if (b) { <«div»>x</div> } else { <span>x</span> }</p>",
                vec![in_a_paragraph("div")],
                "<p>@if (b) { <i>x</i> } else { <span>x</span> }</p>",
            ),
            (
                "<p>@match (mode) { Dark => <«pre»>x</pre>\n Light => \"y\" }</p>",
                vec![in_a_paragraph("pre")],
                "<p>@match (mode) { Dark => <code>x</code>\n Light => \"y\" }</p>",
            ),
            (
                "<p>@for (string s of xs; key s) { <«section»>@{s}</section> }</p>",
                vec![in_a_paragraph("section")],
                "<p>@for (string s of xs; key s) { <em>@{s}</em> }</p>",
            ),
        ],
    );
}

#[test]
fn a_link_a_button_an_item_and_a_form_in_another_one() {
    let ends_it = "ends that one too early";
    assert_said(
        "",
        &[
            (
                r#"<a href="/tea"><span>Tea <«a» href="/cart">Buy</a></span></a>"#,
                vec![one_in_another("a", ends_it)],
                r#"<div><a href="/tea">Tea</a> <a href="/cart">Buy</a></div>"#,
            ),
            (
                "<button>Open <«button»>Close</button></button>",
                vec![one_in_another("button", ends_it)],
                "<div><button>Open</button> <button>Close</button></div>",
            ),
            (
                "<ul><li>Tea<«li»>Green</li></li></ul>",
                vec![one_in_another("li", ends_it)],
                "<ul><li>Tea</li><li>Green</li></ul>",
            ),
            (
                "<form><div><«form»><input name=\"a\" /></form></div></form>",
                vec![one_in_another("form", "leaves out its tag")],
                "<div><form><input name=\"a\" /></form><form><input name=\"b\" /></form></div>",
            ),
        ],
    );
}

#[test]
fn what_stands_in_a_table_and_in_no_cell() {
    let text = || in_a_table("This text", "the text");
    // Also a text in quotes, since that's code.
    let value = || in_a_table("This value", "the value");
    assert_said(
        "",
        &[
            (
                "<table>«Total»<tbody><tr><td>5</td></tr></tbody></table>",
                vec![text()],
                "<table><caption>Total</caption><tbody><tr><td>5</td></tr></tbody></table>",
            ),
            // All that stands side by side is one text for a browser, so it's one error, at the first words.
            (
                "<table>\n    «Total:» @{x}\n    and more\n    <tbody></tbody>\n  </table>",
                vec![text()],
                "<table>\n    <caption>Total: @{x}\n    and more</caption>\n    <tbody></tbody>\n  </table>",
            ),
            (
                "<table><tbody>@if (xs.length == 0) { «\"No plans\"» }@for (string s of xs; key s) { <tr><td>@{s}</td></tr> }</tbody></table>",
                vec![value()],
                "<table><tbody>@if (xs.length == 0) { <tr><td>No plans</td></tr> }@for (string s of xs; key s) { <tr><td>@{s}</td></tr> }</tbody></table>",
            ),
            (
                "<table><tbody><tr>@{«x»}</tr></tbody></table>",
                vec![value()],
                "<table><tbody><tr><td>@{x}</td></tr></tbody></table>",
            ),
            (
                "<table><tbody><tr><«div»>5</div></tr></tbody></table>",
                vec![in_a_table("This `<div>`", "the `<div>`")],
                "<table><tbody><tr><th><div>5</div></th></tr></tbody></table>",
            ),
            (
                "<table><«button»>Add</button><tbody><tr><td>5</td></tr></tbody></table>",
                vec![in_a_table("This `<button>`", "the `<button>`")],
                "<div><button>Add</button><table><tbody><tr><td>5</td></tr></tbody></table></div>",
            ),
            // The table stands in the component that shows this row, so the row is what can't hold it.
            (
                "<tr><«div»>5</div><td>6</td></tr>",
                vec![
                    H003::Table {
                        what: "This `<div>`",
                        around: "the `<tr>` around it",
                        it: "the `<div>`",
                    }
                    .into(),
                ],
                "<tr><td><div>5</div></td><td>6</td></tr>",
            ),
        ],
    );
}

#[test]
fn html_in_a_drawing() {
    assert_said(
        "",
        &[
            (
                r#"<svg viewBox="0 0 8 8"><g><«div»>x</div></g></svg>"#,
                vec![in_a_drawing("div", "ends that one too early")],
                r#"<svg viewBox="0 0 8 8"><g><foreignObject><div>x</div></foreignObject></g></svg>"#,
            ),
            // It stays where it is, as an element that no browser knows in a drawing.
            (
                r#"<svg viewBox="0 0 8 8"><«label»>x</label></svg>"#,
                vec![in_a_drawing("label", "doesn't show it")],
                r#"<svg viewBox="0 0 8 8"><text>x</text></svg>"#,
            ),
        ],
    );
}

#[test]
fn a_tag_where_only_text_can_stand() {
    assert_said(
        "",
        &[
            (
                "<textarea>Hello <«b»>you</b></textarea>",
                vec![in_a_text("b", "textarea")],
                "<textarea>Hello @{x}</textarea>",
            ),
            (
                r#"<noscript><«img» src="/a.png" alt="A tree" /></noscript>"#,
                vec![in_a_text("img", "noscript")],
                "<noscript>Turn on JavaScript to see the map.</noscript>",
            ),
            (
                "<textarea>@{«children»}</textarea>",
                vec![
                    H003::OnlyText {
                        what: "This value",
                        around: "the `<textarea>` around it",
                        it: "the value",
                        tag: "textarea",
                    }
                    .into(),
                ],
                "<div>@{children}</div>",
            ),
        ],
    );
}

#[test]
fn what_ends_another_element_than_a_paragraph() {
    // Two headings of any size, and a term and what it means, belong beside each other like two links.
    let side_by_side = |tag: &str, around: &str| -> Message {
        H003::OneInAnother {
            what: format!("This `<{tag}>`"),
            around: format!("the `<{around}>` around it"),
            does: "ends that one too early",
        }
        .into()
    };
    assert_said(
        "",
        &[
            (
                "<h1>Plans <«h2»>Pro</h2></h1>",
                vec![side_by_side("h2", "h1")],
                "<div><h1>Plans</h1> <h2>Pro</h2></div>",
            ),
            (
                "<dl><dt>Price<«dd»>5</dd></dt></dl>",
                vec![side_by_side("dd", "dt")],
                "<dl><dt>Price</dt><dd>5</dd></dl>",
            ),
            (
                "<select><«input» name=\"a\" /></select>",
                vec![ends_the_one_around("input", "select")],
                "<div><select></select><input name=\"a\" /></div>",
            ),
        ],
    );
}

#[test]
fn a_part_without_its_table_or_its_drawing() {
    let table_part = |tag: &str| -> Message {
        H004::TablePart {
            what: format!("This `<{tag}>`"),
        }
        .into()
    };
    let circle = H004::DrawingPart {
        what: "This `<circle>`",
    };
    assert_said(
        "",
        &[
            (
                "<div><«tr»><td>5</td></tr></div>",
                vec![table_part("tr")],
                "<div><table><tbody><tr><td>5</td></tr></tbody></table></div>",
            ),
            (
                "<ul>@for (string s of xs; key s) { <«td»>@{s}</td> }</ul>",
                vec![table_part("td")],
                "<ul>@for (string s of xs; key s) { <li>@{s}</li> }</ul>",
            ),
            (
                "<div><«tbody»><tr><td>5</td></tr></tbody></div>",
                vec![table_part("tbody")],
                // The table around these stands in the component that shows them.
                "<tbody><tr><td>5</td></tr></tbody>",
            ),
            (
                r#"<div><«circle» cx="4" cy="4" r="4" /></div>"#,
                vec![circle.into()],
                r#"<div><svg viewBox="0 0 8 8"><circle cx="4" cy="4" r="4" /></svg></div>"#,
            ),
        ],
    );
}

#[test]
fn cells_and_columns_without_what_a_browser_adds() {
    let cells = |tag: &str| -> Message {
        H005::Cells {
            what: format!("This `<{tag}>`"),
        }
        .into()
    };
    let columns = H005::Columns {
        what: "This `<col>`",
    };
    assert_said(
        "",
        &[
            // One error for all cells of the row, at the first.
            (
                "<table><tbody><«th»>Price</th><td>5</td></tbody></table>",
                vec![cells("th")],
                "<table><tbody><tr><th>Price</th><td>5</td></tr></tbody></table>",
            ),
            (
                "<table><«td»>5</td></table>",
                vec![cells("td")],
                "<table><tbody><tr><td>5</td></tr></tbody></table>",
            ),
            (
                "<table><«col» span=\"2\" /><col /><tbody><tr><td>5</td></tr></tbody></table>",
                vec![columns.into()],
                "<table><colgroup><col span=\"2\" /><col /></colgroup><tbody><tr><td>5</td></tr></tbody></table>",
            ),
        ],
    );
}

#[test]
fn a_tag_that_a_browser_drops_or_makes_something_else_of() {
    let image = H006::Image {
        what: "This `<image>`",
    };
    let shadow_root = H006::ShadowRoot {
        what: "This `<template>`",
    };
    let selected = H006::SelectedContent {
        it: "the `<selectedcontent>`",
    };
    let head = H006::AnythingElse {
        what: "This `<head>`",
    };
    assert_said(
        "",
        &[
            (
                r#"<div><«image» src="/cat.jpg" /></div>"#,
                vec![image.into()],
                r#"<div><img src="/cat.jpg" alt="A cat" /></div>"#,
            ),
            (
                r#"<div>Plans <«template» shadowrootmode="open"><p>x</p></template></div>"#,
                vec![shadow_root.into()],
                "<div>Plans <template><p>x</p></template></div>",
            ),
            (
                "<select><button><«selectedcontent»>Pick one</selectedcontent></button><option>a</option></select>",
                vec![selected.into()],
                "<select><button><selectedcontent></selectedcontent></button><option>a</option></select>",
            ),
            (
                "<div><«head»>Plans</head></div>",
                vec![head.into()],
                "<div><header>Plans</header></div>",
            ),
        ],
    );
}
