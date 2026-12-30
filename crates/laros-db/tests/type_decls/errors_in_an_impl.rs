//! The errors in an `impl` block: what it may be for, which interface it can name, and which functions it has.

use laros_diagnostics::messages::{T003, T004, T005, T006, T009};

use crate::{RenderedDiag, file_diags_rendered, make_db};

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
        vec![RenderedDiag::expected(
            T004 {
                interface: "Labeled",
                r#type: "Item",
                first: "3",
            },
            "lib/a.lr",
            src,
            "impl Labeled for Item {\n  function string label() { return self.name }\n}",
            1,
        ),]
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
fn impl_on_generic_record_emits_t005_generic_without_t009_cascade() {
    let src = concat!(
        "interface Labeled { function string label() }\n",
        "record Item<T> { string name; T value }\n",
        "impl Item {\n",
        "  function string title() { return self.name }\n",
        "}\n",
        "impl Labeled for Item {}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    assert_eq!(
        crate::file_diags_rendered(&db, "lib/a.lr"),
        vec![
            crate::RenderedDiag::expected(
                laros_diagnostics::messages::T005::Generic { name: "Item" },
                "lib/a.lr",
                src,
                "impl Item {\n  function string title() { return self.name }\n}",
                0,
            ),
            crate::RenderedDiag::expected(
                laros_diagnostics::messages::T005::Generic { name: "Item" },
                "lib/a.lr",
                src,
                "impl Labeled for Item {}",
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
