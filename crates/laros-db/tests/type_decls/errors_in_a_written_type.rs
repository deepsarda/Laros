//! The errors in a type that's written in a declaration: the wrong number of type arguments, and a name that's no type.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{F034, T001, T002};

use crate::{RenderedDiag, file_diags_rendered, make_db};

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
                T002::AnythingElse {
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
                T002::AnythingElse {
                    name: "Badge",
                    kind: "a component",
                },
                "components/badge.component.lr",
                comp_src,
                "Badge",
                1,
            ),
            RenderedDiag::expected(
                T002::AnythingElse {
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
