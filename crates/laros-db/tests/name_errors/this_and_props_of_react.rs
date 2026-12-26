//! "`this` | `self` in an `impl`. Elsewhere the value's own name: `title` for `this.title`", and
//! "`props`, in a component, a page or a layout | the parameter's own name: `title` for
//! `props.title`" (API reference → 3.10 JavaScript globals and what replaces them).

use crate::{Expected, assert_errors, assert_no_errors, not_laros, unknown, unknown_or_text};

const COMPONENT: &str = "components/a.component.lr";
const LR: &str = "lib/a.lr";

fn no_props() -> Expected {
    not_laros("props")
}

/// A type with methods, whose one body is `§`.
const IN_AN_IMPL: [&str; 4] = [
    "record Todo { string title }\nimpl Todo {\n  function string label() { return \"a\" }\n  function void go(List<string> xs) { § }\n}\n",
    "record Todo { string title }\nimpl Todo {\n  function string label() { return \"a\" }\n  function void go(List<string> xs) {\n    function void inner() { § }\n    inner()\n  }\n}\n",
    "record Todo { string title }\nimpl Todo {\n  function string label() { return \"a\" }\n  function void go(List<string> xs) { xs.forEach((string x) => { § }) }\n}\n",
    "interface Named { function string label() }\nrecord Todo { string title }\nimpl Named for Todo {\n  function string label() {\n    §\n    return \"a\"\n  }\n}\n",
];

/// What a method does with `this`, with a mark on each.
const USES_IN_AN_IMPL: [&str; 9] = [
    "log.info(«this».title)",
    "log.info(«this»)",
    "log.info(«this».label())",
    "log.info(\"@{«this».title} a\")",
    "if («this».title == «this».label()) { log.info(1) }",
    "Todo other = «this»",
    "log.info(«this»?.title, («this»).title)",
    "log.info([«this»], a: «this».title.length)",
    "log.info(«this»[0], «this» == «this»)",
];

/// "`laros fix`" writes `self` for it, and nothing is left to say of the method.
#[test]
fn this_in_an_impl_is_self_and_is_right_once_thats_written() {
    for place in IN_AN_IMPL {
        for uses in USES_IN_AN_IMPL {
            println!("{uses} in {place}");
            let count = uses.matches("«this»").count();
            let expected = vec![not_laros("this").rewritten_as("self"); count];
            assert_errors(&[(LR, &place.replace('§', uses))], &expected);
            let mended = uses.replace("«this»", "self");
            assert_no_errors(&[(LR, &place.replace('§', &mended))]);
        }
    }
}

/// A component with a parameter, state and a function, and what its body does in `§`.
const A_COMPONENT: &str = "component Card(string title, number size = 2) {\n  mut number count = 0\n  function void save() { count = 1 }\n  <p on:click=@{() => { § }}>@{title}</p>\n}\n";

#[test]
fn this_anywhere_else_is_the_own_name_of_what_follows_it() {
    for (path, file, name) in [
        (
            COMPONENT,
            A_COMPONENT.replace('§', "log.info(«this».title)"),
            "title",
        ),
        (
            COMPONENT,
            A_COMPONENT.replace('§', "log.info(«this».size + 1)"),
            "size",
        ),
        (
            COMPONENT,
            A_COMPONENT.replace('§', "«this».count = 1"),
            "count",
        ),
        (
            COMPONENT,
            A_COMPONENT.replace('§', "«this».count += 1"),
            "count",
        ),
        (COMPONENT, A_COMPONENT.replace('§', "«this».save()"), "save"),
        (
            LR,
            String::from("function string f(string a) { return «this».a }\n"),
            "a",
        ),
        (
            LR,
            String::from("function void f() {\n  number b = 1\n  log.info(«this».b)\n}\n"),
            "b",
        ),
        // A store's function finds one that's written below it.
        (
            "lib/cart.store.lr",
            String::from(
                "store Cart {\n  mut number count = 0\n  function void add() { «this».clear() }\n  function void clear() { count = 0 }\n}\n",
            ),
            "clear",
        ),
    ] {
        println!("{file}");
        let this = not_laros("this").rewritten_with(&format!(".{name}"), name);
        assert_errors(&[(path, &file)], &[this]);
    }
}

#[test]
fn this_with_nothing_in_scope_behind_it_has_no_edit() {
    for uses in [
        "log.info(«this».missing)",
        "log.info(«this»)",
        "«this».setState(1)",
        "log.info(«this».state.count)",
        "log.info(«this».props.title)",
        "log.info(«this»[0])",
        "«this»(1)",
        // One that's written almost so is another name.
        "log.info(«this».titel)",
    ] {
        println!("{uses}");
        let file = A_COMPONENT.replace('§', uses);
        assert_errors(&[(COMPONENT, &file)], &[not_laros("this")]);
    }
    assert_errors(
        &[("lib/a.test.lr", "test \"a\" { log.info(«this».a) }\n")],
        &[not_laros("this")],
    );
    // A field of the record has no name of its own outside the `impl`.
    assert_errors(
        &[(
            LR,
            "record Todo { string title }\nfunction string f(Todo todo) { return «this».title }\n",
        )],
        &[not_laros("this")],
    );
}

#[test]
fn props_in_a_component_a_page_or_a_layout_is_the_own_name_of_the_parameter() {
    for (path, file, name) in [
        (
            COMPONENT,
            A_COMPONENT.replace('§', "log.info(«props».title)"),
            "title",
        ),
        (
            COMPONENT,
            A_COMPONENT.replace('§', "log.info(«props».size + 1)"),
            "size",
        ),
        (
            COMPONENT,
            String::from("component Card(string title) { <p class=@{«props».title}>a</p> }\n"),
            "title",
        ),
        (
            COMPONENT,
            String::from(
                "component Card(() => void onSave) {\n  function void go() { «props».onSave() }\n  <p on:click=@{go}>a</p>\n}\n",
            ),
            "onSave",
        ),
        (
            "routes/todo/[id]/page.lr",
            String::from("page Todo(string id) { <p>@{«props».id}</p> }\n"),
            "id",
        ),
        (
            "routes/layout.lr",
            String::from("layout Site(Markup children) { <main>@{«props».children}</main> }\n"),
            "children",
        ),
    ] {
        println!("{file}");
        let props = no_props().rewritten_with(&format!(".{name}"), name);
        assert_errors(&[(path, &file)], &[props]);
    }
}

#[test]
fn props_with_no_parameter_behind_it_has_no_edit() {
    for uses in [
        "log.info(«props».missing)",
        "log.info(«props»)",
        "log.info(«props».params.id)",
        "«props».onSave()",
        "log.info(«props»[0])",
    ] {
        println!("{uses}");
        let file = A_COMPONENT.replace('§', uses);
        assert_errors(&[(COMPONENT, &file)], &[no_props()]);
    }
}

/// Only a component, a page and a layout have parameters that React's `props` holds. Anywhere else
/// it's a variable that nobody declared.
#[test]
fn props_anywhere_else_is_a_name_like_any_other() {
    for (path, file) in [
        (
            LR,
            "function string f(string title) { return «props».title }\n",
        ),
        (LR, "function void f() { log.info(«props») }\n"),
        (LR, "string a = «props».title\n"),
        (
            LR,
            "record Todo { string title }\nimpl Todo { function string f() { return «props».title } }\n",
        ),
        (
            "lib/cart.store.lr",
            "store Cart {\n  mut number count = 0\n  function void add() { count = «props».count }\n}\n",
        ),
        ("lib/a.test.lr", "test \"a\" { log.info(«props».a) }\n"),
    ] {
        println!("{file}");
        let expected = if file.contains("(«props»)") {
            unknown_or_text("props")
        } else {
            unknown("props", None)
        };
        assert_errors(&[(path, file)], &[expected]);
    }
}

/// "One that your file declares or imports is yours."
#[test]
fn a_this_or_a_props_that_is_declared_or_imported_is_the_files_own() {
    for name in ["this", "props"] {
        for (path, file) in [
            (
                COMPONENT,
                "component C(Card §) { <p>@{§.title}</p> }\nrecord Card { string title }\n",
            ),
            (
                COMPONENT,
                "component C(string title) {\n  Card § = { title: title }\n  <p>@{§.title}</p>\n}\nrecord Card { string title }\n",
            ),
            (
                COMPONENT,
                "import { § } from \"./b\"\ncomponent C(string title) { <p>@{§.title} @{§}</p> }\n",
            ),
            (
                LR,
                "record Card { string title }\nimpl Card { function string f(Card §) { return §.title } }\n",
            ),
            (LR, "number § = 1\nfunction number f() { return § + 1 }\n"),
        ] {
            let [file, other] = [file, "number § = 1\n"].map(|text| text.replace('§', name));
            println!("{file}");
            assert_no_errors(&[(path, &file), ("components/b.lr", &other)]);
        }
    }
}
