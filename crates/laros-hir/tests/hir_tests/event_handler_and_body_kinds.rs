//! Unified event-handler classification (`Body::event_handler_bodies`) across direct,
//! parenthesized, `if`-selected, `match`-selected (expression and block arms, `return`, tail
//! `if`), and nullish-coalescing (`??`) `on:` lambdas, verifying both `BodyKind::Lifetime`
//! classification and `F010` initializer-order exemption, non-`on:` exclusion, `Test` and nested
//! handler `BodyKind` rules, plus explicit `BodyKind::WaitedCalls` checks for constants, config,
//! setup, and `impl` methods.

use std::collections::BTreeSet;

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{
    BodyKind, BodyOwner, Expr, FileKind, ItemKind, ResolveAnchor, Stmt, compute_body_kinds,
    lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, resolve_body_alone, resolve_scope_among};
use crate::resolve::resolve_first_item;
use crate::{body_anchor, fp};

#[test]
fn direct_parenthesized_if_match_block_return_tail_if_and_nullish_on_lambdas_are_event_handlers() {
    let src = concat!(
        "component Controls(boolean ok, number mode, (() => void)? maybe) {\n",
        "  function number save() { return readLater() }\n",
        "  function number cancel() { return readLater() }\n",
        "  Markup direct = <button on:click=@{() => log.info(save())}>Direct</button>\n",
        "  Markup parens = <button on:click=@{(() => log.info(save()))}>Parens</button>\n",
        "  Markup branched = <button on:click=@{if (ok) { () => log.info(save()) } else { () => log.info(cancel()) }}>If</button>\n",
        "  Markup matched = <button on:click=@{match (mode) {\n",
        "    1 => () => log.info(save())\n",
        "    2 => { () => log.info(cancel()) }\n",
        "    3 => { if (ok) { () => log.info(save()) } else { () => log.info(cancel()) } }\n",
        "    _ => () => log.info(cancel())\n",
        "  }}>Match</button>\n",
        "  Markup fallback = <button on:click=@{maybe ?? (() => log.info(save()))}>Fallback</button>\n",
        "  number later = 1\n",
        "  function number readLater() { return later }\n",
        "}\n",
    );

    let (body, res) = resolve_first_item(
        "components/controls.component.lr",
        FileKind::Component,
        src,
        false,
    );
    assert_eq!(
        res.diagnostics,
        vec![],
        "event-handler lambdas must be exempt from F010: {}",
        res.dump()
    );

    // 3 nested functions (`save`, `cancel`, `readLater`) + 10 event-handler lambdas
    // (1 direct + 1 parens + 2 if + 5 match [1 expr, 1 block-return, 2 block-tail-if, 1 expr] + 1 nullish).
    assert_eq!(body.inner.len(), 13);
    let handlers = body.event_handler_bodies();
    let expected_handlers: BTreeSet<_> = body
        .inner
        .iter()
        .filter(|(_, inner)| inner.name.is_none())
        .map(|(id, _)| id)
        .collect();
    assert_eq!(handlers, expected_handlers);
    assert_eq!(handlers.len(), 10);

    let kinds = compute_body_kinds(ItemKind::Component, FileKind::Component, &body, &res);
    assert_eq!(kinds.root, BodyKind::Lifetime);
    assert_eq!(kinds.inner.len(), 13);
    for (id, kind) in &kinds.inner {
        assert_eq!(*kind, BodyKind::Lifetime, "inner body {id:?}");
    }
}

#[test]
fn non_on_attribute_lambda_is_not_classified_as_an_event_handler() {
    let src = concat!(
        "component Widget(() => void onClick) { <p>w</p> }\n",
        "component Host(void save()) {\n",
        "  <Widget onClick=@{() => save()} />\n",
        "  <button on:click=@{() => save()}>Go</button>\n",
        "}\n",
    );

    let path = fp("components/host.component.lr");
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let host_item = &tree.items[1];
    let decl = smap
        .item_ptr(&host_item.key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (body, _) = lower_body_alone(&BodyOwner::cast(decl).expect("Host component"));

    // Two lambdas total: index 0 is on `onClick` (plain attr), index 1 is on `on:click`.
    assert_eq!(body.inner.len(), 2);
    let handlers = body.event_handler_bodies();
    let all_ids: Vec<_> = body.inner.iter().map(|(id, _)| id).collect();
    assert!(!handlers.contains(&all_ids[0]));
    assert!(handlers.contains(&all_ids[1]));
    assert_eq!(handlers.len(), 1);
}

#[test]
fn event_handler_lambdas_inside_waited_calls_and_test_bodies_are_lifetime_including_nested_lambdas()
{
    // 1. Inside a `WaitedCalls` function: plain `.map` lambda inherits `WaitedCalls`, while all
    //    `on:click` handlers AND a nested `.map` lambda inside an `on:click` handler are `Lifetime`.
    let fn_src = concat!(
        "function Markup build(boolean ok, number mode, void save(), void cancel()) {\n",
        "  List<number> xs = [1].map((number n) => n + 1)\n",
        "  return <div>\n",
        "    <button on:click=@{() => log.info(xs.map((number inner) => inner + 1))}>Nested</button>\n",
        "    <button on:click=@{(() => save())}>Parens</button>\n",
        "    <button on:click=@{if (ok) { () => save() } else { () => cancel() }}>If</button>\n",
        "    <button on:click=@{match (mode) { 1 => () => save(); _ => () => cancel() }}>Match</button>\n",
        "  </div>\n",
        "}\n",
    );

    let (body, res) = resolve_first_item("lib/build.lr", FileKind::Ordinary, fn_src, false);
    assert_eq!(res.diagnostics, vec![], "{}", res.dump());

    let handlers = body.event_handler_bodies();
    // 1 top-level `.map(n)` + 6 `on:click` handlers + 1 nested `.map(inner)` inside first handler = 8.
    assert_eq!(body.inner.len(), 8);
    assert_eq!(handlers.len(), 6);

    let kinds = compute_body_kinds(ItemKind::Function, FileKind::Ordinary, &body, &res);
    assert_eq!(kinds.root, BodyKind::WaitedCalls);
    assert_eq!(kinds.inner.len(), 8);

    for (id, inner) in body.inner.iter() {
        let param_name = inner
            .params
            .first()
            .map(|(local, _)| body.locals[*local].name.as_str());
        let expected = match param_name {
            Some("n") => BodyKind::WaitedCalls,
            Some("inner") => BodyKind::Lifetime,
            _ => {
                assert!(handlers.contains(&id), "expected handler for {id:?}");
                BodyKind::Lifetime
            }
        };
        assert_eq!(kinds.inner[&id], expected, "inner body {id:?}");
    }

    // 2. Inside a `Test` body: root is `BodyKind::Test`, plain lambda is `BodyKind::Test`,
    //    while `on:click` handler is `BodyKind::Lifetime` (not `Test`).
    let test_src = concat!(
        "test \"event handler in test\" {\n",
        "  List<number> xs = [1].map((number plain) => plain)\n",
        "  Markup m = <button on:click=@{() => log.info(xs)}>Click</button>\n",
        "  assert m == m\n",
        "}\n",
    );
    let (test_body, test_res) =
        resolve_first_item("lib/ui.test.lr", FileKind::Test, test_src, false);
    assert_eq!(test_res.diagnostics, vec![], "{}", test_res.dump());
    let test_handlers = test_body.event_handler_bodies();
    assert_eq!(test_body.inner.len(), 2);
    assert_eq!(test_handlers.len(), 1);

    let test_kinds = compute_body_kinds(ItemKind::Test, FileKind::Test, &test_body, &test_res);
    assert_eq!(test_kinds.root, BodyKind::Test);
    for (id, _) in test_body.inner.iter() {
        let expected = if test_handlers.contains(&id) {
            BodyKind::Lifetime
        } else {
            BodyKind::Test
        };
        assert_eq!(test_kinds.inner[&id], expected, "test inner body {id:?}");
    }
}

#[test]
fn non_event_handler_initializer_call_emits_f010_at_exact_eager_call_not_at_event_handler() {
    let src = concat!(
        "component Controls() {\n",
        "  function number f() { return readLater() }\n",
        "  number eager = f()\n",
        "  Markup safe = <button on:click=@{() => log.info(f())}>Safe</button>\n",
        "  number later = 1\n",
        "  function number readLater() { return later }\n",
        "}\n",
    );

    let (body, res) = resolve_first_item(
        "components/controls.component.lr",
        FileKind::Component,
        src,
        false,
    );
    assert_eq!(body.event_handler_bodies().len(), 1);
    assert_eq!(res.diagnostics.len(), 1);
    assert_eq!(res.diagnostics[0].code(), Code::F010);

    // Find the exact callee expression of `number eager = f()` and confirm F010 anchors there.
    let eager_init_expr = body.blocks[body.root]
        .stmts
        .iter()
        .find_map(|&stmt_id| {
            if let Stmt::Value { local, init, .. } = &body.stmts[stmt_id]
                && body.locals[*local].name == Name::new("eager")
            {
                *init
            } else {
                None
            }
        })
        .expect("eager initializer expression");
    let Expr::Call { callee, .. } = body.exprs[eager_init_expr] else {
        panic!("expected call in eager initializer");
    };
    assert_eq!(
        body_anchor(&res.diagnostics[0]),
        ResolveAnchor::Expr(callee)
    );
}

#[test]
fn constants_config_setup_and_impl_methods_have_waited_calls_body_kind() {
    // 1. Top-level constant
    let (body, res) = resolve_first_item(
        "lib/consts.lr",
        FileKind::Ordinary,
        "number limit = 42\n",
        false,
    );
    assert_eq!(res.diagnostics, vec![]);
    let kinds = compute_body_kinds(ItemKind::Constant, FileKind::Ordinary, &body, &res);
    assert_eq!(kinds.root, BodyKind::WaitedCalls);
    assert!(kinds.inner.is_empty());

    // 2. Config file
    let (body, res) = resolve_first_item(
        "app.config.lr",
        FileKind::Config,
        "config {\n  navigation { keptPages: 3 }\n}\n",
        false,
    );
    assert_eq!(res.diagnostics, vec![]);
    let kinds = compute_body_kinds(ItemKind::Config, FileKind::Config, &body, &res);
    assert_eq!(kinds.root, BodyKind::WaitedCalls);
    assert!(kinds.inner.is_empty());

    // 3. Setup statement (top-level library setup in a component file)
    let (body, res) = resolve_first_item(
        "components/init.component.lr",
        FileKind::Component,
        "import { Chart } from \"chart.js\"\nChart.register()\n",
        false,
    );
    assert_eq!(res.diagnostics, vec![]);
    let kinds = compute_body_kinds(ItemKind::Setup, FileKind::Component, &body, &res);
    assert_eq!(kinds.root, BodyKind::WaitedCalls);
    assert!(kinds.inner.is_empty());

    // 4. Inherent and interface `impl` methods
    let path = fp("lib/money.lr");
    let src = concat!(
        "interface Printable { function string format(Self value) }\n",
        "record Money { number cents }\n",
        "impl Money {\n",
        "  function number whole() { return self.cents / 100 }\n",
        "}\n",
        "impl Printable for Money {\n",
        "  function string format(Money value) { return \"\" }\n",
        "}\n",
    );
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let (scope, scope_errors) = resolve_scope_among(
        &path,
        FileKind::Ordinary,
        &tree,
        std::slice::from_ref(&path),
        |_| None,
    );
    assert_eq!(scope_errors, vec![]);

    let impl_methods: Vec<_> = tree
        .items
        .iter()
        .filter(|item| item.kind() == ItemKind::Impl)
        .flat_map(|item| &item.inner)
        .collect();
    assert_eq!(impl_methods.len(), 2);

    for method in impl_methods {
        let decl = smap
            .item_ptr(&method.key)
            .expect("impl method ptr")
            .to_node(&parsed.syntax());
        let (method_body, _) = lower_body_alone(&BodyOwner::cast(decl).expect("method owner"));
        let method_res = resolve_body_alone(&method.key, FileKind::Ordinary, &method_body, &scope);
        assert_eq!(method_res.diagnostics, vec![]);
        let kinds = compute_body_kinds(
            method.key.kind,
            FileKind::Ordinary,
            &method_body,
            &method_res,
        );
        assert_eq!(kinds.root, BodyKind::WaitedCalls);
        assert!(kinds.inner.is_empty());
    }
}
