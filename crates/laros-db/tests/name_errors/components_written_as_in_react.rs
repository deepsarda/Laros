//! A component written as in React "is one error, which stands for all of it …, so nothing in it is a second
//! error, and its name counts as declared", so `<Card />` finds it. "In a page's or a layout's file, the one
//! that the file exports by default is the page or the layout, and the advice says so." The names of the props
//! that a component of Laros takes apart count as declared too (Language specification → Declarations → The
//! order of parts).

use laros_diagnostics::words::Place;
use laros_diagnostics::{
    Message, NoteId,
    messages::{S106, S108, S179},
};

use crate::values_taken_apart::marked;
use crate::{
    Expected, assert_declares, assert_errors, assert_undeclared, error, of_word, unknown_or_text,
};

const COMPONENT: &str = "components/a.component.lr";
const LR: &str = "lib/a.lr";

/// The error over a component written as in React.
fn as_in_react() -> Expected {
    error(S179::Component {})
}

/// The forms of a component. What they use is declared nowhere.
const FORMS: [&str; 7] = [
    "«function Card({ title, size = 2 }) { return <p>{title} {size}</p> }»",
    "«export default function Card({ title }: Props) {\n  const [open, setOpen] = useState(false)\n  return (\n    <p onClick={() => setOpen(!open)}>{title}</p>\n  )\n}»",
    "«export async function Card(props) {\n  const post = await getPost(props.title)\n  return <p>{post.text}</p>\n}»",
    "«const Card = ({ title }) => <p className=\"big\">{format(title)}</p>»",
    "«const Card = ({ title }) => (\n  <p>{title}</p>\n)»",
    "«export const Card: React.FC<Props> = ({ title }) => {\n  return <p>{title}</p>\n}»",
    "«const Card: React.FC<{ title: string; size?: number }> = ({ title, size = 2 }) => { return <Row>{title}</Row> }»",
];

/// So each of them alone is what declares it below.
#[test]
fn a_component_that_nothing_declares_is_unknown() {
    assert_undeclared(&[(
        COMPONENT,
        "component B() { <div><«Card» title=\"b\" /></div> }\n",
    )]);
}

#[test]
fn a_component_as_in_react_is_declared_and_what_it_holds_adds_no_error() {
    for form in FORMS {
        println!("{form}");
        let file = format!(
            "component A() {{ <Card title=\"a\" size=@{{1}} /> }}\n{form}\ncomponent B() {{ <div><Card title=\"b\" /></div> }}\n"
        );
        assert_errors(&[(COMPONENT, &file)], &[as_in_react()]);
        // No component may stand in this file, and the one error is enough here too.
        assert_errors(&[(LR, form)], &[as_in_react()]);
    }
}

/// Another file finds it by its name, whether or not it's written with an `export`.
#[test]
fn an_import_of_a_component_as_in_react_has_no_error() {
    let using = concat!(
        "import { Card } from \"./card.component\"\n",
        "component B() { <Card title=\"b\" size=@{2} /> }\n",
    );
    for form in FORMS {
        println!("{form}");
        assert_errors(
            &[("components/card.component.lr", form), (COMPONENT, using)],
            &[as_in_react()],
        );
    }
}

/// "… and whose body holds a tag or whose file is a component's, a page's or a layout's."
#[test]
fn an_uppercase_function_with_no_type_in_a_components_file_is_one_as_in_react() {
    for body in ["{ return null }", "{ return render() }"] {
        println!("{body}");
        let file = format!(
            "«function Card({{ title }}) {body}»\ncomponent B() {{ <Card title=\"b\" /> }}\nfunction Markup? render() {{ return null }}\n"
        );
        assert_errors(&[(COMPONENT, &file)], &[as_in_react()]);
    }
}

/// Somebody is still typing it, so what's below stands on its own.
#[test]
fn a_component_that_breaks_off_behind_its_arrow_leaves_the_one_below_it() {
    let file = "«export const Card = () =>»\ncomponent B() { <Card title=\"b\" /> }\n";
    assert_errors(&[(COMPONENT, file)], &[as_in_react()]);
}

/// `export default Home` below its declaration exports it as `export default function Home()` does. Anything
/// else in the file is a component.
#[test]
fn what_a_routes_file_exports_by_default_is_its_page_or_its_layout() {
    let page = || Message::from(S179::Page {});
    let layout = || Message::from(S179::Layout {});
    let component = || Message::from(S179::Component {});
    let below = || of_word("export default", Place::Declaration);
    let home = "«export default function Home() { return <h1>a</h1> }»\n";
    let home_below = "«const Home = () => <h1>a</h1>»\n\n«export default» Home\n";
    let main = "«export default function Main({ children }) { return <main>{children}</main> }»\n";
    let main_below =
        "«function Main({ children }) { return <main>{children}</main> }»\n«export default» Main\n";
    let row = "«function Row({ label }) { return <li>{label}</li> }»\n";
    let rows = "page Home() { <ul><Row label=\"a\" /></ul> }\n";
    let frame = "layout Main(Markup children) { <div><Row label=\"a\" />@{children}</div> }\n";
    for (path, file, expected) in [
        ("routes/page.lr", home.to_owned(), vec![error(page())]),
        ("routes/not-found.lr", home.to_owned(), vec![error(page())]),
        ("routes/forbidden.lr", home.to_owned(), vec![error(page())]),
        (
            "routes/page.lr",
            home_below.to_owned(),
            vec![error(page()), below()],
        ),
        ("routes/layout.lr", main.to_owned(), vec![error(layout())]),
        (
            "routes/layout.lr",
            main_below.to_owned(),
            vec![error(layout()), below()],
        ),
        (
            "routes/page.lr",
            format!("{row}{home}"),
            vec![error(component()), error(page())],
        ),
        (
            "routes/page.lr",
            format!("{row}{rows}"),
            vec![error(component())],
        ),
        (
            "routes/layout.lr",
            format!("{row}{frame}"),
            vec![error(component())],
        ),
        (
            COMPONENT,
            home_below.to_owned(),
            vec![error(component()), below()],
        ),
    ] {
        println!("{path}\n{file}");
        assert_errors(&[(path, &file)], &expected);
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

/// The type behind the braces, which the file doesn't declare here, is part of the one mistake.
#[test]
fn the_names_of_props_taken_apart_are_declared_and_no_others() {
    let apart = || {
        error(S108::Component {
            example: "component Card(string title, number price)",
        })
    };
    for (written, names) in [
        ("{ id, title }", "«id», «title»"),
        ("{ id = \"x\", count = 1 }", "«id», «count»"),
        ("{ title: heading }", "«heading»"),
        ("{ id, ...others }", "«id», «others»"),
        ("{ id }: { id: number }", "«id»"),
        ("{ id, size = 2 }: Props", "«id», «size»"),
    ] {
        for place in PLACES {
            let marked = marked(written);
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
