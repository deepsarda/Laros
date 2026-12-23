//! A body's functions see each other in any order (Declarations → Scope, rule 2), and so does
//! every lookup that starts inside one of them, a lambda's included (Compiler → 10. The front end
//! → Name resolution → Scopes inside a body, rule 1). A lambda at the body's root isn't a
//! function of the body: a body function declared below it is "isn't declared yet" there (the
//! same section's worked scope tree).

use laros_base::ArenaMap;
use laros_diagnostics::Code;
use laros_hir::{Body, BodyResolution, ExprId, FileKind, Resolution, ResolveAnchor};

use crate::resolve::{Full, full, local, resolve_first_item, uses};
use crate::{RelatedLocal, RelatedLocalKind};

fn component(src: &str) -> (Body, BodyResolution) {
    resolve_first_item("components/c.component.lr", FileKind::Component, src, false)
}

/// Each use of each name, resolved to the one local of that name.
fn all_local(body: &Body, names: &[&str]) -> ArenaMap<ExprId, Resolution> {
    names
        .iter()
        .flat_map(|name| {
            let target = local(body, name);
            uses(body, name)
                .into_iter()
                .map(move |at| (at, Resolution::Local(target)))
        })
        .collect()
}

/// The error for `name` used at `at`, above its declaration in the body `C`.
fn not_declared_yet(body: &Body, at: ExprId, name: &str) -> Full {
    let declared = local(body, name);
    (
        Code::F006,
        ResolveAnchor::Expr(at),
        format!(
            "`{name}` isn't declared yet: it's declared below, at [C block local {}]",
            declared.into_raw()
        ),
        String::from("Move its declaration above this line."),
        Some(RelatedLocal {
            local: declared,
            kind: RelatedLocalKind::DeclaredBelow,
        }),
    )
}

#[test]
fn a_lambda_inside_a_body_function_sees_body_functions_declared_below() {
    let (body, res) = component(concat!(
        "component C(List<number> xs) {\n",
        "  function List<number> f() { return xs.map((number n) => g(n)) }\n",
        "  function List<number> h() { return xs.map((number m) => xs.map((number k) => g(k + m)).length) }\n",
        "  function number g(number x) { return x + 1 }\n",
        "  <p>@{f().length} @{h().length}</p>\n",
        "}\n",
    ));
    assert_eq!(full(&res), []);
    assert_eq!(
        res.expr_resolutions,
        all_local(&body, &["xs", "n", "g", "m", "k", "x", "f", "h"])
    );
}

#[test]
fn a_function_nested_in_a_body_function_sees_body_functions_declared_below() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  function number f() {\n",
        "    function number inner() { return g() }\n",
        "    return inner()\n",
        "  }\n",
        "  function number g() { return 1 }\n",
        "  <p>@{f()}</p>\n",
        "}\n",
    ));
    assert_eq!(full(&res), []);
    assert_eq!(res.expr_resolutions, all_local(&body, &["g", "inner", "f"]));
}

#[test]
fn a_lambda_in_a_root_initializer_does_not_see_a_body_function_declared_below() {
    let (body, res) = component(concat!(
        "component C(List<number> xs) {\n",
        "  List<number> ys = xs.map((number n) => g(n))\n",
        "  function number g(number x) { return x + 1 }\n",
        "  <p>@{ys.length}</p>\n",
        "}\n",
    ));
    let g_use = uses(&body, "g")[0];
    assert_eq!(full(&res), [not_declared_yet(&body, g_use, "g")]);
    // The use still names the one `g` there is, so type checking reads its real type and
    // nothing else is reported about it.
    assert_eq!(
        res.expr_resolutions,
        all_local(&body, &["xs", "n", "g", "x", "ys"])
    );
}

#[test]
fn a_lambda_in_root_markup_does_not_see_a_body_function_declared_below() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  <button on:click=@{() => g()}>Go</button>\n",
        "  function void g() { }\n",
        "}\n",
    ));
    let g_use = uses(&body, "g")[0];
    assert_eq!(full(&res), [not_declared_yet(&body, g_use, "g")]);
    assert_eq!(
        res.expr_resolutions,
        ArenaMap::from_iter([(g_use, Resolution::Local(local(&body, "g")))])
    );
}
