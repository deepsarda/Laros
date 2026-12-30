//! Type parameters on a declaration that takes none, `page P<T>()`, are one error at the list
//! (Language specification → Types → Generics, rules 3 and 5). A use of one of them inside the
//! declaration adds none, and anything else in it that's declared nowhere is reported.

use laros_diagnostics::messages::S114;

use crate::{Expected, assert_errors, error, no_type, no_type_parameter, unknown};

/// The one error of the type parameters on `kind`, like "A page".
fn takes_none(kind: &str) -> Expected {
    error(S114::Kind { kind })
}

#[test]
fn a_refused_type_parameter_is_silent_all_through_its_declaration() {
    assert_errors(
        &[
            (
                "routes/[a]/page.lr",
                "page Home«<T>»(T a) { T b = a; <p>@{b}</p> }\n",
            ),
            (
                "routes/layout.lr",
                "layout Frame«<T>»(Markup children, T a) { <p>@{a}@{children}</p> }\n",
            ),
            (
                "lib/a.store.lr",
                concat!(
                    "store Saved«<T>» {\n",
                    "  mut T n = null\n",
                    "  function T get(T x) { T y = x; return y }\n",
                    "}\n",
                    "newtype Id«<T>»(T)\n",
                ),
            ),
            (
                "lib/a.server.lr",
                concat!(
                    "tag Row«<T, U>»(T a, List<U> b)\n",
                    "interface Box«<T>» { function T get(T x) }\n",
                ),
            ),
            ("lib/posts.content.lr", "collection Posts«<T>» { T a }\n"),
        ],
        &[
            takes_none("A page"),
            takes_none("A layout"),
            takes_none("A store"),
            takes_none("A newtype"),
            takes_none("A tag"),
            takes_none("An interface"),
            takes_none("A collection"),
        ],
    );
}

#[test]
fn an_unknown_name_beside_a_refused_type_parameter_is_reported() {
    assert_errors(
        &[
            (
                "routes/[a]/[b]/page.lr",
                "page Home«<T>»(T a, «Nope» b) { <p>@{«nope»}</p> }\n",
            ),
            (
                "lib/a.store.lr",
                concat!(
                    "store Saved«<T>» { mut T n = null; mut «U» m = null }\n",
                    "interface Box«<T>» { function T get(«U» x) }\n",
                    "record Page { string id }\n",
                    "impl Page { function void f() { «U» z = null } }\n",
                ),
            ),
        ],
        &[
            takes_none("A page"),
            no_type("Nope"),
            unknown("nope", None),
            takes_none("A store"),
            no_type("U"),
            takes_none("An interface"),
            no_type_parameter("U"),
            no_type_parameter("U"),
        ],
    );
}

#[test]
fn a_refused_type_parameter_is_unknown_outside_its_declaration() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "interface Box«<Item>» { function Item get(Item x) }\n",
                "function void f(«Item» x) { }\n",
            ),
        )],
        &[takes_none("An interface"), no_type("Item")],
    );
}
