//! Exhaustive resolution tests for `everyFrame` timer parameters, `Self` in an interface's and in
//! an `impl`'s functions, and component element resolution.

use laros_base::{ArenaMap, Idx, Name};
use laros_diagnostics::Code;
use laros_hir::{
    BodyOwner, Expr, FileKind, ItemKey, ItemKind, ItemName, Path, Resolution, ResolveAnchor, StdId,
    StdKind, compute_file_exports, lower_body, lower_item_tree, lower_signature_body, resolve_body,
    resolve_file_scope, resolve_signature_body,
};
use laros_syntax::parse_file;

use crate::resolve::{Full, full, resolve_first_item, resolve_first_signature};
use crate::{
    RelatedLocal, RelatedLocalKind, body_anchor, fp, related_local, render_diag_fix,
    render_diag_message,
};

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
    let angle_local = body
        .locals
        .iter()
        .find(|(_, l)| l.name == Name::new("angle"))
        .map(|(id, _)| id)
        .expect("angle local");
    let dt_local = body
        .locals
        .iter()
        .find(|(_, l)| l.name == Name::new("dt"))
        .map(|(id, _)| id)
        .expect("dt local");
    let angle_expr = body
        .exprs
        .iter()
        .find(|(_, e)| matches!(e, Expr::Path(p) if *p == Path::single(Name::new("angle"))))
        .map(|(id, _)| id)
        .expect("angle expr");
    let dt_expr = body
        .exprs
        .iter()
        .find(|(_, e)| matches!(e, Expr::Path(p) if *p == Path::single(Name::new("dt"))))
        .map(|(id, _)| id)
        .expect("dt expr");

    assert_eq!(
        res.expr_resolutions,
        ArenaMap::from_iter([
            (angle_expr, Resolution::Local(angle_local)),
            (dt_expr, Resolution::Local(dt_local)),
        ])
    );
    let number_std = Resolution::Std(StdId::of("number", StdKind::Type).unwrap());
    assert_eq!(
        res.type_resolutions,
        ArenaMap::from_iter([
            (Idx::from_raw(0), number_std.clone()),
            (Idx::from_raw(1), number_std),
        ])
    );
    assert_eq!(res.pat_resolutions, ArenaMap::default());
    assert_eq!(res.element_resolutions, ArenaMap::default());
}

/// `F037` at the body's type `ty`: "In an interface, `Self` means the type that implements it.
/// Anywhere else it's a compile error, in an `impl` too, which writes the type's own name"
/// (Types → Interfaces, rule 1).
fn self_outside_an_interface(ty: u32) -> Full {
    (
        Code::F037,
        ResolveAnchor::TypeRef(Idx::from_raw(ty)),
        String::from(
            "`Self` is written only inside an interface, where it means the type that implements it",
        ),
        String::from("Write the type's own name instead."),
        None,
    )
}

#[test]
fn self_is_a_type_in_an_interfaces_function_and_an_error_in_an_impls() {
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
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let (scope, _) = resolve_file_scope(
        &path,
        FileKind::Ordinary,
        &tree,
        std::slice::from_ref(&path),
        |_| None,
    );

    // Interface method `combine(Self other)`: its types are its signature body's.
    let iface_method = &tree.items[0].inner[0];
    let iface_decl = smap
        .item_ptr(&iface_method.key)
        .unwrap()
        .to_node(&parsed.syntax());
    let signature_of = |decl| {
        let owner = BodyOwner::cast(decl).expect("a declaration");
        lower_signature_body(&owner).0
    };
    let iface_sig = signature_of(iface_decl);
    let iface_res =
        resolve_signature_body(&iface_method.key, FileKind::Ordinary, &iface_sig, &scope);
    assert_eq!(iface_res.diagnostics, vec![], "got: {}", iface_res.dump());
    assert_eq!(iface_res.expr_resolutions, ArenaMap::default());
    assert_eq!(
        iface_res.type_resolutions,
        ArenaMap::from_iter([
            (Idx::from_raw(0), Resolution::SelfType),
            (Idx::from_raw(1), Resolution::SelfType),
        ])
    );

    // Impl method `combine(Self other)`: its signature body's types, then its block's.
    let impl_method = &tree.items[2].inner[0];
    let impl_decl = smap
        .item_ptr(&impl_method.key)
        .unwrap()
        .to_node(&parsed.syntax());
    let impl_sig = signature_of(impl_decl.clone());
    let impl_sig_res =
        resolve_signature_body(&impl_method.key, FileKind::Ordinary, &impl_sig, &scope);
    assert_eq!(
        full(&impl_sig_res),
        [self_outside_an_interface(0), self_outside_an_interface(1)]
    );
    assert_eq!(
        impl_sig_res.type_resolutions,
        ArenaMap::from_iter([
            (Idx::from_raw(0), Resolution::Unknown),
            (Idx::from_raw(1), Resolution::Unknown),
        ])
    );
    let (impl_body, _) = lower_body(&BodyOwner::cast(impl_decl.clone()).expect("a declaration"));
    let impl_res = resolve_body(&impl_method.key, FileKind::Ordinary, &impl_body, &scope);
    assert_eq!(full(&impl_res), [self_outside_an_interface(0)]);

    let counter_key = tree.items[1].key.clone();
    let other_local = impl_body
        .locals
        .iter()
        .find(|(_, l)| l.name == Name::new("other"))
        .map(|(id, _)| id)
        .expect("other local");
    let result_local = impl_body
        .locals
        .iter()
        .find(|(_, l)| l.name == Name::new("result"))
        .map(|(id, _)| id)
        .expect("result local");

    let other_expr = impl_body
        .exprs
        .iter()
        .find(|(_, e)| matches!(e, Expr::Path(p) if *p == Path::single(Name::new("other"))))
        .map(|(id, _)| id)
        .expect("other expr");
    let result_expr = impl_body
        .exprs
        .iter()
        .find(|(_, e)| matches!(e, Expr::Path(p) if *p == Path::single(Name::new("result"))))
        .map(|(id, _)| id)
        .expect("result expr");

    assert_eq!(
        impl_res.type_resolutions,
        ArenaMap::from_iter([
            (Idx::from_raw(0), Resolution::Unknown),
            (Idx::from_raw(1), Resolution::Item(counter_key)),
        ])
    );
    assert_eq!(
        impl_res.expr_resolutions,
        ArenaMap::from_iter([
            (other_expr, Resolution::Local(other_local)),
            (result_expr, Resolution::Local(result_local)),
        ])
    );
}

#[test]
fn component_element_resolution_covers_imported_std_and_unknown_components() {
    let comp_path = fp("components/todo-item.component.lr");
    let comp_src = "component TodoItem() { <li /> }\n";
    let comp_parse = parse_file(&comp_path, comp_src);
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
    let page_parse = parse_file(&page_path, page_src);
    assert_eq!(page_parse.errors(), &[]);
    let (page_tree, smap) = lower_item_tree(&page_path, &page_parse.syntax());
    let (scope, scope_errors) = resolve_file_scope(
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
    assert_eq!(scope_errors, vec![]);

    let item = &page_tree.items[0];
    let decl = smap
        .item_ptr(&item.key)
        .unwrap()
        .to_node(&page_parse.syntax());
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    let res = resolve_body(&item.key, FileKind::Page, &body, &scope);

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
        ArenaMap::from_iter([
            (
                todo_el,
                Resolution::Item(ItemKey {
                    file: comp_path,
                    kind: ItemKind::Component,
                    name: ItemName::Ident(Name::new("TodoItem")),
                    nth: 0,
                    container: None,
                }),
            ),
            (
                img_el,
                Resolution::Std(StdId::of("Image", StdKind::Component).unwrap()),
            ),
            (unk_el, Resolution::Unknown),
        ])
    );

    assert_eq!(
        full(&res),
        [(
            Code::F007,
            ResolveAnchor::Element(unk_el),
            String::from("`UnknownComp` isn't declared"),
            String::from("Check the spelling, or declare or import it."),
            None,
        )]
    );
}

/// The names table's built-in components resolve in markup: `<Boundary>`, `<Modal>`,
/// `<Window>` and `<Image>` (each a `component` row). Names the table doesn't give as a
/// component are unknown there, whatever they are elsewhere: `Form` is an `api` row and `Link` a
/// `type` row, and `<ErrorBoundary>`, `<Head>` and `<Slot>` are the names other frameworks use
/// (Laros's are `<Boundary>`, `head { }` and `<slot>`). A type position still finds `Link`.
#[test]
fn built_in_components_resolve_in_markup_and_other_frameworks_names_do_not() {
    let src = concat!(
        "component Nav(Link l) {\n",
        "  <div>\n",
        "    <Boundary><Modal>a</Modal><Window>b</Window><Image src=\"/a.png\" alt=\"a\" /></Boundary>\n",
        "    <Form>c</Form>\n",
        "    <ErrorBoundary>d</ErrorBoundary>\n",
        "    <Link href=\"/\">Home</Link>\n",
        "    <Head>e</Head>\n",
        "    <Slot>f</Slot>\n",
        "  </div>\n",
        "}\n",
    );
    let (body, res) = resolve_first_item(
        "components/nav.component.lr",
        FileKind::Component,
        src,
        false,
    );
    let el_id = |name: &str| {
        body.elements
            .iter()
            .find(|(_, el)| el.tag == Name::new(name))
            .map(|(id, _)| id)
            .unwrap_or_else(|| panic!("element `{name}`"))
    };
    let std_component =
        |name: &str| Resolution::Std(StdId::of(name, StdKind::Component).expect(name));
    let unknown = ["Form", "ErrorBoundary", "Link", "Head", "Slot"];
    let mut expected: Vec<_> = ["Boundary", "Modal", "Window", "Image"]
        .into_iter()
        .map(|name| (el_id(name), std_component(name)))
        .chain(
            unknown
                .into_iter()
                .map(|name| (el_id(name), Resolution::Unknown)),
        )
        .collect();
    expected.sort_by_key(|(id, _)| id.into_raw());
    assert_eq!(
        res.element_resolutions
            .iter()
            .map(|(id, r)| (id, r.clone()))
            .collect::<Vec<_>>(),
        expected
    );
    let (_, signature_res) =
        resolve_first_signature("components/nav.component.lr", FileKind::Component, src);
    assert_eq!(full(&signature_res), []);
    assert_eq!(
        signature_res.type_resolutions,
        ArenaMap::from_iter([(
            Idx::from_raw(0),
            Resolution::Std(StdId::of("Link", StdKind::Type).unwrap()),
        )])
    );
    let shown: Vec<_> = res
        .diagnostics
        .iter()
        .map(|d| {
            (
                d.code,
                body_anchor(d),
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
            )
        })
        .collect();
    let not_declared = |name: &str, near: &str| {
        (
            Code::F007,
            ResolveAnchor::Element(el_id(name)),
            format!("`{name}` isn't declared"),
            format!("Check the spelling, or declare or import it.{near}"),
        )
    };
    assert_eq!(
        shown,
        vec![
            not_declared("Form", ""),
            not_declared("ErrorBoundary", ""),
            not_declared("Link", ""),
            not_declared("Head", ""),
            not_declared("Slot", ""),
        ]
    );
}

/// A `<Boundary>`'s `@catch (err, ctx)` binds both names for its fallback, as Results →
/// Failures and error boundaries writes it: the match reads `err`, a handler calls
/// `ctx.retry()`, and an insertion reads `ctx.errorId` (members wait for type checking).
#[test]
fn a_boundary_catch_binds_its_error_and_context_for_the_fallback() {
    let src = concat!(
        "component Order() {\n",
        "  <Boundary>\n",
        "    <p>order</p>\n",
        "    @catch (err, ctx) {\n",
        "      match (err) {\n",
        "        GaveUp(g) => <p>Not saved. <button on:click=@{() => ctx.retry()}>Try again</button></p>\n",
        "        _ => <p>Something broke (ref: @{ctx.errorId}).</p>\n",
        "      }\n",
        "    }\n",
        "  </Boundary>\n",
        "}\n",
    );
    let (body, res) = resolve_first_item(
        "components/order.component.lr",
        FileKind::Component,
        src,
        false,
    );
    assert_eq!(res.diagnostics, vec![], "got: {}", res.dump());
    let local_of = |name: &str| {
        body.locals
            .iter()
            .find(|(_, l)| l.name == Name::new(name))
            .map(|(id, _)| id.into_raw())
            .unwrap_or_else(|| panic!("local `{name}`"))
    };
    let (err, ctx) = (local_of("err"), local_of("ctx"));
    assert_eq!(
        crate::resolve::named_resolutions(&body, &res),
        vec![
            (String::from("err"), format!("local err#{err}")),
            (String::from("ctx"), format!("local ctx#{ctx}")),
            (String::from("ctx"), format!("local ctx#{ctx}")),
        ]
    );
}

#[test]
fn or_pattern_bindings_allow_shared_names_and_diagnose_intra_arm_or_outer_duplicates() {
    // 1. Valid or-pattern: `Circle(r) | Square(r) => r` resolves with zero diagnostics.
    let valid_src = concat!(
        "function number size(number s) {\n",
        "  return match (s) {\n",
        "    Circle(r) | Square(r) => r\n",
        "  }\n",
        "}\n",
    );
    let (valid_body, valid_res) =
        resolve_first_item("lib/shapes.lr", FileKind::Ordinary, valid_src, false);
    assert_eq!(valid_res.diagnostics, vec![], "got: {}", valid_res.dump());
    let r_local = valid_body
        .locals
        .iter()
        .find(|(_, l)| l.name == Name::new("r"))
        .map(|(id, _)| id)
        .expect("r local");
    let r_expr = valid_body
        .exprs
        .iter()
        .find(|(_, e)| matches!(e, Expr::Path(p) if *p == Path::single(Name::new("r"))))
        .map(|(id, _)| id)
        .expect("r expr");
    assert_eq!(
        valid_res.expr_resolutions.get(r_expr),
        Some(&Resolution::Local(r_local))
    );

    // 2. Duplicate inside a single alternative (`Pair(x, x) => x`) -> exact `F005`.
    let dup_alt_src = concat!(
        "function number dupAlt(number p) {\n",
        "  return match (p) {\n",
        "    Pair(x, x) => x\n",
        "  }\n",
        "}\n",
    );
    let (dup_body, dup_res) =
        resolve_first_item("lib/dup-alt.lr", FileKind::Ordinary, dup_alt_src, false);
    let x_locals: Vec<_> = dup_body
        .locals
        .iter()
        .filter(|(_, l)| l.name == Name::new("x"))
        .map(|(id, _)| id)
        .collect();
    assert_eq!(x_locals.len(), 2);
    assert_eq!(
        crate::resolve::full(&dup_res),
        vec![(
            Code::F005,
            ResolveAnchor::Local(x_locals[1]),
            format!(
                "`x` is already declared: it's bound by a pattern at [dupAlt block local {}]",
                x_locals[0].into_raw()
            ),
            String::from("Give this one another name."),
            Some(RelatedLocal {
                local: x_locals[0],
                kind: RelatedLocalKind::FirstDeclared,
            }),
        )]
    );

    // 3. Shadowing an outer local inside an or-pattern (`number r = 0; Circle(r) | Square(r) => r`) -> exact `F005`.
    let shadow_src = concat!(
        "function number shadowOr(number s) {\n",
        "  number r = 0\n",
        "  return match (s) {\n",
        "    Circle(r) | Square(r) => r\n",
        "  }\n",
        "}\n",
    );
    let (sh_body, sh_res) =
        resolve_first_item("lib/shadow-or.lr", FileKind::Ordinary, shadow_src, false);
    let r_locals: Vec<_> = sh_body
        .locals
        .iter()
        .filter(|(_, l)| l.name == Name::new("r"))
        .map(|(id, _)| id)
        .collect();
    assert_eq!(r_locals.len(), 3);
    let [outer_r, r1] = [r_locals[0], r_locals[1]];
    let outer_rel = Some(RelatedLocal {
        local: outer_r,
        kind: RelatedLocalKind::FirstDeclared,
    });
    // The alternatives bind one `r` between them, so taking the outer name is one mistake
    // and one error, at the first alternative's binding.
    assert_eq!(
        sh_res
            .diagnostics
            .iter()
            .map(|d| (
                d.code,
                body_anchor(d),
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
                related_local(d)
            ))
            .collect::<Vec<_>>(),
        vec![(
            Code::F005,
            ResolveAnchor::Local(r1),
            format!(
                "`r` is already declared: it's a value declared at [shadowOr block local {}]",
                outer_r.into_raw()
            ),
            String::from("Give this one another name."),
            outer_rel
        )]
    );
    let r_use = sh_body
        .exprs
        .iter()
        .find(|(_, e)| matches!(e, Expr::Path(p) if *p == Path::single(Name::new("r"))))
        .map(|(id, _)| id)
        .expect("r use");
    // A redeclared name doesn't take over: the first declaration stays the one uses see.
    assert_eq!(
        sh_res.expr_resolutions.get(r_use),
        Some(&Resolution::Local(outer_r))
    );
}
