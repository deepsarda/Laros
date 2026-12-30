//! An interface says what a type can do (Language specification → Types → Interfaces). It's a constraint of a type
//! parameter and no type of a value, and a type implements it at most once.

use laros_diagnostics::Message;
use laros_diagnostics::messages::{T002, T004, T006};

use crate::marked_rows::{Around, assert_rows};

const AROUND: Around<'_> = Around {
    path: "lib/a.lr",
    above: "\
record User { string name }
interface Named { function string label() }
interface Titled { function string label() }
",
    beside: &[],
};

/// "Values whose type is an interface don't exist in v1."
#[test]
fn an_interface_is_no_type_of_a_value() {
    let interface = |name| vec![T002::Interface { name }.into()];
    assert_rows(
        AROUND,
        vec![
            ("function void show(«Named» n) {}", interface("Named")),
            (
                "function void show(List<«Named»> all) {}",
                interface("Named"),
            ),
            ("record Card { «Named» shown }", interface("Named")),
            (
                "function void sort(«Comparable» first) {}",
                interface("Comparable"),
            ),
            ("function void show<T>(T n) where T is Named {}", vec![]),
            (
                "function void sort<T>(List<T> all) where T is Comparable {}",
                vec![],
            ),
            ("function void show(User n) {}", vec![]),
        ],
    );
    let in_a_component = Around {
        path: "ui/a.component.lr",
        ..AROUND
    };
    assert_rows(
        in_a_component,
        vec![
            (
                "component Badge(«Named» n) { <p>Hello</p> }",
                interface("Named"),
            ),
            ("component Badge(User n) { <p>Hello</p> }", vec![]),
        ],
    );
}

#[test]
fn an_interface_has_each_function_once() {
    let twice = || -> Vec<Message> {
        let (interface, name) = ("Priced", "price");
        vec![T006::InInterface { interface, name }.into()]
    };
    assert_rows(
        AROUND,
        vec![
            (
                "interface Priced {\n  function number price()\n  function string «price»()\n}",
                twice(),
            ),
            // One name for two lists of parameters, as in Java.
            (
                "interface Priced { function number price(); function number «price»(number count) }",
                twice(),
            ),
            (
                "interface Priced { function number price(); function number priceOf(number count) }",
                vec![],
            ),
        ],
    );
}

/// "A type implements an interface at most once", and "each member name is used once per type". A second `impl` of one
/// interface repeats its functions as well, and that's the same mistake.
#[test]
fn a_second_impl_of_an_interface_has_one_error() {
    let second = || -> Vec<Message> {
        vec![
            T004 {
                interface: "Named",
                r#type: "User",
                first: "4",
            }
            .into(),
        ]
    };
    let taken = || -> Vec<Message> {
        vec![
            T006::Method {
                r#type: "User",
                name: "label",
                first: "4",
            }
            .into(),
        ]
    };
    let above = format!(
        "{}impl Named for User {{ function string label() {{ return self.name }} }}\n",
        AROUND.above
    );
    let around = Around {
        above: &above,
        ..AROUND
    };
    assert_rows(
        around,
        vec![
            (
                "«impl Named for User { function string label() { return \"@{self.name}!\" } }»",
                second(),
            ),
            // The name of the function is taken, and the interface isn't.
            (
                "impl Titled for User { function string «label»() { return self.name } }",
                taken(),
            ),
            (
                "impl User { function string «label»() { return self.name } }",
                taken(),
            ),
            (
                "impl User { function string title() { return self.name } }",
                vec![],
            ),
        ],
    );
}
