//! Which kind of body each inner body is (Compiler → 10. The front end → Bodies): a task handed to
//! `action(...)` or `formFor(...)` runs later as waited calls, and so does every lambda and
//! function written anywhere inside it; an event handler runs over a part's lifetime; any
//! other lambda or nested function takes the kind of the body it's written in.

use std::collections::BTreeMap;

use laros_hir::{
    Body, BodyKind, BodyKinds, Expr, FileKind, InnerBodyId, ItemKind, compute_body_kinds,
};

use crate::resolve::resolve_first_item;

fn kinds(path: &str, file_kind: FileKind, item_kind: ItemKind, src: &str) -> (Body, BodyKinds) {
    let (body, res) = resolve_first_item(path, file_kind, src, false);
    assert_eq!(res.diagnostics, vec![], "got: {}", res.dump());
    let kinds = compute_body_kinds(item_kind, file_kind, &body, &res);
    (body, kinds)
}

/// The inner bodies of `body`, in the written order of their lambdas or functions.
fn inner_ids(body: &Body) -> Vec<InnerBodyId> {
    body.inner.iter().map(|(id, _)| id).collect()
}

fn all(body: &Body, kind: BodyKind) -> BTreeMap<InnerBodyId, BodyKind> {
    inner_ids(body).into_iter().map(|id| (id, kind)).collect()
}

#[test]
fn lambdas_in_a_list_map_record_and_call_inside_a_task_are_all_waited_calls() {
    let (body, kinds) = kinds(
        "components/runner.component.lr",
        FileKind::Component,
        ItemKind::Component,
        concat!(
            "component Runner(List<number> items) {\n",
            "  Action<void> act = action(() => {\n",
            "    List<() => number> fs = [() => 1]\n",
            "    Map<string, () => number> named = { \"two\": () => 2 }\n",
            "    Box b = Box { f: () => 3 }\n",
            "    List<number> doubled = items.map((number x) => x * 2)\n",
            "  })\n",
            "  <div />\n",
            "}\n",
            "record Box { () => number f }\n",
        ),
    );
    assert_eq!(kinds.root, BodyKind::Lifetime);
    // The task, then the list's, the map's, the record's and the `map` call's lambdas.
    assert_eq!(body.inner.len(), 5);
    assert_eq!(kinds.inner, all(&body, BodyKind::WaitedCalls));
}

#[test]
fn a_task_handed_to_form_for_is_waited_calls_and_a_lambda_beside_it_keeps_the_lifetime() {
    let (body, kinds) = kinds(
        "components/f.component.lr",
        FileKind::Component,
        ItemKind::Component,
        concat!(
            "component F() {\n",
            "  Form<string, void, string> form = formFor((string s) => {\n",
            "    List<number> xs = [1].map((number x) => x)\n",
            "  }).optimistic(1, (string s) => 2)\n",
            "  <div />\n",
            "}\n",
        ),
    );
    let ids = inner_ids(&body);
    assert_eq!(kinds.root, BodyKind::Lifetime);
    assert_eq!(
        kinds.inner,
        BTreeMap::from([
            (ids[0], BodyKind::WaitedCalls),
            (ids[1], BodyKind::WaitedCalls),
            (ids[2], BodyKind::Lifetime),
        ])
    );
}

#[test]
fn an_event_handler_inside_a_component_is_lifetime_and_so_are_its_lambdas() {
    let (body, kinds) = kinds(
        "components/c.component.lr",
        FileKind::Component,
        ItemKind::Component,
        concat!(
            "component C() {\n",
            "  mut number count = 0\n",
            "  <button on:click=@{() => { count = [1].map((number x) => x)[0] }}>Go</button>\n",
            "}\n",
        ),
    );
    assert_eq!(kinds.root, BodyKind::Lifetime);
    assert_eq!(body.inner.len(), 2);
    assert_eq!(kinds.inner, all(&body, BodyKind::Lifetime));
}

#[test]
fn a_local_named_action_takes_no_task() {
    let (body, kinds) = kinds(
        "components/c.component.lr",
        FileKind::Component,
        ItemKind::Component,
        concat!(
            "component C((() => void) => void action) {\n",
            "  action(() => {})\n",
            "  <div />\n",
            "}\n",
        ),
    );
    assert!(body.exprs.iter().any(|(_, e)| matches!(e, Expr::Lambda(_))));
    assert_eq!(kinds.root, BodyKind::Lifetime);
    assert_eq!(kinds.inner, all(&body, BodyKind::Lifetime));
}

#[test]
fn a_server_functions_lambdas_and_nested_functions_are_waited_calls() {
    let (body, kinds) = kinds(
        "lib/s.server.lr",
        FileKind::Server,
        ItemKind::Function,
        concat!(
            "function number s(List<number> xs) {\n",
            "  function number twice(number x) { return x * 2 }\n",
            "  return xs.map((number x) => twice(x)).length\n",
            "}\n",
        ),
    );
    assert_eq!(kinds.root, BodyKind::WaitedCalls);
    assert_eq!(body.inner.len(), 2);
    assert_eq!(kinds.inner, all(&body, BodyKind::WaitedCalls));
}
