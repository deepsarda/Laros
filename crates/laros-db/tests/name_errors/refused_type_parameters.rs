//! Type parameters on a declaration that takes none, `page P<T>()`, are one error at the list
//! (Language specification → Types → Generics, rules 3 and 5). A use of one of them inside the
//! declaration adds none, and anything else in it that's declared nowhere is reported.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, error, no_type, unknown};

/// The one error of the list `list` on `owner`, like "a page".
fn takes_none(owner: &str, list: &str) -> Expected {
    error(
        Code::S114,
        &format!("{owner} takes no type parameters"),
        &format!("Remove `{list}`."),
    )
}

fn an_impl_takes_none() -> Expected {
    error(
        Code::S114,
        "the type in an `impl` takes no type parameters",
        "Write a generic function instead, like `function boolean isEmpty<T>(Paged<T> page)`.",
    )
}

#[test]
fn a_refused_type_parameter_is_silent_all_through_its_declaration() {
    assert_errors(
        &[
            (
                "routes/page.lr",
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
                    "record Page { string id }\n",
                    "impl Page«<T, List<U>>» { function T f(T x, U y) { T z = x; return z } }\n",
                ),
            ),
            ("lib/posts.content.lr", "collection Posts«<T>» { T a }\n"),
        ],
        &[
            takes_none("a page", "<T>"),
            takes_none("a layout", "<T>"),
            takes_none("a store", "<T>"),
            takes_none("a newtype", "<T>"),
            takes_none("a tag", "<T, U>"),
            takes_none("an interface", "<T>"),
            an_impl_takes_none(),
            takes_none("a collection", "<T>"),
        ],
    );
}

#[test]
fn an_unknown_name_beside_a_refused_type_parameter_is_reported() {
    assert_errors(
        &[
            (
                "routes/page.lr",
                "page Home«<T>»(T a, «Nope» b) { <p>@{«nope»}</p> }\n",
            ),
            (
                "lib/a.store.lr",
                concat!(
                    "store Saved«<T>» { mut T n = null; mut «U» m = null }\n",
                    "interface Box«<T>» { function T get(«U» x) }\n",
                    "record Page { string id }\n",
                    "impl Page«<T>» { function T f(T x) { «U» z = x; return z } }\n",
                ),
            ),
        ],
        &[
            takes_none("a page", "<T>"),
            no_type("Nope"),
            unknown("nope", None),
            takes_none("a store", "<T>"),
            no_type("U"),
            takes_none("an interface", "<T>"),
            no_type("U"),
            an_impl_takes_none(),
            no_type("U"),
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
                "record Page { string id }\n",
                "impl Page«<Item>» { function Item f(Item x) { return x } }\n",
                "impl Page { function «Item» g() { return self } }\n",
                "function void f(«Item» x) { }\n",
            ),
        )],
        &[
            takes_none("an interface", "<Item>"),
            an_impl_takes_none(),
            no_type("Item"),
            no_type("Item"),
        ],
    );
}
