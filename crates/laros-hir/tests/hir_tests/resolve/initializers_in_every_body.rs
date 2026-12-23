//! Body rule 4 (Declarations → Components, pages and layouts → The body; Compiler → 10. The
//! front end → Name resolution → Scopes inside a body, rule 5) for the ways a function value
//! reaches a call, and for every body that sets values in order: a store's and a layout's as a
//! component's. A function handed straight to a call runs then, whether it's written as a lambda
//! or by name; one kept in a record runs later, if ever (Effects and contexts, rule 2: "A
//! function value is kept whenever it isn't handed straight to a call").

use laros_diagnostics::Code;
use laros_hir::{Body, BodyResolution, ExprId, FileKind, ResolveAnchor};

use crate::resolve::{Full, full, local, resolve_first_item, uses};
use crate::{RelatedLocal, RelatedLocalKind};

fn resolve(file: &str, kind: FileKind, src: &str) -> (Body, BodyResolution) {
    resolve_first_item(file, kind, src, false)
}

/// Rule 4's error: "`total` is set by calling sum, which calls rate, which reads `taxRate`,
/// declared below" / "Move `taxRate` above `total`.", at the initializer's use of `chain`'s
/// first function.
fn reads_below(at: ExprId, value: &str, chain: &str, later: &str) -> Full {
    (
        Code::F010,
        ResolveAnchor::Expr(at),
        format!("`{value}` is set by calling {chain}, which reads `{later}`, declared below"),
        format!("Move `{later}` above `{value}`."),
        None,
    )
}

/// `xs.map(f)` hands `f` to the call as `xs.map((number n) => f(n))` does: both run `f` while
/// the value is set, so both are the error, at their use of `f`.
#[test]
fn a_function_handed_by_name_and_its_lambda_wrapper_give_the_same_error() {
    let (body, res) = resolve(
        "components/c.component.lr",
        FileKind::Component,
        concat!(
            "component C(List<number> xs) {\n",
            "  function number f(number n) { return g() + n }\n",
            "  List<number> wrapped = xs.map((number n) => f(n))\n",
            "  List<number> named = xs.map(f)\n",
            "  number later = 1\n",
            "  function number g() { return later }\n",
            "  <p>@{wrapped.size} @{named.size}</p>\n",
            "}\n",
        ),
    );
    let f = uses(&body, "f");
    assert_eq!(f.len(), 2);
    assert_eq!(
        full(&res),
        [
            reads_below(f[0], "wrapped", "f, which calls g", "later"),
            reads_below(f[1], "named", "f, which calls g", "later"),
        ]
    );
}

/// A function kept rather than called while the value is set runs later, if ever: stored by
/// name or wrapped in a lambda, it reads nothing below the value then, and both are fine.
#[test]
fn a_function_kept_by_name_and_its_lambda_wrapper_are_both_fine() {
    let (_, res) = resolve(
        "components/c.component.lr",
        FileKind::Component,
        concat!(
            "component C() {\n",
            "  function number viaLater() { return readLater() }\n",
            "  () => number byName = viaLater\n",
            "  () => number wrapped = () => viaLater()\n",
            "  number later = 1\n",
            "  function number readLater() { return later }\n",
            "  <p>@{byName()} @{wrapped()}</p>\n",
            "}\n",
        ),
    );
    assert_eq!(full(&res), []);
}

/// A called function that returns a record of handlers keeps them: they run when something
/// calls them, after every value is set, so setting `h` reads nothing below it.
#[test]
fn a_record_of_handlers_returned_from_a_called_function_runs_nothing_then() {
    let (_, res) = resolve(
        "components/c.component.lr",
        FileKind::Component,
        concat!(
            "component C() {\n",
            "  function Handlers make() { return Handlers { onTap: () => readLater(), onHold: readLater } }\n",
            "  Handlers h = make()\n",
            "  number later = 1\n",
            "  function number readLater() { return later }\n",
            "  <button on:click=@{() => h.onTap()}>Tap</button>\n",
            "}\n",
            "record Handlers { () => number onTap; () => number onHold }\n",
        ),
    );
    assert_eq!(full(&res), []);
}

/// A store's values are set in order as a component's are: a `mut` and a `derived` value set
/// by calling a function that calls through to a value below them are each the error. (The
/// functions an initializer calls stand above it: one used above its declaration from an
/// initializer is "isn't declared yet", Scopes inside a body, rule 2.)
#[test]
fn a_store_value_set_through_a_function_reading_a_later_value_is_the_error() {
    let (body, res) = resolve(
        "stores/cart.store.lr",
        FileKind::Store,
        concat!(
            "store Cart {\n",
            "  function number start() { return read() }\n",
            "  function number twice() { return start() * 2 }\n",
            "  mut number count = start()\n",
            "  derived number doubled = twice()\n",
            "  number base = 2\n",
            "  function number read() { return base }\n",
            "}\n",
        ),
    );
    assert_eq!(
        full(&res),
        [
            reads_below(
                uses(&body, "start")[1],
                "count",
                "start, which calls read",
                "base"
            ),
            reads_below(
                uses(&body, "twice")[0],
                "doubled",
                "twice, which calls start, which calls read",
                "base"
            ),
        ]
    );
}

/// A layout's body is a component's: an initializer calling through to a later value is the
/// error.
#[test]
fn a_layout_value_set_through_a_function_reading_a_later_value_is_the_error() {
    let (body, res) = resolve(
        "routes/layout.lr",
        FileKind::Layout,
        concat!(
            "layout Root(Markup children) {\n",
            "  function string name() { return site() }\n",
            "  string title = name()\n",
            "  string shop = \"Shop\"\n",
            "  function string site() { return shop }\n",
            "  <main><h1>@{title}</h1>@{children}</main>\n",
            "}\n",
        ),
    );
    assert_eq!(
        full(&res),
        [reads_below(
            uses(&body, "name")[0],
            "title",
            "name, which calls site",
            "shop"
        )]
    );
}

/// A plain function's body runs top to bottom, so a function declared inside it sees only
/// what's above it: reading a sibling declared below is "isn't declared yet", and nothing else.
#[test]
fn a_nested_function_reading_a_later_sibling_in_a_plain_function_is_not_declared_yet() {
    let (body, res) = resolve(
        "lib/a.lr",
        FileKind::Ordinary,
        concat!(
            "function number outer() {\n",
            "  function number inner() { return later }\n",
            "  number later = 1\n",
            "  return inner()\n",
            "}\n",
        ),
    );
    assert_eq!(
        full(&res),
        [(
            Code::F006,
            ResolveAnchor::Expr(uses(&body, "later")[0]),
            format!(
                "`later` isn't declared yet: it's declared below, at [outer block local {}]",
                local(&body, "later").into_raw()
            ),
            String::from("Move its declaration above this line."),
            Some(RelatedLocal {
                local: local(&body, "later"),
                kind: RelatedLocalKind::DeclaredBelow,
            }),
        )]
    );
}
