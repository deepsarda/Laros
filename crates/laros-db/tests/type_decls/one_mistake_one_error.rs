//! An unknown name or broken syntax in a declaration has one error, and no second one from the checks of types.

use laros_diagnostics::messages::{F034, S065};

use crate::{RenderedDiag, file_diags_rendered, make_db, placed_codes};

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
        "  return \"@{prefix}@{x.label()}\"\n",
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
