//! Exact diagnostic assertions for `T001`–`T009` and zero-cascade suppression.

use laros_diagnostics::{
    Arg,
    messages::{F034, S065, T001, T002, T003, T004, T005, T006, T007, T009},
};

use crate::{RenderedDiag, file_diags_rendered, make_db, placed_codes};

#[test]
fn t001_generic_arity_mismatch_covers_takes_none_range_and_higher_kinded() {
    let src = concat!(
        "record Plain { string id }\n",
        "record Box<T> { T value }\n",
        "function void f(\n",
        "  Plain<string> a,\n",
        "  List d,\n",
        "  Map<string> e,\n",
        "  Box<string, number> g,\n",
        "  Async<string, number, boolean, string> h,\n",
        ") {}\n",
        "function void hk<T>(T<string> x) {}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![
            RenderedDiag::expected(
                T001::TakesNone {
                    name: "Plain",
                    count: Arg::Count(1),
                },
                "lib/a.lr",
                src,
                "Plain<string>",
                0,
            ),
            RenderedDiag::expected(
                T001::Range {
                    name: "List",
                    expected: "1 type",
                    found: Arg::Count(0),
                },
                "lib/a.lr",
                src,
                "List",
                0,
            ),
            RenderedDiag::expected(
                T001::Range {
                    name: "Map",
                    expected: "2 types",
                    found: Arg::Count(1),
                },
                "lib/a.lr",
                src,
                "Map<string>",
                0,
            ),
            RenderedDiag::expected(
                T001::Range {
                    name: "Box",
                    expected: "1 type",
                    found: Arg::Count(2),
                },
                "lib/a.lr",
                src,
                "Box<string, number>",
                0,
            ),
            RenderedDiag::expected(
                T001::Range {
                    name: "Async",
                    expected: "1 to 3 types",
                    found: Arg::Count(4),
                },
                "lib/a.lr",
                src,
                "Async<string, number, boolean, string>",
                0,
            ),
            RenderedDiag::expected(
                T001::HigherKinded { name: "T" },
                "lib/a.lr",
                src,
                "T<string>",
                0,
            ),
        ]
    );
}

#[test]
fn t002_namespace_function_used_as_type_and_refused_dotted_types_do_not_cascade() {
    let m_src = concat!(
        "record Box<T> { T value }\n",
        "function number twice(number n) { return n * 2 }\n",
    );
    let app_src = concat!(
        "import * as m from \"./m\"\n",
        "function void f(m.Box<string, number> a, m.twice b, m c) {}\n",
    );
    let db = make_db(&[("lib/m.lr", m_src), ("lib/app.lr", app_src)]);

    assert_eq!(
        file_diags_rendered(&db, "lib/app.lr"),
        vec![
            RenderedDiag::expected(
                F034::BehindAnImport {
                    name: "Box",
                    path: "./m",
                },
                "lib/app.lr",
                app_src,
                "m.Box",
                0,
            ),
            RenderedDiag::expected(
                F034::UnknownInLowercase {
                    name: "m",
                    right: "M",
                },
                "lib/app.lr",
                app_src,
                "m",
                7,
            ),
            RenderedDiag::expected(
                T002 {
                    name: "m.twice",
                    kind: "a function",
                },
                "lib/app.lr",
                app_src,
                "m.twice",
                0,
            ),
        ]
    );
}

#[test]
fn t002_non_type_used_as_type_covers_component_and_namespace_function() {
    let lib_src = "function number twice(number n) { return n * 2 }\n";
    let comp_src = concat!(
        "import * as lib from \"~/lib/lib\"\n",
        "component Badge() { <span>ok</span> }\n",
        "function void f(Badge a, lib.twice b) {}\n",
    );
    let db = make_db(&[
        ("lib/lib.lr", lib_src),
        ("components/badge.component.lr", comp_src),
    ]);

    assert_eq!(
        file_diags_rendered(&db, "components/badge.component.lr"),
        vec![
            RenderedDiag::expected(
                T002 {
                    name: "Badge",
                    kind: "a component",
                },
                "components/badge.component.lr",
                comp_src,
                "Badge",
                1,
            ),
            RenderedDiag::expected(
                T002 {
                    name: "lib.twice",
                    kind: "a function",
                },
                "components/badge.component.lr",
                comp_src,
                "lib.twice",
                0,
            ),
        ]
    );
}

#[test]
fn t003_invalid_constraint_and_impl_interface_covers_non_interface_live_and_type_param() {
    let src = concat!(
        "record User { string id }\n",
        "record Item { string id }\n",
        "function void f<T>(T x) where T is User {}\n",
        "function void g<T>(T x) where T is Live {}\n",
        "function void k<T>(T x) where T is T {}\n",
        "impl User for Item {}\n",
        "impl Live for Item {}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![
            RenderedDiag::expected(
                T003::NotAnInterface { name: "User" },
                "lib/a.lr",
                src,
                "User",
                1,
            ),
            RenderedDiag::expected(T003::LiveNotAConstraint {}, "lib/a.lr", src, "Live", 0),
            RenderedDiag::expected(T003::NotAnInterface { name: "T" }, "lib/a.lr", src, "T", 9),
            RenderedDiag::expected(
                T003::NotAnInterface { name: "User" },
                "lib/a.lr",
                src,
                "User",
                2,
            ),
            RenderedDiag::expected(T003::LiveNotAConstraint {}, "lib/a.lr", src, "Live", 1),
        ]
    );

    // External / package import used as an `impl` interface (`impl Chart for Todo {}`) emits
    // `T003::NotAnInterface`.
    let ns_src = concat!(
        "import { Chart } from \"chart.js\"\n",
        "record Todo { string id }\n",
        "impl Chart for Todo {}\n",
    );
    let db_ns = make_db(&[("lib/ns.lr", ns_src)]);
    assert_eq!(
        file_diags_rendered(&db_ns, "lib/ns.lr"),
        vec![RenderedDiag::expected(
            T003::NotAnInterface { name: "Chart" },
            "lib/ns.lr",
            ns_src,
            "Chart",
            1,
        )]
    );
}

#[test]
fn t004_duplicate_interface_impl_reports_complete_diagnostics_with_first_impl_line() {
    let src = concat!(
        "interface Labeled { function string label() }\n",
        "record Item { string name }\n",
        "impl Labeled for Item {\n",
        "  function string label() { return self.name }\n",
        "}\n",
        "impl Labeled for Item {\n",
        "  function string label() { return self.name }\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![
            RenderedDiag::expected(
                T006::Method {
                    r#type: "Item",
                    name: "label",
                    first: "4",
                },
                "lib/a.lr",
                src,
                "label",
                2,
            ),
            RenderedDiag::expected(
                T004 {
                    interface: "Labeled",
                    r#type: "Item",
                    first: "3",
                },
                "lib/a.lr",
                src,
                "impl Labeled for Item {\n  function string label() { return self.name }\n}",
                1,
            ),
        ]
    );
}

#[test]
fn t005_impl_for_non_type_and_non_user_targets_emits_t005_without_t009_cascade() {
    let src = concat!(
        "component Badge() { <span>ok</span> }\n",
        "interface Labeled { function string label() }\n",
        "impl Badge {}\n",
        "impl Labeled {}\n",
        "impl Comparable for Labeled {}\n",
        "impl Action {}\n",
        "impl Comparable for Action {}\n",
    );
    let db = make_db(&[("components/a.component.lr", src)]);

    assert_eq!(
        file_diags_rendered(&db, "components/a.component.lr"),
        vec![
            RenderedDiag::expected(
                T005::NotAType {
                    name: "Badge",
                    kind: "a component",
                },
                "components/a.component.lr",
                src,
                "impl Badge {}",
                0,
            ),
            RenderedDiag::expected(
                T005::NotAType {
                    name: "Labeled",
                    kind: "an interface",
                },
                "components/a.component.lr",
                src,
                "impl Labeled {}",
                0,
            ),
            RenderedDiag::expected(
                T005::NotAType {
                    name: "Labeled",
                    kind: "an interface",
                },
                "components/a.component.lr",
                src,
                "impl Comparable for Labeled {}",
                0,
            ),
            RenderedDiag::expected(
                T005::NotAType {
                    name: "Action",
                    kind: "a built-in function",
                },
                "components/a.component.lr",
                src,
                "impl Action {}",
                0,
            ),
            RenderedDiag::expected(
                T005::NotAType {
                    name: "Action",
                    kind: "a built-in function",
                },
                "components/a.component.lr",
                src,
                "impl Comparable for Action {}",
                0,
            ),
        ]
    );
}

#[test]
fn t006_method_name_collisions_cover_field_builtin_duplicate_and_source_order() {
    let src = concat!(
        "record User { string name }\n",
        "impl User {\n",
        "  function string name() { return self.name }\n",
        "  function User with() { return self }\n",
        "  function string greet() { return self.name }\n",
        "}\n",
        "impl User {\n",
        "  function string greet() { return self.name }\n",
        "}\n",
        "newtype Email(string)\n",
        "impl Email {\n",
        "  function string value() { return self.value }\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![
            RenderedDiag::expected(
                T006::Field {
                    r#type: "User",
                    name: "name",
                },
                "lib/a.lr",
                src,
                "name",
                1,
            ),
            RenderedDiag::expected(
                T006::BuiltIn {
                    r#type: "User",
                    name: "with",
                },
                "lib/a.lr",
                src,
                "with",
                0,
            ),
            RenderedDiag::expected(
                T006::Method {
                    r#type: "User",
                    name: "greet",
                    first: "5",
                },
                "lib/a.lr",
                src,
                "greet",
                1,
            ),
            RenderedDiag::expected(
                T006::BuiltIn {
                    r#type: "Email",
                    name: "value",
                },
                "lib/a.lr",
                src,
                "value",
                0,
            ),
        ]
    );

    // Source order: interface impl BEFORE inherent impl must point T006.method at the second
    // impl's method and cite the first impl's earlier line.
    let order_src = concat!(
        "record Score { number n }\n",
        "impl Comparable for Score {\n",
        "  function number compare(Score other) { return self.n - other.n }\n",
        "}\n",
        "impl Score {\n",
        "  function number compare(Score other) { return self.n - other.n }\n",
        "}\n",
    );
    let db_order = make_db(&[("lib/order.lr", order_src)]);
    assert_eq!(
        file_diags_rendered(&db_order, "lib/order.lr"),
        vec![RenderedDiag::expected(
            T006::Method {
                r#type: "Score",
                name: "compare",
                first: "3",
            },
            "lib/order.lr",
            order_src,
            "compare",
            1,
        )]
    );
}

#[test]
fn t007_default_param_before_required_is_error_on_functions_and_methods_but_allowed_on_components_and_pages()
 {
    let fn_src = concat!(
        "function number add(number a = 1, number b) { return a + b }\n",
        "record Box { number n }\n",
        "impl Box {\n",
        "  function number bump(number step = 1, number extra) { return self.n + step + extra }\n",
        "}\n",
    );
    let ui_src = concat!(
        "component Button(boolean disabled = false, string label, void onClick()) {\n",
        "  <button disabled=@{disabled} on:click=@{() => onClick()}>@{label}</button>\n",
        "}\n",
    );
    let page_src = concat!(
        "page Search(number page = 1, string query) {\n",
        "  <p>@{query}</p>\n",
        "}\n",
    );
    let db = make_db(&[
        ("lib/a.lr", fn_src),
        ("components/button.component.lr", ui_src),
        ("routes/search/page.lr", page_src),
    ]);

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![
            RenderedDiag::expected(
                T007 {
                    name: "a",
                    required: "b",
                },
                "lib/a.lr",
                fn_src,
                "number b",
                0,
            ),
            RenderedDiag::expected(
                T007 {
                    name: "step",
                    required: "extra",
                },
                "lib/a.lr",
                fn_src,
                "number extra",
                0,
            ),
        ]
    );
    assert_eq!(
        file_diags_rendered(&db, "components/button.component.lr"),
        vec![]
    );
    assert_eq!(file_diags_rendered(&db, "routes/search/page.lr"), vec![]);
}

#[test]
fn t009_missing_interface_method_covers_user_interface_and_comparable() {
    let src = concat!(
        "interface Labeled {\n",
        "  function string label()\n",
        "  function string shortLabel()\n",
        "}\n",
        "record Item { string name }\n",
        "impl Labeled for Item {\n",
        "  function string label() { return self.name }\n",
        "}\n",
        "impl Comparable for Item {}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![
            RenderedDiag::expected(
                T009::Missing {
                    interface: "Labeled",
                    r#type: "Item",
                    method: "shortLabel",
                },
                "lib/a.lr",
                src,
                "impl Labeled for Item {\n  function string label() { return self.name }\n}",
                0,
            ),
            RenderedDiag::expected(
                T009::Missing {
                    interface: "Comparable",
                    r#type: "Item",
                    method: "compare",
                },
                "lib/a.lr",
                src,
                "impl Comparable for Item {}",
                0,
            ),
        ]
    );
}

#[test]
fn unknown_types_and_broken_syntax_suppress_cascading_t_diagnostics() {
    // 1. Unknown type names emit exact F034 diagnostics in `file_diagnostics` (before
    //    `one_per_line`) and ZERO T001..T009 cascades.
    let unknown_src = concat!(
        "record Holder { MissingType field }\n",
        "function MissingType<string> f(MissingType x) { return x }\n",
        "function void g<T>(T x) where T is MissingIface {}\n",
        "impl MissingIface for Holder {}\n",
    );
    let db1 = make_db(&[("lib/a.lr", unknown_src)]);
    assert_eq!(
        file_diags_rendered(&db1, "lib/a.lr"),
        vec![
            RenderedDiag::expected(
                F034::Unknown {
                    name: "MissingType",
                },
                "lib/a.lr",
                unknown_src,
                "MissingType",
                0,
            ),
            RenderedDiag::expected(
                F034::Unknown {
                    name: "MissingType",
                },
                "lib/a.lr",
                unknown_src,
                "MissingType",
                1,
            ),
            RenderedDiag::expected(
                F034::Unknown {
                    name: "MissingType",
                },
                "lib/a.lr",
                unknown_src,
                "MissingType",
                2,
            ),
            RenderedDiag::expected(
                F034::Unknown {
                    name: "MissingIface",
                },
                "lib/a.lr",
                unknown_src,
                "MissingIface",
                0,
            ),
            RenderedDiag::expected(
                F034::Unknown {
                    name: "MissingIface",
                },
                "lib/a.lr",
                unknown_src,
                "MissingIface",
                1,
            ),
        ]
    );

    // 3. A valid program with an interface, an `impl` and a constraint has zero errors.
    let clean = concat!(
        "interface Labeled { function string label() }\n",
        "record Item { string name }\n",
        "impl Labeled for Item {\n",
        "  function string label() { return self.name }\n",
        "}\n",
        "function string show<T>(T x, string prefix = \"\") where T is Labeled {\n",
        "  return prefix + x.label()\n",
        "}\n",
    );
    let db3 = make_db(&[("lib/c.lr", clean)]);
    assert_eq!(placed_codes(&db3), vec![]);
}

#[test]
fn broken_empty_union_emits_exact_syntax_error_without_t008_cascade() {
    let broken_union = "union Broken =\n";
    let db = make_db(&[("lib/b.lr", broken_union)]);
    assert_eq!(
        file_diags_rendered(&db, "lib/b.lr"),
        vec![RenderedDiag::expected(
            S065::Value {
                sign: "=",
                what: "case",
            },
            "lib/b.lr",
            broken_union,
            "",
            14,
        )]
    );
}
