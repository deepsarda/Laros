//! Markup that's written in one place of a body and shown in another: a constant's, what a function gives, and what's
//! kept in state or in a list.

use super::{assert_uses, mistakes_in};

#[test]
fn a_constant_of_the_body() {
    let components = "component Badge(string label) {
  <div class=\"badge\">@{label}</div>
}

component PriceTag(number amount) {
  <span>@{amount} <a href=\"/help/prices\">?</a></span>
}

component Note(Markup children) {
  <p class=\"note\">@{children}</p>
}
";
    assert_uses(
        components,
        &[
            (
                "Markup more = <div>More</div>\n<p>@{more}</p>",
                &["Shown: Closed: <div>, by <p>"],
                "Markup more = <div>More</div>\n<section>@{more}</section>",
            ),
            // It's shown twice, and fits only once.
            (
                "Markup more = <div>More</div>\n<section>@{more}</section>\n<p>@{more}</p>",
                &["Shown: Closed: <div>, by <p>"],
                "Markup more = <b>More</b>\n<section>@{more}</section>\n<p>@{more}</p>",
            ),
            (
                "Markup price = <b><PriceTag amount=@{5} /></b>\n<a href=\"/plans\">@{price}</a>",
                &["Shown: Closed: <PriceTag amount=@{5} />, which holds <a>, by <a>"],
                "Markup price = <b><PriceTag amount=@{5} /></b>\n<div><a href=\"/plans\">Pro</a>@{price}</div>",
            ),
            // One in the other.
            (
                "Markup more = <div>More</div>\nMarkup both = <span>@{more}</span>\n<p>@{both}</p>",
                &["Shown: Closed: <div>, by <p>"],
                "Markup more = <b>More</b>\nMarkup both = <span>@{more}</span>\n<p>@{both}</p>",
            ),
            // Handed on.
            (
                "Markup more = <div>More</div>\n<Note>@{more}</Note>",
                &["Shown: Closed: <div>, by <p> of Note"],
                "Markup more = <b>More</b>\n<Note>@{more}</Note>",
            ),
            (
                "derived Markup more = if (b) <div>More</div> else <b>Less</b>\n<p>@{more}</p>",
                &["Shown: Closed: <div>, by <p>"],
                "derived Markup more = if (b) <i>More</i> else <b>Less</b>\n<p>@{more}</p>",
            ),
            (
                "Markup row = <tr><td>@{x}</td></tr>\n<table>@{row}</table>",
                &["Shown: Added tbody: <tr>, by <table>"],
                "Markup row = <tr><td>@{x}</td></tr>\n<table><tbody>@{row}</tbody></table>",
            ),
        ],
    );
}

/// Whether a component starts with it depends on where the constant is shown.
#[test]
fn a_constant_of_a_component_that_is_used() {
    let components = "component Line() {
  Markup more = <div>More</div>
  <b>@{more}</b>
}

component Block() {
  Markup more = <div>More</div>
  more
}
";
    assert_uses(
        components,
        &[
            (
                "<p><Line /></p>",
                &["Shown: Closed: <Line />, which holds <div>, by <p>"],
                "<section><Line /></section>",
            ),
            (
                "<p><Block /></p>",
                &["Shown: Closed: <Block />, which starts with <div>, by <p>"],
                "<section><Block /></section>",
            ),
        ],
    );
}

/// Nobody can see what they hold where they're shown (rule 11), so only the markup itself is checked, where it's
/// written.
#[test]
fn markup_in_state_and_in_a_list() {
    let shown = |kept: &str| {
        format!(
            "component Badge(string label) {{
  <div class=\"badge\">@{{label}}</div>
}}

component Shown() {{
  {kept}
}}
"
        )
    };
    for (kept, expected) in [
        (
            "mut Markup more = <p><Badge label=\"New\" /></p>\n  <section>@{more}</section>",
            &["Shown: Closed: <Badge label=\"New\" />, which starts with <div>, by <p>"][..],
        ),
        (
            "mut Markup more = <Badge label=\"New\" />\n  <p>@{more}</p>",
            &[],
        ),
        (
            "List<Markup> all = [<b>Old</b>, <p><Badge label=\"New\" /></p>]\n  <section>@{all[0] ?? nothing}</section>",
            &["Shown: Closed: <Badge label=\"New\" />, which starts with <div>, by <p>"],
        ),
        (
            "List<Markup> all = [<b>Old</b>, <Badge label=\"New\" />]\n  <p>@{all[0] ?? nothing}</p>",
            &[],
        ),
    ] {
        let file = shown(kept);
        let found = mistakes_in(&[("components/shown.component.lr", &file)]);
        assert_eq!(found, expected, "{file}");
    }
}

#[test]
fn what_a_function_gives() {
    let components = "function Markup contactRow(string name) {
  return <tr><td>@{name}</td></tr>
}

function Markup framed(Markup inside) {
  return <p class=\"frame\">@{inside}</p>
}

component Badge(string label) {
  <div class=\"badge\">@{label}</div>
}
";
    assert_uses(
        components,
        &[
            // Of the file: that's a use of another body, like a component.
            (
                "<div>@{contactRow(x)}</div>",
                &["Shown: Dropped: @{contactRow(x)}, which starts with <tr>, by <div>"],
                "<table><tbody>@{contactRow(x)}</tbody></table>",
            ),
            (
                "<div>@{framed(<div>Hello</div>)}</div>",
                &["Shown: Closed: <div>, by <p> of framed"],
                "<div>@{framed(<b>Hello</b>)}</div>",
            ),
            (
                "<div>@{framed(<Badge label=\"New\" />)}</div>",
                &[
                    "Shown: Closed: <Badge label=\"New\" />, which starts with <div>, by <p> of framed",
                ],
                "<div>@{framed(<b>New</b>)}<Badge label=\"New\" /></div>",
            ),
            // Of the body itself.
            (
                "function Markup cell(string s) { return <div>@{s}</div> }\n<table><tbody><tr>@{cell(x)}</tr></tbody></table>",
                &["Shown: Moved: <div>, by <table>"],
                "function Markup cell(string s) { return <td>@{s}</td> }\n<table><tbody><tr>@{cell(x)}</tr></tbody></table>",
            ),
        ],
    );
}

/// A `<Boundary>` and a store show what stands between their tags where they stand themselves, and a `<Modal>` is a
/// `<dialog>`. So nothing here is between two bodies.
#[test]
fn what_the_tags_with_nothing_of_their_own_hold() {
    let store = "store Cart {\n  mut number count = 0\n}\n";
    let shown = |around: &str| {
        format!(
            "import {{ Cart }} from \"~/lib/cart.store\"

component Shown() {{
  <{around}><Cart><div>Empty</div></Cart></{around}>
}}
"
        )
    };
    let mistakes = |around: &str| {
        mistakes_in(&[
            ("lib/cart.store.lr", store),
            ("components/shown.component.lr", &shown(around)),
        ])
    };
    assert_eq!(mistakes("p"), ["Shown: Closed: <div>, by <p>"]);
    assert_eq!(mistakes("section"), Vec::<String>::new());

    assert_uses(
        "",
        &[
            (
                "<p><Boundary><b>Hello</b>@catch (err, ctx) { <div>Not now.</div> }</Boundary></p>",
                &["Shown: Closed: <div>, by <p>"],
                "<p><Boundary><b>Hello</b>@catch (err, ctx) { <i>Not now.</i> }</Boundary></p>",
            ),
            (
                r#"<p><Modal open=@{b} label="Plans">Pro</Modal></p>"#,
                &[r#"Shown: Closed: <Modal open=@{b} label="Plans">, by <p>"#],
                r#"<div><Modal open=@{b} label="Plans">Pro</Modal></div>"#,
            ),
        ],
    );
}
