//! Each sentence about markup that doesn't fit where it's shown. What a component gives has its error at the tag that
//! uses it, and what's handed to a component has it at the markup that's handed over (Compiler → The parse-back check →
//! Who reports a misfit).

use laros_diagnostics::Message;
use laros_diagnostics::messages::{H003, H004, H005};

use super::{assert_none, assert_said, difference};

const COMPONENTS: &str = "\
component Badge(string label) {
  <div class=\"badge\">@{label}</div>
}

component Tag(string label) {
  <span class=\"tag\">@{label}</span>
}

component PriceTag(number amount) {
  <span>@{amount} <a href=\"/help/prices\">?</a></span>
}

component Row(string name) {
  <tr><td>@{name}</td></tr>
}

component Rows() {
  <Row name=\"a\" />
}

component Cell(string name) {
  <td>@{name}</td>
}

component Hello() {
  \"Hello\"
}

component Search() {
  <form><input name=\"q\" /></form>
}

component Tile(Markup children) {
  <a href=\"/plans\"><div>@{children}</div></a>
}

component Dot() {
  <circle cx=\"4\" cy=\"4\" r=\"4\" />
}

component Note(Markup children) {
  <p class=\"note\">@{children}</p>
}

component Help(Markup children) {
  <section><h2>Help</h2><Note>@{children}</Note></section>
}

component Panel(Markup title, Markup children, Markup? footer = null) {
  <h2>@{title}</h2>
  <div>@{children}</div>
  <p>@{footer ?? nothing}</p>
}

component Grid(Markup children) {
  <table><tbody>@{children}</tbody></table>
}

component Contacts(List<string> names, ((string) => Markup) row) {
  <table><tbody>@for (string name of names; key name) { row(name) }</tbody></table>
}

function Markup badge(string label) {
  return <div>@{label}</div>
}

function Markup contactRow(string name) {
  return <tr><td>@{name}</td></tr>
}
";

const IN_THE_PARAGRAPH: &str = "the `<p>` around it";

/// For a component in a `<p>` that's written around its tag.
fn component_in_a_paragraph(what: &str, component: &str) -> Message {
    H003::ParagraphAroundAUse {
        what,
        around: IN_THE_PARAGRAPH,
        paragraph: "the `<p>`",
        component,
    }
    .into()
}

/// For a tag that's handed to a component, which shows it in a `<p>` of its own.
fn handed_to_a_paragraph(tag: &str, component: &str) -> Message {
    H003::Paragraph {
        what: format!("This `<{tag}>`"),
        around: format!("the `<p>` that `{component}` puts it in"),
        it: format!("the `<{tag}>`"),
        paragraph: format!("the `<p>` in `{component}`"),
    }
    .into()
}

#[test]
fn a_component_that_starts_with_something_too_big_for_a_paragraph() {
    let badge = || component_in_a_paragraph("The `<div>` that `Badge` starts with", "Badge");
    assert_said(
        COMPONENTS,
        &[
            (
                r#"<p>New: <«Badge» label="Sale" /></p>"#,
                vec![badge()],
                r#"<p>New: <Tag label="Sale" /></p>"#,
            ),
            (
                "<p>@for (string s of xs; key s) { <«Badge» label=@{s} /> }</p>",
                vec![badge()],
                "<div>@for (string s of xs; key s) { <Badge label=@{s} /> }</div>",
            ),
            (
                r#"<p>@if (b) { <Tag label="a" /> } else { <«Badge» label="b" /> }</p>"#,
                vec![badge()],
                r#"<p>@if (b) { <Tag label="a" /> } else { <b>b</b> }</p>"#,
            ),
            (
                "<p>@match (mode) { Dark => <«Badge» label=\"a\" />\n Light => nothing }</p>",
                vec![badge()],
                "<p>@match (mode) { Dark => <Tag label=\"a\" />\n Light => nothing }</p>",
            ),
            (
                "<p>@{«badge(x)»}</p>",
                vec![component_in_a_paragraph(
                    "The `<div>` that `badge` starts with",
                    "badge",
                )],
                "<div>@{badge(x)}</div>",
            ),
            // Nobody can change what a `<Modal>` starts with, which is a `<dialog>` (API reference → 14.3).
            (
                "<p><«Modal» open=@{b} label=\"Plans\">Pro</Modal></p>",
                vec![
                    H003::Paragraph {
                        what: "The `<dialog>` that `Modal` starts with",
                        around: IN_THE_PARAGRAPH,
                        it: "the `<Modal>`",
                        paragraph: "the `<p>`",
                    }
                    .into(),
                ],
                "<div><Modal open=@{b} label=\"Plans\"><p>Pro</p></Modal></div>",
            ),
        ],
    );
}

#[test]
fn a_link_in_a_link_and_a_form_in_a_form() {
    let one_in_another = |what: &str, around: &str, does: &str| -> Message {
        H003::OneInAnother { what, around, does }.into()
    };
    let ends_it = "ends that one too early";
    let price_tag = one_in_another("The `<a>` in `PriceTag`", "the `<a>` around it", ends_it);
    let handed = one_in_another("This `<a>`", "the `<a>` that `Tile` puts it in", ends_it);
    let search = one_in_another(
        "The `<form>` that `Search` starts with",
        "the `<form>` around it",
        "leaves out its tag",
    );
    assert_said(
        COMPONENTS,
        &[
            (
                r#"<a href="/plans"><h3>Pro</h3><«PriceTag» amount=@{5} /></a>"#,
                vec![price_tag],
                r#"<div><a href="/plans"><h3>Pro</h3></a><PriceTag amount=@{5} /></div>"#,
            ),
            (
                r#"<Tile>Pro <«a» href="/help">?</a></Tile>"#,
                vec![handed],
                r#"<Tile>Pro <b>?</b></Tile>
  <a href="/help">?</a>"#,
            ),
            (
                "<form><«Search» /></form>",
                vec![search],
                "<form><input name=\"a\" /></form>\n  <Search />",
            ),
        ],
    );
}

#[test]
fn a_component_in_a_drawing_and_in_a_field_for_text() {
    let in_a_drawing = H003::Drawing {
        what: "The `<div>` that `Badge` starts with",
        around: "the `<svg>` around it",
        does: "ends that one too early",
        it: "the `<Badge>`",
    };
    let in_a_field = H003::OnlyText {
        what: "This `<Badge>`",
        around: "the `<textarea>` around it",
        it: "the `<Badge>`",
        tag: "textarea",
    };
    assert_said(
        COMPONENTS,
        &[
            (
                r#"<svg viewBox="0 0 8 8"><«Badge» label="a" /></svg>"#,
                vec![in_a_drawing.into()],
                r#"<svg viewBox="0 0 8 8"><foreignObject><Badge label="a" /></foreignObject></svg>"#,
            ),
            (
                r#"<textarea><«Badge» label="a" /></textarea>"#,
                vec![in_a_field.into()],
                "<textarea>@{x}</textarea>",
            ),
        ],
    );
}

#[test]
fn a_component_in_a_table() {
    let in_a_table = |what: &str, component: &str| -> Message {
        H003::Table {
            what,
            around: "the `<table>` around it",
            it: format!("the `<{component}>`"),
        }
        .into()
    };
    let cell = H005::Cells {
        what: "The `<td>` that `Cell` starts with",
    };
    assert_said(
        COMPONENTS,
        &[
            (
                r#"<table><tbody><tr><«Badge» label="a" /></tr></tbody></table>"#,
                vec![in_a_table("The `<div>` that `Badge` starts with", "Badge")],
                r#"<table><tbody><tr><td><Badge label="a" /></td></tr></tbody></table>"#,
            ),
            (
                "<table><tbody><tr><«Hello» /></tr></tbody></table>",
                vec![in_a_table("The text that `Hello` starts with", "Hello")],
                "<table><tbody><tr><td><Hello /></td></tr></tbody></table>",
            ),
            (
                r#"<table><tbody><«Cell» name="a" /></tbody></table>"#,
                vec![cell.into()],
                r#"<table><tbody><tr><Cell name="a" /></tr></tbody></table>"#,
            ),
        ],
    );
}

#[test]
fn a_part_of_a_table_or_a_drawing_that_a_component_gives() {
    let table_part = |what: &str| -> Message { H004::TablePart { what }.into() };
    let dot = H004::DrawingPart {
        what: "The `<circle>` that `Dot` starts with",
    };
    assert_said(
        COMPONENTS,
        &[
            (
                r#"<div><«Row» name="a" /></div>"#,
                vec![table_part("The `<tr>` that `Row` starts with")],
                r#"<div><table><tbody><Row name="a" /></tbody></table></div>"#,
            ),
            // `Rows` holds nothing but a `Row`.
            (
                "<ul><«Rows» /></ul>",
                vec![table_part("The `<tr>` that `Rows` gets from `Row`")],
                "<table><thead><Rows /></thead></table>",
            ),
            (
                "<div>@{«contactRow(x)»}</div>",
                vec![table_part("The `<tr>` that `contactRow` starts with")],
                "<table><tbody>@{contactRow(x)}</tbody></table>",
            ),
            (
                "<div><«Dot» /></div>",
                vec![dot.into()],
                r#"<div><svg viewBox="0 0 8 8"><g><Dot /></g></svg></div>"#,
            ),
        ],
    );
}

#[test]
fn what_is_handed_to_a_component_between_its_tags() {
    let badge = H003::ParagraphAroundAUse {
        what: "The `<div>` that `Badge` starts with",
        around: "the `<p>` that `Note` puts it in",
        paragraph: "the `<p>` in `Note`",
        component: "Badge",
    };
    let text = H003::Table {
        what: "This text",
        around: "the `<table>` that `Grid` puts it in",
        it: "the text",
    };
    assert_said(
        COMPONENTS,
        &[
            (
                "<Note><«ul»><li>Cancel at any time.</li></ul></Note>",
                vec![handed_to_a_paragraph("ul", "Note")],
                "<Note><b>Cancel at any time.</b></Note>",
            ),
            // `Help` hands it on to `Note`.
            (
                "<Help><«div»>Call us.</div></Help>",
                vec![handed_to_a_paragraph("div", "Note")],
                "<Help><i>Call us.</i></Help>",
            ),
            (
                r#"<Note>New: <«Badge» label="a" /></Note>"#,
                vec![badge.into()],
                r#"<Note>New: <Tag label="a" /></Note>"#,
            ),
            (
                "<Grid>«None»</Grid>",
                vec![text.into()],
                "<Grid><tr><td>None</td></tr></Grid>",
            ),
        ],
    );
}

#[test]
fn what_is_handed_over_in_a_slot_or_a_prop() {
    let heading = H003::OneInAnother {
        what: "This `<h3>`",
        around: "the `<h2>` that `Panel` puts it in",
        does: "ends that one too early",
    };
    let row = H003::Table {
        what: "This `<div>`",
        around: "the `<table>` that `Contacts` puts it in",
        it: "the `<div>`",
    };
    assert_said(
        COMPONENTS,
        &[
            (
                "<Panel title=@{<i>Plans</i>}>Pro<slot footer><«div»>Monthly</div></slot></Panel>",
                vec![handed_to_a_paragraph("div", "Panel")],
                "<Panel title=@{<i>Plans</i>}><div>Pro</div><slot footer><b>Monthly</b></slot></Panel>",
            ),
            (
                "<Panel title=@{<«h3»>Plans</h3>}>Pro</Panel>",
                vec![heading.into()],
                "<Panel title=@{<i>Plans</i>}><h3>Pro</h3></Panel>",
            ),
            (
                "<Contacts names=@{xs} row=@{(string s) => <«div»>@{s}</div>} />",
                vec![row.into()],
                "<Contacts names=@{xs} row=@{(string s) => <tr><td>@{s}</td></tr>} />",
            ),
        ],
    );
}

/// The markup is what gets mended, so the error is there, and not where it's shown.
#[test]
fn a_constant_and_a_function_of_the_component_itself() {
    let shown_in_a_paragraph = |tag: &str| -> Message {
        H003::Paragraph {
            what: format!("This `<{tag}>`"),
            around: "the `<p>` that it's shown in",
            it: format!("the `<{tag}>`"),
            paragraph: "the `<p>`",
        }
        .into()
    };
    assert_said(
        COMPONENTS,
        &[
            (
                "Markup more = <«div»>More</div>\n  <p>@{more}</p>",
                vec![shown_in_a_paragraph("div")],
                "Markup more = <div>More</div>\n  <section>@{more}</section>",
            ),
            (
                "function Markup item(string s) { return <«ul»><li>@{s}</li></ul> }\n  <p>@{item(x)}</p>",
                vec![shown_in_a_paragraph("ul")],
                "function Markup item(string s) { return <em>@{s}</em> }\n  <p>@{item(x)}</p>",
            ),
        ],
    );
}

/// The page is what's checked, and the component in the other file has no error of its own.
#[test]
fn a_component_and_what_it_is_handed_in_files_of_their_own() {
    let note = "components/note.component.lr";
    let badge = "components/badge.component.lr";
    let page = "routes/plans/page.lr";
    let files = |content: &str| {
        let page_of = format!(
            "import {{ Badge }} from \"~/components/badge.component\"
import {{ Note }} from \"~/components/note.component\"

page Plans() {{
  {content}
}}
"
        );
        [
            (
                badge,
                "component Badge(string label) {\n  <div>@{label}</div>\n}\n".to_owned(),
            ),
            (
                note,
                "component Note(Markup children) {\n  <p>@{children}</p>\n}\n".to_owned(),
            ),
            (page, page_of),
        ]
    };
    let mistake = files(
        "<p>\n    <«Badge» label=\"New\" />\n  </p>\n  <Note>\n    <«ul»><li>Pro</li></ul>\n  </Note>",
    );
    let says = [
        component_in_a_paragraph("The `<div>` that `Badge` starts with", "Badge"),
        handed_to_a_paragraph("ul", "Note"),
    ];
    let right =
        files("<div>\n    <Badge label=\"New\" />\n  </div>\n  <Note>\n    <b>Pro</b>\n  </Note>");
    let wrong = [
        difference(&mistake, &says, None),
        difference(&right, &[], None),
    ];
    assert_none(&wrong.into_iter().flatten().collect::<Vec<_>>());
}
