//! Rows directly in a `<table>`. "For rows with no `<tbody>`, `laros fix` writes the `<tbody>` for you": around all of
//! those that a browser would put in one, with the whole `@for`, `@if` or `@match` that they stand in.

use laros_diagnostics::Message;
use laros_diagnostics::messages::H005;

use super::{assert_fixed, assert_said};

const ROWS: &str = "\
component Row(string name) {
  <tr><td>@{name}</td></tr>
}

component Rows(List<string> names) {
  for (string name of names; key name) { <Row name=@{name} /> }
}

component Frame(Markup children) {
  <table>@{children}</table>
}
";

fn rows(what: &str) -> Message {
    H005::Rows { what }.into()
}

fn rows_of_a_loop(what: &str) -> Message {
    H005::RowsOfALoop { what }.into()
}

const TR: &str = "This `<tr>`";

#[test]
fn it_goes_around_all_the_rows_that_stand_side_by_side() {
    assert_fixed(
        "",
        &[
            (
                "<table><«tr»><td>@{x}</td></tr></table>",
                vec![rows(TR)],
                "<table><tbody><tr><td>@{x}</td></tr></tbody></table>",
            ),
            // One error for all of them, at the first.
            (
                "<table><«tr»><td>1</td></tr><tr><td>2</td></tr></table>",
                vec![rows(TR)],
                "<table><tbody><tr><td>1</td></tr><tr><td>2</td></tr></tbody></table>",
            ),
            (
                "<table>
    <caption>Plans</caption>
    <thead><tr><th>Name</th></tr></thead>
    <«tr»>
      <td>Pro</td>
    </tr>
    <!-- The largest one. -->
    <tr><td>Team</td></tr>
  </table>",
                vec![rows(TR)],
                "<table>
    <caption>Plans</caption>
    <thead><tr><th>Name</th></tr></thead>
    <tbody><tr>
      <td>Pro</td>
    </tr>
    <!-- The largest one. -->
    <tr><td>Team</td></tr></tbody>
  </table>",
            ),
            // The `<tbody>` that's there parts them.
            (
                "<table>
    <«tr»><td>1</td></tr>
    <tbody><tr><td>2</td></tr></tbody>
    <«tr»><td>3</td></tr>
  </table>",
                vec![rows(TR), rows(TR)],
                "<table>
    <tbody><tr><td>1</td></tr></tbody>
    <tbody><tr><td>2</td></tr></tbody>
    <tbody><tr><td>3</td></tr></tbody>
  </table>",
            ),
            // The table in a cell alone.
            (
                "<table><tbody><tr><td><table><«tr»><td>1</td></tr></table></td></tr></tbody></table>",
                vec![rows(TR)],
                "<table><tbody><tr><td><table><tbody><tr><td>1</td></tr></tbody></table></td></tr></tbody></table>",
            ),
        ],
    );
}

#[test]
fn it_goes_around_the_whole_loop_or_branch() {
    assert_fixed(
        "",
        &[
            (
                "<table>@for (string s of xs; key s) { <«tr»><td>@{s}</td></tr> }</table>",
                vec![rows_of_a_loop(TR)],
                "<table><tbody>@for (string s of xs; key s) { <tr><td>@{s}</td></tr> }</tbody></table>",
            ),
            (
                "<table>@if (b) { <«tr»><td>1</td></tr> } else { <tr><td>2</td></tr> }</table>",
                vec![rows(TR)],
                "<table><tbody>@if (b) { <tr><td>1</td></tr> } else { <tr><td>2</td></tr> }</tbody></table>",
            ),
            (
                "<table>@match (mode) { Dark => <«tr»><td>1</td></tr>\n Light => <tr><td>2</td></tr> }</table>",
                vec![rows(TR)],
                "<table><tbody>@match (mode) { Dark => <tr><td>1</td></tr>\n Light => <tr><td>2</td></tr> }</tbody></table>",
            ),
            // The row above the loop goes into the same one.
            (
                "<table><«tr»><th>Name</th></tr>@for (string s of xs; key s) { <tr><td>@{s}</td></tr> }</table>",
                vec![rows(TR)],
                "<table><tbody><tr><th>Name</th></tr>@for (string s of xs; key s) { <tr><td>@{s}</td></tr> }</tbody></table>",
            ),
        ],
    );
}

#[test]
fn it_goes_around_components_that_give_rows() {
    let row = "The `<tr>` that `Row` starts with";
    let rows_of_row = "The `<tr>` that `Rows` gets from `Row`";
    assert_fixed(
        ROWS,
        &[
            (
                r#"<table><«Row» name="a" /><Row name="b" /></table>"#,
                vec![rows(row)],
                r#"<table><tbody><Row name="a" /><Row name="b" /></tbody></table>"#,
            ),
            (
                "<table>@for (string s of xs; key s) { <«Row» name=@{s} /> }</table>",
                vec![rows_of_a_loop(row)],
                "<table><tbody>@for (string s of xs; key s) { <Row name=@{s} /> }</tbody></table>",
            ),
            (
                "<table><«Rows» names=@{xs} /></table>",
                vec![rows(rows_of_row)],
                "<table><tbody><Rows names=@{xs} /></tbody></table>",
            ),
            // The browser makes one `<tbody>` for a row that's written and one that a component gives.
            (
                r#"<table><«tr»><th>Name</th></tr><Row name="b" /></table>"#,
                vec![rows(TR)],
                r#"<table><tbody><tr><th>Name</th></tr><Row name="b" /></tbody></table>"#,
            ),
        ],
    );
}

/// The `<tbody>` could go into `Frame` as well as here.
#[test]
fn rows_that_a_component_puts_in_its_table_are_left_to_the_reader() {
    assert_said(
        ROWS,
        &[(
            "<Frame><«tr»><td>1</td></tr></Frame>",
            vec![rows(TR)],
            "<Frame><tbody><tr><td>1</td></tr></tbody></Frame>",
        )],
    );
}
