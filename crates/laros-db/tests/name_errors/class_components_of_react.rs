//! A class component of React's is a component, so "the name in such a declaration counts as
//! declared", and `<App />` finds it. "In a page's file the advice is `page Home() { … }`" (Language
//! specification → Declarations → The order of parts), "and in a layout's `layout Frame(Markup children)
//! { … }`": that's what the file exports by default, and any other class in it is a component.

use laros_diagnostics::{Arg, NoteId, messages::S179};

use crate::{Expected, assert_errors, assert_undeclared, error};

/// The error over the header of the class `name`, which is `what` and `right` in Laros. `from` is what
/// the advice says of the props' types.
fn class_component(name: &str, what: impl Into<Arg>, right: &str, from: &str) -> Expected {
    error(S179 {
        name,
        kind: what,
        right,
        moved: from,
        rest: "",
    })
}

/// So the class alone is what declares each of them below.
#[test]
fn a_component_with_no_class_or_other_declaration_is_unknown() {
    assert_undeclared(&[(
        "components/a.component.lr",
        "component B() { <div><«Card» /> <«Row» /> <«Bar» /></div> }\n",
    )]);
}

#[test]
fn a_class_component_is_declared_and_its_body_adds_no_error() {
    let body = "{\n  state = { n: 0 };\n  render() {\n    const { n } = this.state;\n    return <p onClick={() => this.setState({ n: 1 })}>{n}</p>;\n  }\n}";
    let from = "each prop's type from `Props`, ";
    for (path, before) in [
        ("components/a.component.lr", ""),
        ("components/a.component.lr", "export "),
        ("components/a.component.lr", "export default "),
        ("lib/a.test.lr", ""),
    ] {
        for (base, params, from) in [
            ("React.Component", "", ""),
            ("Component<Props, State>", "…", from),
            ("PureComponent<{ title: string }>", "string title", ""),
        ] {
            println!("{path}: {before}{base}");
            let file = format!(
                "«{before}class Card extends {base}» {body}\n\ncomponent B() {{ <div><Card /></div> }}\n"
            );
            let right = format!("component Card({params})");
            assert_errors(
                &[(path, &file)],
                &[class_component("Card", NoteId::AComponent, &right, from)],
            );
        }
    }
}

#[test]
fn a_class_component_that_a_pages_file_exports_by_default_is_a_page() {
    for base in ["React.Component", "Component", "PureComponent"] {
        println!("{base}");
        let page = format!(
            "«export default class Home extends {base}» {{ render() {{ return <h1>a</h1>; }} }}\n"
        );
        for path in ["routes/page.lr", "routes/not-found.lr"] {
            assert_errors(
                &[(path, &page)],
                &[class_component("Home", NoteId::APage, "page Home()", "")],
            );
        }
        let row = format!(
            "«class Row extends {base}» {{ render() {{ return <li>a</li>; }} }}\npage Home() {{ <ul><Row /></ul> }}\n"
        );
        assert_errors(
            &[("routes/page.lr", &row)],
            &[class_component(
                "Row",
                NoteId::AComponent,
                "component Row()",
                "",
            )],
        );
    }
}

/// A layout takes the page it's around, so its advice has `Markup children` where no props are written,
/// for a function too.
#[test]
fn a_class_component_that_a_layouts_file_exports_by_default_is_a_layout() {
    for base in [
        "React.Component",
        "Component<{ children: React.ReactNode }>",
    ] {
        println!("{base}");
        let layout = format!(
            "«export default class Frame extends {base}» {{ render() {{ return <main>a</main>; }} }}\n"
        );
        let right = "layout Frame(Markup children)";
        assert_errors(
            &[("routes/layout.lr", &layout)],
            &[class_component("Frame", NoteId::ALayout, right, "")],
        );
    }
    let function = "«export default function Frame()» { return <main>a</main> }\n";
    let right = "layout Frame(Markup children)";
    assert_errors(
        &[("routes/layout.lr", function)],
        &[class_component("Frame", NoteId::ALayout, right, "")],
    );
    let bar = "«class Bar extends Component» { render() { return <nav>a</nav>; } }\nlayout Frame(Markup children) { <div><Bar />@{children}</div> }\n";
    assert_errors(
        &[("routes/layout.lr", bar)],
        &[class_component(
            "Bar",
            NoteId::AComponent,
            "component Bar()",
            "",
        )],
    );
}
