//! A component written as in React, and a component whose props are taken apart, are each one error,
//! and "nothing is said" of what follows from it: the names of the props count as declared, the
//! `return` is part of the same mistake, and the component is declared, so `<Card />` finds it
//! (Language specification → Declarations → The order of parts).

use laros_diagnostics::words::Place;
use laros_diagnostics::{
    Arg, NoteId,
    messages::{S106, S108, S179},
};

use crate::{
    Expected, assert_declares, assert_errors, assert_undeclared, error, of_word, unknown,
    unknown_or_text,
};

const COMPONENT: &str = "components/a.component.lr";
const LR: &str = "lib/a.lr";

/// The error over the header of `name`, a component that is `right` in Laros.
fn as_in_react(name: &str, right: &str) -> Expected {
    written_as_in_react(name, NoteId::AComponent, right, "")
}

/// The error over the header of `name`, which is `what` and `right` in Laros. `read` is what the
/// advice says of a prop that the body reads from its `props`.
fn written_as_in_react(name: &str, what: impl Into<Arg>, right: &str, read: &str) -> Expected {
    error(S179 {
        name,
        kind: what,
        right,
        moved: "",
        rest: read,
    })
}

/// The error over the props that `written` takes apart in `header`, a component's in Laros.
fn props_apart(written: &str, header: &str) -> Expected {
    error(S108::Parameter {
        found: written,
        fix: NoteId::WriteAParameterForEach.with([header]),
    })
}

/// The forms of a component, with marks around the header and `§` for the markup it gives, and the
/// header in Laros.
const FORMS: [(&str, &str); 8] = [
    (
        "«function Card({ title, size = 2 })» { return § }",
        "component Card(string title, number size = 2)",
    ),
    (
        "«export default function Card({ title, size = 2 })» {\n  return (\n    §\n  );\n}",
        "component Card(string title, number size = 2)",
    ),
    (
        "«function Card({ title, size }: { title: string; size: number })» {\n  if (title == \"\") { return null }\n  return §;\n}",
        "component Card(string title, number size)",
    ),
    (
        "«const Card = ({ title, size = 2 }) =>» §",
        "component Card(string title, number size = 2)",
    ),
    (
        "«const Card = ({ title, size = 2 }) =>» (\n  §\n);",
        "component Card(string title, number size = 2)",
    ),
    (
        "«const Card = ({ title, size = 2 }) =>» {\n  string all = \"@{title} @{size}\"\n  return <div>@{all} §</div>;\n};",
        "component Card(string title, number size = 2)",
    ),
    (
        "«export const Card: React.FC<{ title: string; size?: number }> = ({ title, size = 2 }) =>» §",
        "component Card(string title, number size = 2)",
    ),
    (
        "«export const Card: React.FC<{ title: string; size: number }> = ({ title, size }) =>» { return § }",
        "component Card(string title, number size)",
    ),
];

/// `<Card />`, `<Row />` and `<Bar />`, and the props that a body reads, are known by those declarations
/// alone.
#[test]
fn a_component_and_its_props_that_nothing_declares_are_unknown() {
    let shown = "<p class=@{«title»} on:click=@{() => log.info(«size»)}>@{«props».title}</p>";
    let cards = "<«Card» title=\"b\" size=@{2} /> <«Row» label=\"a\" /> <«Bar» label=\"a\" />";
    let file = format!("component B() {{ <div>{shown} {cards} @{{«label»}}</div> }}\n");
    assert_undeclared(&[(COMPONENT, &file)]);
}

#[test]
fn the_props_and_the_name_of_a_component_as_in_react_are_declared() {
    for (form, right) in FORMS {
        println!("{form}");
        let markup = "<p class=@{title} on:click=@{() => log.info(size)}>@{title} @{size}</p>";
        let file = format!(
            "component A() {{ <Card title=\"a\" size=@{{1}} /> }}\n{}\ncomponent B() {{ <div><Card title=\"b\" size=@{{2}} /></div> }}\n",
            form.replace('§', markup)
        );
        assert_errors(&[(COMPONENT, &file)], &[as_in_react("Card", right)]);
    }
}

#[test]
fn a_name_that_is_no_prop_of_a_component_as_in_react_is_unknown() {
    for (form, right) in FORMS {
        println!("{form}");
        let file = form.replace('§', "<p>@{title} @{«wrong1»}</p>");
        assert_errors(
            &[(COMPONENT, &file)],
            &[as_in_react("Card", right), unknown("wrong1", None)],
        );
    }
}

/// Another file finds it by its name, whether or not it's written with an `export`.
#[test]
fn an_import_of_a_component_as_in_react_has_no_error() {
    for (form, right) in FORMS {
        println!("{form}");
        let card = form.replace('§', "<p>@{title}</p>");
        let using = concat!(
            "import { Card } from \"./card.component\"\n",
            "component B() { <Card title=\"b\" size=@{2} /> }\n",
        );
        assert_errors(
            &[("components/card.component.lr", &card), (COMPONENT, using)],
            &[as_in_react("Card", right)],
        );
    }
}

/// One parameter for all the props, as TypeScript types it, is read by its fields.
#[test]
fn a_component_as_in_react_that_reads_its_props_by_their_fields_is_one_error() {
    for (form, right) in [
        (
            "«function Card(props: { title: string; size?: number })» { return <p>@{props.title}</p> }",
            "component Card(string title, number? size)",
        ),
        (
            "«const Card = (props: { title: string }) =>» <p title=@{props.title}>a</p>",
            "component Card(string title)",
        ),
    ] {
        println!("{form}");
        let file = format!("{form}\ncomponent B() {{ <Card title=\"b\" /> }}\n");
        let read = ", and `title` for `props.title`";
        assert_errors(
            &[(COMPONENT, &file)],
            &[written_as_in_react("Card", NoteId::AComponent, right, read)],
        );
    }
}

/// "… whose body gives markup or whose file is a component's, a page's or a layout's."
#[test]
fn an_uppercase_function_with_no_type_in_a_components_file_is_one_as_in_react() {
    for body in [" { return null }", " { return render() }"] {
        println!("{body}");
        let file = format!(
            "«function Card({{ title }})»{body}\ncomponent B() {{ <Card title=\"b\" /> }}\nfunction Markup? render() {{ return null }}\n"
        );
        assert_errors(
            &[(COMPONENT, &file)],
            &[as_in_react("Card", "component Card(string title)")],
        );
    }
}

/// A page's file has a `page` and a layout's a `layout` (Declarations → Components, pages and
/// layouts), which is what works there. That's what the file exports by default: anything else in it
/// is a component.
#[test]
fn the_page_and_the_layout_of_a_route_as_in_react_are_written_as_what_they_are() {
    for (path, file, name, what, right) in [
        (
            "routes/page.lr",
            "«export default function Home()» { return <h1>a</h1> }\n",
            "Home",
            Arg::from(NoteId::APage),
            "page Home()",
        ),
        (
            "routes/layout.lr",
            "«export default function Frame({ children })» { return <main>@{children}</main> }\n",
            "Frame",
            Arg::from(NoteId::ALayout),
            "layout Frame(Markup children)",
        ),
        (
            "routes/not-found.lr",
            "«export default function Missing()» { return <h1>a</h1> }\n",
            "Missing",
            Arg::from(NoteId::APage),
            "page Missing()",
        ),
        (
            "routes/forbidden.lr",
            "«export default function Refused()» {\n  return (\n    <h1>a</h1>\n  );\n}\n",
            "Refused",
            Arg::from(NoteId::APage),
            "page Refused()",
        ),
        (
            "routes/layout.lr",
            "«const Bar = ({ label }) =>» <nav>@{label}</nav>\nlayout Frame(Markup children) { <div><Bar label=\"a\" />@{children}</div> }\n",
            "Bar",
            Arg::from(NoteId::AComponent),
            "component Bar(string label)",
        ),
        (
            "routes/page.lr",
            "«function Row({ label })» { return <li>@{label}</li> }\npage Home() { <ul><Row label=\"a\" /></ul> }\n",
            "Row",
            Arg::from(NoteId::AComponent),
            "component Row(string label)",
        ),
    ] {
        println!("{file}");
        assert_errors(
            &[(path, file)],
            &[written_as_in_react(name, what, right, "")],
        );
    }
}

/// The error at an `export default` with a name declared elsewhere.
fn needless_export_default() -> Expected {
    of_word("export default", Place::Declaration)
}

/// The words that start a declaration are names too, so a file's last line is no declaration in the wrong file.
#[test]
fn an_export_default_of_a_name_like_a_declaring_word_is_the_one_error_of_its_file() {
    for name in [
        "config",
        "tokens",
        "session",
        "test",
        "page",
        "component",
        "store",
    ] {
        println!("{name}");
        let file = format!("number {name} = 1\n«export default» {name}\n");
        assert_errors(&[("lib/a.lr", &file)], &[needless_export_default()]);
    }
}

/// `export default Home` below its declaration exports it as `export default function Home()` does.
/// That line is a mistake of its own, with nothing to write in its place.
#[test]
fn a_page_or_a_layout_as_in_react_that_is_exported_below_is_what_it_is() {
    for (path, file, name, what, header) in [
        (
            "routes/page.lr",
            "«const Home = () =>» <h1>a</h1>\n\n«export default» Home\n",
            "Home",
            Arg::from(NoteId::APage),
            "page Home()",
        ),
        (
            "routes/page.lr",
            "«function Home()» { return <h1>a</h1> }\n\n«export default» Home;\n",
            "Home",
            Arg::from(NoteId::APage),
            "page Home()",
        ),
        (
            "routes/layout.lr",
            "«function Frame({ children })» { return <main>@{children}</main> }\n«export default» Frame\n",
            "Frame",
            Arg::from(NoteId::ALayout),
            "layout Frame(Markup children)",
        ),
        (
            COMPONENT,
            "«const Card = () =>» <p>a</p>\n«export default» Card\n",
            "Card",
            Arg::from(NoteId::AComponent),
            "component Card()",
        ),
    ] {
        println!("{file}");
        assert_errors(
            &[(path, file)],
            &[
                written_as_in_react(name, what, header, ""),
                needless_export_default(),
            ],
        );
    }
}

/// What a file exports is told by its code: any space may stand between the two words, a comment
/// too, which "counts as a space" (Lexical structure → Comments, rule 1).
#[test]
fn an_export_default_below_with_more_than_one_space_in_it_tells_the_page() {
    for between in ["  ", "\t", " <!-- the page --> "] {
        println!("{between:?}");
        let file = format!(
            "«const Header = () =>» <h1>a</h1>\n«const Shop = () =>» <main><Header /></main>\n«export{between}default» Shop\n"
        );
        assert_errors(
            &[("routes/page.lr", &file)],
            &[
                as_in_react("Header", "component Header()"),
                written_as_in_react("Shop", NoteId::APage, "page Shop()", ""),
                needless_export_default(),
            ],
        );
    }
}

/// Text in a comment or a string exports nothing.
#[test]
fn an_export_default_in_a_comment_or_a_string_tells_nothing() {
    for text in [
        "<!-- export default Header -->",
        "<!--\n  export default Header\n-->",
        "string note = \"export default Header\"",
        "string note = \"\"\"\n  export default Header\n  \"\"\"",
    ] {
        println!("{text}");
        let file =
            format!("«const Header = () =>» <h1>a</h1>\n{text}\npage Shop() {{ <Header /> }}\n");
        assert_errors(
            &[("routes/page.lr", &file)],
            &[as_in_react("Header", "component Header()")],
        );
    }
}

/// A function with its return type before its name is Laros's, so only its first letter is wrong.
#[test]
fn an_uppercase_function_that_returns_a_number_is_to_be_renamed() {
    for path in [LR, COMPONENT] {
        println!("{path}");
        assert_errors(
            &[(
                path,
                "function number «Total»(number n) { return n }\nfunction number twice() { return Total(1) * 2 }\n",
            )],
            &[error(S106::Lowercase {
                kind: NoteId::AFunction,
                right: "total",
            })
            .rewritten_as("total")],
        );
    }
}

/// Each place where a real component's props are read, with `§` for its parameter and `¤` for them.
const PLACES: [&str; 2] = [
    "component A(§) { <button on:click=@{() => log.info(¤)}>a</button> }\n",
    "component A(number n, §) {\n  string all = \"@{[¤]}\"\n  <p>@{all} @{n}</p>\n}\n",
];

#[test]
fn the_names_of_props_taken_apart_are_declared_and_no_others() {
    for (written, names, params) in [
        ("{ id, title }", "«id», «title»", "string id, string title"),
        (
            "{ id = \"x\", count = 1 }",
            "«id», «count»",
            "string id = \"x\", number count = 1",
        ),
        ("{ title: heading }", "«heading»", "string title"),
        ("{ id, ...others }", "«id», «others»", "string id"),
        ("{ id }: { id: number }", "«id»", "number id"),
    ] {
        for place in PLACES {
            let apart = || props_apart(written, &format!("component A({params})"));
            let marked = format!("«{written}»");
            assert_declares(
                (COMPONENT, place),
                (&marked, "number other"),
                names,
                &[apart()],
            );
            let file = place.replace('§', &marked).replace('¤', "«wrong1»");
            assert_errors(&[(COMPONENT, &file)], &[apart(), unknown_or_text("wrong1")]);
        }
    }
}

/// "Where the props have a type by name, like `Props`, nothing is guessed" (Declarations → The order
/// of parts), and what the file doesn't declare is no second mistake beside the component's.
#[test]
fn the_names_of_props_whose_type_is_declared_nowhere_are_declared() {
    let markup = "<p title=@{title}>@{size}</p>";
    let right = "component Card(… title, number size = 2)";
    let from = NoteId::EachTypeFrom.with(["Props"]);
    for form in [
        "«function Card({ title, size = 2 }: Props)» { return § }",
        "«const Card = ({ title, size = 2 }: Props) =>» §",
        "«const Card: React.FC<Props> = ({ title, size = 2 }) =>» (\n  §\n);",
    ] {
        println!("{form}");
        let file = format!(
            "{}\ncomponent B() {{ <Card title=\"b\" size=@{{2}} /> }}\n",
            form.replace('§', markup)
        );
        let expected = error(S179 {
            name: "Card",
            kind: NoteId::AComponent,
            right,
            moved: from.clone(),
            rest: "",
        });
        assert_errors(&[(COMPONENT, &file)], &[expected]);
    }
    let file = format!(
        "component Card(«{{ title, size = 2 }}: Props») {{ {markup} }}\ncomponent B() {{ <Card title=\"b\" size=@{{2}} /> }}\n"
    );
    let expected = error(S108::Parameter {
        found: "{ title, size = 2 }: Props",
        fix: NoteId::WriteAParameterForEachWithTypesFrom
            .with([Arg::from(right), Arg::from("Props")]),
    });
    assert_errors(&[(COMPONENT, &file)], &[expected]);
}
