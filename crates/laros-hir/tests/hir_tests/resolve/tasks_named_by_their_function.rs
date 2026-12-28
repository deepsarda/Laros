//! "A task is the function an action or a form runs: the first argument of `action(…)` or
//! `formFor(…)`. It's a lambda written there, or the name of a function declared in the same body
//! or at a file's top level" (Language specification → Expressions → Calls, rule 7). Both are one
//! thing, so the function named there is one of the bodies "where calls are waited for" (rule 6),
//! and no other function of a component is.

use std::collections::BTreeMap;

use laros_diagnostics::messages::F006;
use laros_hir::{
    Body, BodyKind, BodyResolution, FileKind, InnerBodyOrigin, ItemKind, ResolveAnchor,
    compute_body_kinds,
};

use crate::resolve::{full, full_at, local, resolve_first_item, uses};
use crate::{RelatedLocal, RelatedLocalKind};
use BodyKind::{Lifetime, WaitedCalls};

/// What the components here use that isn't theirs.
const BELOW: &str = concat!(
    "record Draft { string title }\n",
    "function Result<void, JsError> save(Draft d) { return Ok() }\n",
    "function number later(number n) { return n }\n",
);

pub(super) fn component(src: &str) -> (Body, BodyResolution) {
    let src = format!("{src}{BELOW}");
    println!("{src}");
    resolve_first_item(
        "components/c.component.lr",
        FileKind::Component,
        &src,
        false,
    )
}

/// The kind of every inner body: a function's by its name, a lambda's by its parameters, like
/// `(s)`, and that of an `on:` handler with `on:` before them. No two of a body here are written
/// alike.
pub(super) fn kinds_of(item: ItemKind, file: FileKind, body: &Body, res: &BodyResolution) -> Kinds {
    let kinds = compute_body_kinds(item, file, body, res);
    let event_handlers = body.event_handler_bodies();
    let inner: BTreeMap<String, BodyKind> = body
        .inner
        .iter()
        .map(|(id, inner)| {
            let params = inner.params.iter();
            let params: Vec<&str> = params
                .map(|(param, _)| body.locals[*param].name.as_str())
                .collect();
            let written = match inner.origin {
                InnerBodyOrigin::NestedFunction { .. } => {
                    inner.name.as_ref().expect("a named function").to_string()
                }
                InnerBodyOrigin::Lambda if event_handlers.contains(&id) => {
                    format!("on: ({})", params.join(", "))
                }
                InnerBodyOrigin::Lambda => format!("({})", params.join(", ")),
            };
            (written, kinds.inner[&id])
        })
        .collect();
    assert_eq!(kinds.inner.len(), body.inner.len());
    assert_eq!(inner.len(), body.inner.len(), "two are written alike");
    (kinds.root, inner)
}

/// The kind of a declaration's own body, and of each one inside it.
pub(super) type Kinds = (BodyKind, BTreeMap<String, BodyKind>);

pub(super) fn kinds(root: BodyKind, inner: &[(&str, BodyKind)]) -> Kinds {
    let inner = inner.iter();
    let inner = inner.map(|(written, kind)| (String::from(*written), *kind));
    (root, inner.collect())
}

/// Asserts the kinds of the bodies in the component `src`, which has no error.
#[track_caller]
fn assert_kinds(src: &str, inner: &[(&str, BodyKind)]) {
    let (body, res) = component(src);
    assert_eq!(full(&res), []);
    let found = kinds_of(ItemKind::Component, FileKind::Component, &body, &res);
    assert_eq!(found, kinds(Lifetime, inner));
}

/// "A function declared inside one that isn't a task" has a lifetime, also one that a task calls.
#[test]
fn a_function_named_as_a_task_waits_for_its_calls_and_no_other_does() {
    for made in [
        "Action<void, void, JsError> made = action(send",
        "Action<void, void, JsError> made = action((send)",
        "Form<Draft, void, JsError> made = formFor(send",
    ] {
        let src = format!(
            concat!(
                "component C(string link) {{\n",
                "  function string whole() {{ return link }}\n",
                "  function Result<void, JsError> send() {{\n",
                "    function string twice() {{ return whole() + whole() }}\n",
                "    List<string> parts = [twice()].map((string part) => part)\n",
                "    dom.navigator.clipboard.writeText(parts[0])?\n",
                "    return Ok()\n",
                "  }}\n",
                "  {}, onDone: (string done) => log.info(done))\n",
                "  function void shown() {{ log.info(whole()) }}\n",
                "  <button on:click=@{{() => shown()}}>Send</button>\n",
                "}}\n",
            ),
            made
        );
        assert_kinds(
            &src,
            &[
                ("whole", Lifetime),
                ("send", WaitedCalls),
                ("twice", WaitedCalls),
                ("(part)", WaitedCalls),
                ("(done)", Lifetime),
                ("shown", Lifetime),
                ("on: ()", Lifetime),
            ],
        );
    }
}

/// Each of two actions has a task of its own.
#[test]
fn every_function_named_as_a_task_of_a_body_waits_for_its_calls() {
    assert_kinds(
        concat!(
            "component C() {\n",
            "  function Result<void, JsError> one() { return Ok() }\n",
            "  function Result<void, JsError> two() { return Ok() }\n",
            "  function Result<void, JsError> none() { return Ok() }\n",
            "  Action<void, void, JsError> a = action(one)\n",
            "  Form<Draft, void, JsError> b = formFor(two)\n",
            "  Action<Draft, void, JsError> c = action((Draft d) => save(d))\n",
            "  <button on:click=@{() => none()}>Go</button>\n",
            "}\n",
        ),
        &[
            ("one", WaitedCalls),
            ("two", WaitedCalls),
            ("none", Lifetime),
            ("(d)", WaitedCalls),
            ("on: ()", Lifetime),
        ],
    );
}

/// The function is a declaration of its own, whose body waits for its calls anyway: "every
/// top-level function of any other file, a component's or a page's file included" does. Nothing of
/// the component's becomes a task by it.
#[test]
fn a_function_of_the_files_top_level_named_as_a_task_changes_no_body_of_the_component() {
    for made in [
        "Action<Draft, void, JsError> made = action(save)",
        "Form<Draft, void, JsError> made = formFor(save)",
    ] {
        assert_kinds(
            &format!(
                concat!(
                    "component C() {{\n",
                    "  function void shown() {{ log.info(\"a\") }}\n",
                    "  {}\n",
                    "  <button on:click=@{{() => shown()}}>Go</button>\n",
                    "}}\n",
                ),
                made
            ),
            &[("shown", Lifetime), ("on: ()", Lifetime)],
        );
    }

    let src = concat!(
        "function Result<void, JsError> send(List<string> xs) {\n",
        "  function string twice(string x) { return x + x }\n",
        "  log.info(xs.map((string x) => twice(x)))\n",
        "  return Ok()\n",
        "}\n",
        "component C() { Action<List<string>, void, JsError> made = action(send) }\n",
    );
    let path = "components/c.component.lr";
    let (body, res) = resolve_first_item(path, FileKind::Component, src, false);
    assert_eq!(full(&res), []);
    assert_eq!(
        kinds_of(ItemKind::Function, FileKind::Component, &body, &res),
        kinds(WaitedCalls, &[("twice", WaitedCalls), ("(x)", WaitedCalls)])
    );
}

/// Only what the action or the form runs is a task: not what it's given beside that, nor what any
/// other call is.
#[test]
fn a_function_named_anywhere_else_keeps_the_lifetime_of_its_component() {
    for row in [
        "Action<Draft, void, JsError> a = action(save, onDone: other)",
        "Action<Draft, void, JsError> a = action(save, by: other)",
        "Form<Draft, void, JsError> a = formFor(save, start: other)",
        "Form<Draft, void, JsError> a = formFor(save, onDone: other)",
        // Not the first argument, though an option is passed by its name.
        "Action<Draft, void, JsError> a = action(save, other)",
        "Form<Draft, void, JsError> a = formFor(save, other)",
        "number a = later(other)",
        "List<number> a = [1].map(other)",
        "List<() => number> a = [other]",
    ] {
        assert_kinds(
            &format!(
                "component C() {{\n  function number other() {{ return 1 }}\n  {row}\n  <p>a</p>\n}}\n"
            ),
            &[("other", Lifetime)],
        );
    }
    // Here `action` is a prop, and what it does with the function is its own business.
    assert_kinds(
        concat!(
            "component C((() => void) => void action) {\n",
            "  function void other() { log.info(\"a\") }\n",
            "  action(other)\n",
            "  action((string given) => log.info(given))\n",
            "  <p>a</p>\n",
            "}\n",
        ),
        &[("other", Lifetime), ("(given)", Lifetime)],
    );
}

/// "A lambda has the kind of the body it's written in, unless it's a task itself, or a handler: a
/// lambda given to `on:`, a timer or `onDone:` has a lifetime wherever it's written" (rule 6). The
/// `by:` of an action is neither.
#[test]
fn a_lambda_given_to_on_done_has_a_lifetime_wherever_the_action_is_made() {
    const MADE: &str = concat!(
        "Action<string, void, JsError> made = action(\n",
        "    (string task) => Ok(),\n",
        "    by: (string by) => by,\n",
        "    onDone: (string done) => log.info([done].map((string inside) => inside)),\n",
        "  )",
    );
    let inner = |by| {
        vec![
            ("(task)", WaitedCalls),
            ("(by)", by),
            ("(done)", Lifetime),
            ("(inside)", Lifetime),
        ]
    };
    assert_kinds(
        &format!("component C() {{\n  {MADE}\n}}\n"),
        &inner(Lifetime),
    );
    // In a task of the component's own.
    let mut in_a_task = inner(WaitedCalls);
    in_a_task.push(("(outer)", WaitedCalls));
    assert_kinds(
        &format!(
            "component C() {{\n  Action<string, void, JsError> a = action((string outer) => {{\n  {MADE}\n  return Ok()\n  }})\n}}\n"
        ),
        &in_a_task,
    );

    for (path, file, item, src, root) in [
        (
            "lib/f.lr",
            FileKind::Ordinary,
            ItemKind::Function,
            format!("function void f() {{\n  {MADE}\n}}\n"),
            WaitedCalls,
        ),
        (
            "lib/f.test.lr",
            FileKind::Test,
            ItemKind::Test,
            format!("test \"a\" {{\n  {MADE}\n}}\n"),
            BodyKind::Test,
        ),
    ] {
        println!("{src}");
        let (body, res) = resolve_first_item(path, file, &src, false);
        assert_eq!(full(&res), []);
        assert_eq!(
            kinds_of(item, file, &body, &res),
            kinds(root, &inner(root)),
            "{src}"
        );
    }
}

/// It's a lambda that "has a lifetime wherever it's written". A function has a declaration of its own,
/// and the kind of the body that stands in.
#[test]
fn a_function_named_as_on_done_has_the_kind_of_the_body_its_declared_in() {
    for made in [
        "Action<Draft, void> made = action(save, onDone: told)",
        "Form<Draft, void> made = formFor(save, onDone: told)",
    ] {
        let inside = format!(
            " {{\n  function void told() {{ log.info([1].map((number n) => n)) }}\n  {made}\n}}\n"
        );
        for (path, file, item, head, root) in [
            (
                "lib/f.lr",
                FileKind::Ordinary,
                ItemKind::Function,
                "function void f()",
                WaitedCalls,
            ),
            (
                "lib/f.test.lr",
                FileKind::Test,
                ItemKind::Test,
                "test \"a\"",
                BodyKind::Test,
            ),
            (
                "c.component.lr",
                FileKind::Component,
                ItemKind::Component,
                "component C()",
                Lifetime,
            ),
        ] {
            let src = format!("{head}{inside}{BELOW}");
            println!("{src}");
            let (body, res) = resolve_first_item(path, file, &src, false);
            assert_eq!(full(&res), []);
            assert_eq!(
                kinds_of(item, file, &body, &res),
                kinds(root, &[("told", root), ("(n)", root)]),
                "{src}"
            );
        }
    }
}

/// A form has no `by:`, and its `onDone:` and its change are the same kinds of function.
#[test]
fn what_a_form_is_given_has_the_same_kinds() {
    let src = concat!(
        "function void f(Async<List<string>> todos) {\n",
        "  Form<string, void, JsError> made = formFor(\n",
        "    (string task) => Ok(),\n",
        "    start: () => { title: \"\" },\n",
        "    onDone: (string done) => log.info(done),\n",
        "  )\n",
        "    .optimistic(todos, (string one) => Optimistic.create(one))\n",
        "    .optimistic(todos, (string two) => Optimistic.create(two))\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("lib/f.lr", FileKind::Ordinary, src, false);
    assert_eq!(full(&res), []);
    assert_eq!(
        kinds_of(ItemKind::Function, FileKind::Ordinary, &body, &res),
        kinds(
            WaitedCalls,
            &[
                ("(task)", WaitedCalls),
                ("()", WaitedCalls),
                ("(done)", Lifetime),
                ("(one)", WaitedCalls),
                ("(two)", WaitedCalls),
            ]
        )
    );
}

/// "A parameter with no default … may be passed by position, or by name", and "named arguments
/// follow, … in any order" (rules 1 and 2). So the task is what the parameter `f` is given,
/// wherever that stands.
#[test]
fn a_task_passed_by_name_is_the_task_and_what_stands_before_it_is_not() {
    for made in [
        "Action<void, void, JsError> made = action(f: send)",
        "Action<void, void, JsError> made = action(label: \"A\", f: send)",
        "Form<Draft, void, JsError> made = formFor(f: send)",
    ] {
        assert_kinds(
            &format!(
                "component C() {{\n  function Result<void, JsError> send() {{ return Ok() }}\n  {made}\n}}\n"
            ),
            &[("send", WaitedCalls)],
        );
    }
    assert_kinds(
        concat!(
            "component C() {\n",
            "  Action<void, void, JsError> made = action(\n",
            "    onDone: (string done) => log.info(done),\n",
            "    f: (string task) => Ok(),\n",
            "  )\n",
            "}\n",
        ),
        &[("(done)", Lifetime), ("(task)", WaitedCalls)],
    );
}

/// "A name is still visible only from its declaration on" (The body, rule 3), a task's too. What
/// the action runs is as plain as if the function stood above it, so it's a task all the same.
#[test]
fn a_task_named_above_its_function_is_not_declared_yet_and_still_a_task() {
    let (body, res) = component(concat!(
        "component C() {\n",
        "  Action<void, number> a = action(send)\n",
        "  number below = 1\n",
        "  function number send() { return below }\n",
        "}\n",
    ));
    let send = local(&body, "send");
    assert_eq!(
        full(&res),
        [full_at(
            ResolveAnchor::Expr(uses(&body, "send")[0]),
            F006 {
                name: "send",
                line: format!("[C block local {}]", send.into_raw())
            },
            Some(RelatedLocal {
                local: send,
                kind: RelatedLocalKind::DeclaredBelow,
            })
        )]
    );
    assert_eq!(
        kinds_of(ItemKind::Component, FileKind::Component, &body, &res),
        kinds(Lifetime, &[("send", WaitedCalls)])
    );
}
