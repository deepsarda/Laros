//! Exhaustive tests for `resolve_body`, `resolve_signature_body`, and `compute_body_kinds`:
//! Basket scope rules, JS built-in replacements, signature defaults (`F009`), `everyFrame`,
//! `Self` in `interface`/`impl`, component elements, Scope rule 5 (direct/transitive/nested/mount),
//! and deep recursion safety (`laros_base::grow`).

use std::collections::BTreeMap;

use laros_base::{Idx, Name};
use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyKind, BodyResolution, FileKind, ItemKey, ItemKind, Resolution, ResolveAnchor, StdId,
    StdKind, compute_body_kinds, compute_file_exports, lower_body, lower_item_tree,
    lower_signature_body, resolve_body, resolve_file_scope, resolve_signature_body,
};
use laros_syntax::parse_file;

use crate::{fp, render_diag_fix, render_diag_message};

fn resolve_first_item(
    path_str: &str,
    file_kind: FileKind,
    src: &str,
    allow_syntax_errors: bool,
) -> (Body, BodyResolution) {
    let path = fp(path_str);
    let parsed = parse_file(src);
    if !allow_syntax_errors {
        assert_eq!(parsed.errors(), &[], "syntax errors in `{path_str}`");
    }
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let scope = resolve_file_scope(&path, file_kind, &tree, std::slice::from_ref(&path), |_| {
        None
    });
    let item = &tree.items[0];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) = lower_body(item.kind, &decl, !parsed.errors().is_empty());
    let res = resolve_body(item.kind, file_kind, &body, &scope);
    (body, res)
}

#[test]
fn scope_rules_worked_basket_forward_refs_redecl_js_builtins_and_defaults() {
    // 1. Design-doc `Basket` worked example (`docs/design.md:28722-28745`).
    let basket_src = concat!(
        "page Basket(List<string> lines) {\n",
        "  head { title: heading }\n",
        "  mut boolean open = false\n",
        "  string heading = \"Basket\"\n",
        "  <button on:click=@{() => toggle()}>Basket</button>\n",
        "  function void toggle() { open = !open; helper() }\n",
        "  function void helper() { open = false }\n",
        "}\n",
    );
    let (body, res) =
        resolve_first_item("routes/basket/page.lr", FileKind::Page, basket_src, false);

    assert_eq!(res.diagnostics.len(), 1, "got: {}", res.dump());
    let d0 = &res.diagnostics[0];
    assert_eq!(d0.code, Code::F006);
    assert_eq!(
        render_diag_message(d0.code, &d0.args),
        "`toggle` isn't declared yet"
    );
    assert_eq!(
        render_diag_fix(d0.code, &d0.args),
        "Move the declaration of `toggle` above this use."
    );
    let toggle_local = body
        .locals
        .iter()
        .find(|(_, l)| l.name == Name::new("toggle"))
        .map(|(id, _)| id)
        .expect("toggle local");
    assert_eq!(d0.related_local, Some(toggle_local));

    // 2. Shadowed std module (`format`), replaced JS built-in (`Math`, `setTimeout`),
    //    redeclaration (`F005`), unknown name (`F007` with suggestion), and `action` task (`WaitedCalls`).
    let fn_path = fp("lib/demo.lr");
    let fn_src = concat!(
        "component Demo(string title) {\n",
        "  string format = \"short\"\n",
        "  string title = \"dup\"\n",
        "  number m = Math.max(1, 2)\n",
        "  number u = titl\n",
        "  Action<void> act = action(() => setTimeout())\n",
        "  <p>@{format}</p>\n",
        "}\n",
    );
    let p2 = parse_file(fn_src);
    assert_eq!(p2.errors(), &[]);
    let (t2, sm2) = lower_item_tree(&fn_path, &p2.syntax());
    let sc2 = resolve_file_scope(
        &fn_path,
        FileKind::Ordinary,
        &t2,
        std::slice::from_ref(&fn_path),
        |_| None,
    );
    let it2 = &t2.items[0];
    let d2 = sm2.item_ptr(&it2.key).unwrap().to_node(&p2.syntax());
    let (b2, _) = lower_body(it2.kind, &d2, false);
    let r2 = resolve_body(it2.kind, FileKind::Ordinary, &b2, &sc2);

    let format_local = b2
        .locals
        .iter()
        .find(|(_, l)| l.name == Name::new("format"))
        .map(|(id, _)| id)
        .expect("format local");
    assert_eq!(
        r2.shadowed_std_modules,
        BTreeMap::from([(format_local, Name::new("format"))])
    );

    let rendered: Vec<(Code, String, String)> = r2
        .diagnostics
        .iter()
        .map(|d| {
            (
                d.code,
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
            )
        })
        .collect();
    assert_eq!(
        rendered,
        vec![
            (
                Code::F005,
                String::from("`title` is already declared in this scope"),
                String::from("Rename one of the declarations of `title`."),
            ),
            (
                Code::F008,
                String::from("`Math` is JavaScript's, and Laros replaces it with `math`"),
                String::from("Use `math` instead of `Math`."),
            ),
            (
                Code::F007,
                String::from("`titl` isn't declared"),
                String::from("Did you mean `title`?"),
            ),
            (
                Code::F008,
                String::from(
                    "`setTimeout` is JavaScript's, and Laros replaces it with `after(...) { ... }`"
                ),
                String::from("Use `after(...) { ... }` instead of `setTimeout`."),
            ),
        ]
    );

    let bk2 = compute_body_kinds(it2.kind, FileKind::Ordinary, &b2, &r2);
    assert_eq!(bk2.root, BodyKind::Lifetime);
    assert_eq!(
        bk2.inner,
        BTreeMap::from([(Idx::from_raw(0), BodyKind::WaitedCalls)])
    );

    // 3. Signature body defaults: Scope rules 6 & 7 (`F009`).
    let sig_src = concat!(
        "function string label(string first = last, string last = \"\") { return first }\n",
        "record Range { number from; number to = from + 1 }\n",
        "record BadSlot { number start = end - 1; number end }\n",
    );
    let p3 = parse_file(sig_src);
    assert_eq!(p3.errors(), &[]);
    let (t3, sm3) = lower_item_tree(&fn_path, &p3.syntax());
    let sc3 = resolve_file_scope(
        &fn_path,
        FileKind::Ordinary,
        &t3,
        std::slice::from_ref(&fn_path),
        |_| None,
    );

    let label_item = &t3.items[0];
    let label_decl = sm3.item_ptr(&label_item.key).unwrap().to_node(&p3.syntax());
    let (label_sig, _) = lower_signature_body(label_item.kind, &label_decl);
    let label_res = resolve_signature_body(label_item.kind, FileKind::Ordinary, &label_sig, &sc3);
    assert_eq!(label_res.diagnostics.len(), 1);
    assert_eq!(label_res.diagnostics[0].code, Code::F009);
    assert_eq!(
        render_diag_message(
            label_res.diagnostics[0].code,
            &label_res.diagnostics[0].args
        ),
        "default value can't read `last`, which is declared after it"
    );
    assert_eq!(
        label_res.diagnostics[0].related_local,
        Some(Idx::from_raw(1))
    );
    let ResolveAnchor::Expr(eid) = label_res.diagnostics[0].anchor else {
        panic!(
            "expected Expr anchor, got {:?}",
            label_res.diagnostics[0].anchor
        );
    };
    assert_eq!(
        label_res.expr_resolutions.get(&eid),
        Some(&Resolution::Local(Idx::from_raw(1)))
    );

    let range_item = &t3.items[1];
    let range_decl = sm3.item_ptr(&range_item.key).unwrap().to_node(&p3.syntax());
    let (range_sig, _) = lower_signature_body(range_item.kind, &range_decl);
    let range_res = resolve_signature_body(range_item.kind, FileKind::Ordinary, &range_sig, &sc3);
    assert_eq!(range_res.diagnostics, vec![]);

    let slot_item = &t3.items[2];
    let slot_decl = sm3.item_ptr(&slot_item.key).unwrap().to_node(&p3.syntax());
    let (slot_sig, _) = lower_signature_body(slot_item.kind, &slot_decl);
    let slot_res = resolve_signature_body(slot_item.kind, FileKind::Ordinary, &slot_sig, &sc3);
    assert_eq!(slot_res.diagnostics.len(), 1);
    assert_eq!(slot_res.diagnostics[0].code, Code::F009);
    assert_eq!(
        render_diag_message(slot_res.diagnostics[0].code, &slot_res.diagnostics[0].args),
        "default value can't read `end`, which is declared after it"
    );
    assert_eq!(
        slot_res.diagnostics[0].related_local,
        Some(Idx::from_raw(1))
    );
}

#[test]
fn every_frame_timer_binds_dt_parameter_cleanly() {
    let src = concat!(
        "component Spinner() {\n",
        "  mut number angle = 0\n",
        "  effect {\n",
        "    everyFrame(number dt) {\n",
        "      angle = dt + 1\n",
        "    }\n",
        "  }\n",
        "  <div />\n",
        "}\n",
    );
    let (body, res) = resolve_first_item(
        "components/spinner.component.lr",
        FileKind::Component,
        src,
        false,
    );

    assert_eq!(res.diagnostics, vec![], "got: {}", res.dump());
    let dt_local = body
        .locals
        .iter()
        .find(|(_, l)| l.name == Name::new("dt"))
        .map(|(id, _)| id)
        .expect("dt local");
    assert!(
        res.expr_resolutions
            .values()
            .any(|r| r == &Resolution::Local(dt_local)),
        "expected `dt` expression to resolve to Local(dt): {}",
        res.dump()
    );
}

#[test]
fn self_type_resolves_inside_interface_and_impl_methods() {
    let path = fp("lib/counter.lr");
    let src = concat!(
        "interface Combinable {\n",
        "  function Self combine(Self other)\n",
        "}\n",
        "record Counter { number n }\n",
        "impl Combinable for Counter {\n",
        "  function Self combine(Self other) {\n",
        "    Self result = Counter { n: self.n + other.n }\n",
        "    return result\n",
        "  }\n",
        "}\n",
    );
    let parsed = parse_file(src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let scope = resolve_file_scope(
        &path,
        FileKind::Ordinary,
        &tree,
        std::slice::from_ref(&path),
        |_| None,
    );

    // Interface method `combine(Self other)`
    let iface_method = &tree.items[0].inner[0];
    let iface_decl = smap
        .item_ptr(&iface_method.key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (iface_body, _) = lower_body(iface_method.kind, &iface_decl, false);
    let iface_res = resolve_body(iface_method.kind, FileKind::Ordinary, &iface_body, &scope);
    assert_eq!(iface_res.diagnostics, vec![], "got: {}", iface_res.dump());
    assert!(
        iface_res
            .type_resolutions
            .values()
            .any(|r| r == &Resolution::SelfType),
        "expected SelfType in interface method: {}",
        iface_res.dump()
    );

    // Impl method `combine(Self other)`
    let impl_method = &tree.items[2].inner[0];
    let impl_decl = smap
        .item_ptr(&impl_method.key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (impl_body, _) = lower_body(impl_method.kind, &impl_decl, false);
    let impl_res = resolve_body(impl_method.kind, FileKind::Ordinary, &impl_body, &scope);
    assert_eq!(impl_res.diagnostics, vec![], "got: {}", impl_res.dump());
    let self_type_count = impl_res
        .type_resolutions
        .values()
        .filter(|r| **r == Resolution::SelfType)
        .count();
    assert_eq!(
        self_type_count,
        2,
        "expected both `Self other` and `Self result` to resolve to SelfType: {}",
        impl_res.dump()
    );
}

#[test]
fn component_element_resolution_covers_imported_std_and_unknown_components() {
    let comp_path = fp("components/todo-item.component.lr");
    let comp_src = "component TodoItem() { <li /> }\n";
    let comp_parse = parse_file(comp_src);
    let (comp_tree, _) = lower_item_tree(&comp_path, &comp_parse.syntax());
    let comp_exp = compute_file_exports(FileKind::Component, &comp_tree);

    let page_path = fp("routes/page.lr");
    let page_src = concat!(
        "import { TodoItem } from \"~/components/todo-item.component\"\n",
        "page Home() {\n",
        "  <div>\n",
        "    <TodoItem />\n",
        "    <Image />\n",
        "    <UnknownComp />\n",
        "  </div>\n",
        "}\n",
    );
    let page_parse = parse_file(page_src);
    assert_eq!(page_parse.errors(), &[]);
    let (page_tree, smap) = lower_item_tree(&page_path, &page_parse.syntax());
    let scope = resolve_file_scope(
        &page_path,
        FileKind::Page,
        &page_tree,
        &[comp_path.clone(), page_path.clone()],
        |p| {
            if p == &comp_path {
                Some(&comp_exp)
            } else {
                None
            }
        },
    );
    assert_eq!(scope.diagnostics, vec![]);

    let item = &page_tree.items[0];
    let decl = smap
        .item_ptr(&item.key)
        .unwrap()
        .to_node(&page_parse.syntax());
    let (body, _) = lower_body(item.kind, &decl, false);
    let res = resolve_body(item.kind, FileKind::Page, &body, &scope);

    let el_id = |name: &str| {
        body.elements
            .iter()
            .find(|(_, el)| el.tag == Name::new(name))
            .map(|(id, _)| id)
            .unwrap_or_else(|| panic!("element `{name}`"))
    };
    let todo_el = el_id("TodoItem");
    let img_el = el_id("Image");
    let unk_el = el_id("UnknownComp");

    assert_eq!(
        res.element_resolutions,
        BTreeMap::from([
            (
                todo_el,
                Resolution::Item(ItemKey {
                    file: comp_path,
                    kind: ItemKind::Component,
                    name: Name::new("TodoItem"),
                    nth: 0,
                    container: None,
                }),
            ),
            (
                img_el,
                Resolution::Std(StdId {
                    name: "Image",
                    kind: StdKind::Component,
                }),
            ),
            (unk_el, Resolution::Unknown),
        ])
    );

    assert_eq!(res.diagnostics.len(), 1);
    assert_eq!(res.diagnostics[0].code, Code::F007);
    assert_eq!(res.diagnostics[0].anchor, ResolveAnchor::Element(unk_el));
    assert_eq!(
        render_diag_message(res.diagnostics[0].code, &res.diagnostics[0].args),
        "`UnknownComp` isn't declared"
    );
}

#[test]
fn scope_rule_5_checks_direct_transitive_nested_and_mount_and_allows_pure_calls() {
    let path = "components/order.component.lr";

    // 1a. Transitive (`f -> g -> later`), nested inside `"${f()}"`, and `mount` initializer
    //     where `g` is declared AFTER `later` (ONLY the 3 initializers trigger Scope rule 5 `F006`).
    let transitive_src = concat!(
        "component BadTransitive() {\n",
        "  function number f() { return g() }\n",
        "  number a = f()\n",
        "  string b = \"val=${f()}\"\n",
        "  mount number c = f()\n",
        "  number later = 42\n",
        "  function number g() { return later }\n",
        "  <p>@{a} @{b} @{c}</p>\n",
        "}\n",
    );
    let (body_tr, res_tr) = resolve_first_item(path, FileKind::Component, transitive_src, false);
    let later_local = body_tr
        .locals
        .iter()
        .find(|(_, l)| l.name == Name::new("later"))
        .map(|(id, _)| id)
        .expect("later local");
    let diag_summary: Vec<(Code, String, Option<_>)> = res_tr
        .diagnostics
        .iter()
        .map(|d| {
            (
                d.code,
                render_diag_message(d.code, &d.args),
                d.related_local,
            )
        })
        .collect();
    assert_eq!(
        diag_summary,
        vec![
            (
                Code::F006,
                String::from("`later` isn't declared yet"),
                Some(later_local)
            ),
            (
                Code::F006,
                String::from("`later` isn't declared yet"),
                Some(later_local)
            ),
            (
                Code::F006,
                String::from("`later` isn't declared yet"),
                Some(later_local)
            ),
        ]
    );

    // 1b. Direct read: `readDirect()` reads `later` (F006 inside `readDirect` AND via `a = readDirect()`).
    let direct_src = concat!(
        "component BadDirect() {\n",
        "  function number readDirect() { return later }\n",
        "  number a = readDirect()\n",
        "  number later = 42\n",
        "  <p>@{a}</p>\n",
        "}\n",
    );
    let (body_dir, res_dir) = resolve_first_item(path, FileKind::Component, direct_src, false);
    let dir_later = body_dir
        .locals
        .iter()
        .find(|(_, l)| l.name == Name::new("later"))
        .map(|(id, _)| id)
        .expect("later local");
    assert_eq!(
        res_dir
            .diagnostics
            .iter()
            .map(|d| (
                d.code,
                render_diag_message(d.code, &d.args),
                d.related_local
            ))
            .collect::<Vec<_>>(),
        vec![
            (
                Code::F006,
                String::from("`later` isn't declared yet"),
                Some(dir_later)
            ),
            (
                Code::F006,
                String::from("`later` isn't declared yet"),
                Some(dir_later)
            ),
        ]
    );

    // 2. No false positive when `f()` calls a later pure body function `g()` that reads no later value.
    let good_src = concat!(
        "component GoodOrder() {\n",
        "  number base = 10\n",
        "  function number f() { return g() }\n",
        "  number total = f()\n",
        "  function number g() { return base + 5 }\n",
        "  <p>@{total}</p>\n",
        "}\n",
    );
    let (_, res_good) = resolve_first_item(path, FileKind::Component, good_src, false);
    assert_eq!(res_good.diagnostics, vec![], "got: {}", res_good.dump());
}

#[test]
fn deeply_nested_expression_and_markup_lower_and_resolve_without_stack_overflow() {
    const DEPTH: usize = 1_000;

    let mut deep_expr = String::with_capacity(DEPTH * 2 + 100);
    deep_expr.push_str("function number deep(number x) {\n  return ");
    for _ in 0..DEPTH {
        deep_expr.push('(');
    }
    deep_expr.push('x');
    for _ in 0..DEPTH {
        deep_expr.push(')');
    }
    deep_expr.push_str("\n}\n");

    let mut deep_markup = String::with_capacity(DEPTH * 11 + 100);
    deep_markup.push_str("component DeepMarkup(string s) {\n  ");
    for _ in 0..DEPTH {
        deep_markup.push_str("<div>");
    }
    deep_markup.push_str("@{s}");
    for _ in 0..DEPTH {
        deep_markup.push_str("</div>");
    }
    deep_markup.push_str("\n}\n");

    laros_base::grow(8 * 1024 * 1024, || {
        // Parser caps extreme nesting with S019; HIR lowering & resolution must still finish without stack overflow.
        let (_, r_expr) =
            resolve_first_item("lib/deep-expr.lr", FileKind::Ordinary, &deep_expr, true);
        assert_eq!(r_expr.diagnostics, vec![]);

        let (b_markup, r_markup) = resolve_first_item(
            "components/deep.component.lr",
            FileKind::Component,
            &deep_markup,
            true,
        );
        assert!(!b_markup.elements.is_empty());
        assert!(!r_markup.expr_resolutions.is_empty() || !r_markup.diagnostics.is_empty());
    });
}
