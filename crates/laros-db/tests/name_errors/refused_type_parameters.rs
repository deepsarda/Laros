//! Type parameters on a declaration that takes none, `page P<T>()`, are one error at the list
//! (Language specification → Types → Generics, rules 3 and 5). A use of one of them inside the
//! declaration adds none, and anything else in it that's declared nowhere is reported.

use laros_diagnostics::{Arg, NoteId, messages::S114};

use crate::{Expected, assert_errors, error, no_type, unknown};

/// The one error of the list `list` on `owner`, like "a page".
fn takes_none(owner: impl Into<Arg>, list: &str) -> Expected {
    error(S114 {
        kind: owner,
        fix: NoteId::RemoveIt.with([list]),
    })
}

fn an_impl_takes_none() -> Expected {
    error(S114 {
        kind: NoteId::TheTypeInAnImpl,
        fix: NoteId::WriteAGenericFunction,
    })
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
            takes_none(NoteId::APage, "<T>"),
            takes_none(NoteId::ALayout, "<T>"),
            takes_none(NoteId::AStore, "<T>"),
            takes_none(NoteId::ANewtype, "<T>"),
            takes_none(NoteId::ATag, "<T, U>"),
            takes_none(NoteId::AnInterface, "<T>"),
            an_impl_takes_none(),
            takes_none(NoteId::ACollection, "<T>"),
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
            takes_none(NoteId::APage, "<T>"),
            no_type("Nope"),
            unknown("nope", None),
            takes_none(NoteId::AStore, "<T>"),
            no_type("U"),
            takes_none(NoteId::AnInterface, "<T>"),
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
            takes_none(NoteId::AnInterface, "<Item>"),
            an_impl_takes_none(),
            no_type("Item"),
            no_type("Item"),
        ],
    );
}
