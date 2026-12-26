//! A name declared again where it's already declared around it (Language specification →
//! Declarations → Scope, rule 3: "A parameter, a local, a loop variable or a name bound by a
//! pattern can't take a name that's declared around it, all the way out to the file's
//! top-level names and imports"). The one error is at the second declaration, and says what
//! the first is, and where, in the style of "There's already something called `title`: the parameter
//! of `add`." A local is printed by its place, `[f block local N]`; a file's item by its name.
//!
//! A parameter of a named function, a value, a function of the file, a pattern's binding and
//! a field are in `worked_scope_examples`, `items` and the firewall tests. A local can't take a
//! type's name (a value's name starts lowercase), so the file's components, records and other
//! types are never what a local redeclares.

use laros_diagnostics::{Arg, NoteId, messages::F005};
use laros_hir::{FileKind, LocalId, ResolveAnchor};

use crate::resolve::{Full, full, full_at, local, resolve_first_item};
use crate::{RelatedLocal, RelatedLocalKind};

/// The locals of `body` named `name`, in arena order.
fn locals_named(body: &laros_hir::Body, name: &str) -> Vec<LocalId> {
    body.locals
        .iter()
        .filter(|(_, l)| l.name.as_str() == name)
        .map(|(id, _)| id)
        .collect()
}

/// `F005` at the second local named `name`, whose first declaration is `what`, a local of
/// `item`'s block.
fn again_as_local(body: &laros_hir::Body, item: &str, name: &str, what: NoteId) -> Full {
    let [first, second] = locals_named(body, name)[..] else {
        panic!("expected two locals named `{name}`");
    };
    full_at(
        ResolveAnchor::Local(second),
        F005::AnythingElse {
            name,
            first: on_line(what, &format!("[{item} block local {}]", first.into_raw())),
        },
        Some(RelatedLocal {
            local: first,
            kind: RelatedLocalKind::FirstDeclared,
        }),
    )
}

/// `F005` at the local `name`, whose first declaration is the file's `what`.
fn again_as_file_name(body: &laros_hir::Body, name: &str, what: Arg) -> Full {
    full_at(
        ResolveAnchor::Local(local(body, name)),
        F005::AnythingElse { name, first: what },
        None,
    )
}

/// "the variable on line {line}".
fn on_line(what: NoteId, line: &str) -> Arg {
    NoteId::OnLine.with([Arg::from(what), Arg::from(line)])
}

#[test]
fn a_local_named_like_a_lambdas_parameter_names_the_parameter_by_its_place() {
    let src = concat!(
        "function void f(List<number> xs) {\n",
        "  List<number> ys = xs.map((number n) => {\n",
        "    number n = 2\n",
        "    return n\n",
        "  })\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, false);
    assert_eq!(
        full(&res),
        [again_as_local(&body, "f", "n", NoteId::TheParameter)]
    );
}

#[test]
fn a_local_named_like_a_nested_functions_parameter_names_the_function() {
    let src = concat!(
        "component C() {\n",
        "  function void g(number a) {\n",
        "    number a = 1\n",
        "  }\n",
        "  <p>a</p>\n",
        "}\n",
    );
    let (body, res) =
        resolve_first_item("components/c.component.lr", FileKind::Component, src, false);
    let [_, second] = locals_named(&body, "a")[..] else {
        panic!("expected two locals named `a`");
    };
    // A named function's parameter is named by its function, as the spec's `add` is, so the
    // message prints no place.
    assert_eq!(
        full(&res),
        [full_at(
            ResolveAnchor::Local(second),
            F005::AnythingElse {
                name: "a",
                first: NoteId::TheParameterOf.with(["g"])
            },
            None
        )]
    );
}

#[test]
fn a_local_in_a_loop_named_like_its_loop_variable_names_the_loop_variable() {
    let src = concat!(
        "function void f(List<number> xs) {\n",
        "  for (number x of xs) {\n",
        "    number x = 1\n",
        "  }\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, false);
    assert_eq!(
        full(&res),
        [again_as_local(&body, "f", "x", NoteId::TheLoopVariable)]
    );
}

#[test]
fn a_local_named_like_a_components_ref_names_the_ref() {
    let src = concat!(
        "component C() {\n",
        "  ref dom.HTMLCanvasElement canvas\n",
        "  function void g() {\n",
        "    number canvas = 1\n",
        "  }\n",
        "  <canvas ref=@{canvas} />\n",
        "}\n",
    );
    let (body, res) =
        resolve_first_item("components/c.component.lr", FileKind::Component, src, false);
    assert_eq!(
        full(&res),
        [again_as_local(&body, "C", "canvas", NoteId::TheRef)]
    );
}

#[test]
fn a_local_named_like_a_body_function_names_the_function_by_its_place() {
    let src = concat!(
        "component C() {\n",
        "  function void helper() {}\n",
        "  function void g() {\n",
        "    number helper = 1\n",
        "  }\n",
        "  <p>a</p>\n",
        "}\n",
    );
    let (body, res) =
        resolve_first_item("components/c.component.lr", FileKind::Component, src, false);
    assert_eq!(
        full(&res),
        [again_as_local(
            &body,
            "C",
            "helper",
            NoteId::TheNamedFunction
        )]
    );
}

#[test]
fn a_local_in_a_catch_named_like_its_error_names_the_catch() {
    let src = concat!(
        "component C() {\n",
        "  <Boundary>\n",
        "    <p>a</p>\n",
        "  @catch (err, ctx) {\n",
        "    string err = \"x\"\n",
        "    <p>@{err}</p>\n",
        "  }\n",
        "  </Boundary>\n",
        "}\n",
    );
    let (body, res) =
        resolve_first_item("components/c.component.lr", FileKind::Component, src, false);
    assert_eq!(
        full(&res),
        [again_as_local(&body, "C", "err", NoteId::TheCaughtName)]
    );
}

/// The file's lowercase names: a constant, a metric and a cookie, each named with its kind and
/// printed place.
#[test]
fn a_local_named_like_a_files_constant_metric_or_cookie_names_its_kind() {
    let src = concat!(
        "function void f() {\n",
        "  number limit = 1\n",
        "  number visits = 2\n",
        "  number currency = 3\n",
        "}\n",
        "number limit = 5\n",
        "metric Counter<string> visits\n",
        "cookie string currency\n",
    );
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, false);
    assert_eq!(
        full(&res),
        [
            again_as_file_name(&body, "limit", on_line(NoteId::TheVariable, "[limit Name]")),
            again_as_file_name(&body, "visits", on_line(NoteId::TheMetric, "[visits Name]")),
            again_as_file_name(
                &body,
                "currency",
                on_line(NoteId::TheCookie, "[currency Name]")
            ),
        ]
    );
}

/// An import is a name around every body of its file: a local can't take it. Its place is the
/// imported name's own, like any other first declaration's.
#[test]
fn a_local_named_like_an_import_names_where_it_was_imported_from() {
    let src = concat!(
        "import { listTodos } from \"./todos.server\"\n",
        "function void f() {\n",
        "  number listTodos = 1\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("lib/a.lr", FileKind::Ordinary, src, false);
    assert_eq!(
        full(&res),
        [full_at(
            ResolveAnchor::Local(local(&body, "listTodos")),
            F005::Import {
                name: "listTodos",
                first: on_line(NoteId::TheImport, "[import ./todos.server Specifier(0)]")
            },
            None
        )]
    );
}
