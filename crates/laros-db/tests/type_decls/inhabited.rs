//! Full-structure `inhabited` fixed-point and `T008` tests.

use laros_db::inhabited;
use laros_diagnostics::messages::T008;
use laros_types::InhabitedFn;

use crate::{RenderedDiag, file_diags_rendered, make_db, placed_codes, type_def_key_by_name};

#[test]
fn direct_and_mutual_recursive_records_newtypes_and_unions_are_uninhabited() {
    let src = concat!(
        "record Loop { Loop next }\n",
        "record A { B b }\n",
        "record B { A a }\n",
        "newtype SelfWrap(SelfWrap)\n",
        "union Infinite = Wrap(Infinite inner)\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    for name in ["Loop", "A", "B", "SelfWrap", "Infinite"] {
        assert_eq!(
            inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", name)),
            InhabitedFn::FALSE,
            "`{name}` must be uninhabited"
        );
    }

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![
            RenderedDiag::expected(T008::Record { name: "Loop" }, "lib/a.lr", src, "Loop", 0),
            RenderedDiag::expected(T008::Record { name: "A" }, "lib/a.lr", src, "A", 0),
            RenderedDiag::expected(T008::Record { name: "B" }, "lib/a.lr", src, "B", 1),
            RenderedDiag::expected(
                T008::Newtype { name: "SelfWrap" },
                "lib/a.lr",
                src,
                "SelfWrap",
                0,
            ),
            RenderedDiag::expected(
                T008::Union { name: "Infinite" },
                "lib/a.lr",
                src,
                "Infinite",
                0,
            ),
        ]
    );
}

#[test]
fn nullable_list_and_base_case_recursive_types_are_inhabited() {
    let src = concat!(
        "record Node { Node? next }\n",
        "record Tree { List<Tree> children }\n",
        "union Expr = Lit(number n) | Add(Expr a, Expr b)\n",
        "newtype SafeNode(SafeNode?)\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    for name in ["Node", "Tree", "Expr", "SafeNode"] {
        assert_eq!(
            inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", name)),
            InhabitedFn::always_true(),
            "`{name}` must be inhabited"
        );
    }
    assert_eq!(placed_codes(&db), vec![]);
}

#[test]
fn generic_recursive_record_box_foo_is_uninhabited() {
    let src = concat!(
        "record Box<T> { T value }\n",
        "record Foo { Box<Foo> b }\n",
        "record GoodFoo { Box<string> b }\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "Box")),
        InhabitedFn::param(0)
    );
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "Foo")),
        InhabitedFn::FALSE
    );
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "GoodFoo")),
        InhabitedFn::always_true()
    );

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![RenderedDiag::expected(
            T008::Record { name: "Foo" },
            "lib/a.lr",
            src,
            "Foo",
            0,
        )]
    );
}

#[test]
fn disjunctive_generic_union_distinguishes_uninhabited_from_inhabited_instantiations() {
    let src = concat!(
        "union Either<A, B> = Left(A a) | Right(B b)\n",
        "record Bad { Either<Bad, Bad> e }\n",
        "record Good { Either<Good, string> e }\n",
        "record BadResult { Result<BadResult, BadResult> r }\n",
        "record GoodResult { Result<GoodResult, string> r }\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "Either")),
        InhabitedFn::param(0).or(&InhabitedFn::param(1))
    );
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "Bad")),
        InhabitedFn::FALSE
    );
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "Good")),
        InhabitedFn::always_true()
    );
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "BadResult")),
        InhabitedFn::FALSE
    );
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "GoodResult")),
        InhabitedFn::always_true()
    );

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![
            RenderedDiag::expected(T008::Record { name: "Bad" }, "lib/a.lr", src, "Bad", 0),
            RenderedDiag::expected(
                T008::Record { name: "BadResult" },
                "lib/a.lr",
                src,
                "BadResult",
                0,
            ),
        ]
    );
}

#[test]
fn widening_guard_handles_more_than_16_type_params_without_panicking_or_hanging() {
    let src = concat!(
        "record Wide<T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12, T13, T14, T15, T16, T17> {\n",
        "  T1 a1; T2 a2; T3 a3; T4 a4; T5 a5; T6 a6; T7 a7; T8 a8;\n",
        "  T9 a9; T10 a10; T11 a11; T12 a12; T13 a13; T14 a14; T15 a15; T16 a16; T17 a17\n",
        "}\n",
        "record RecursiveWide {\n",
        "  Wide<RecursiveWide, RecursiveWide, RecursiveWide, RecursiveWide, RecursiveWide,\n",
        "       RecursiveWide, RecursiveWide, RecursiveWide, RecursiveWide, RecursiveWide,\n",
        "       RecursiveWide, RecursiveWide, RecursiveWide, RecursiveWide, RecursiveWide,\n",
        "       RecursiveWide, RecursiveWide> w\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    // Conservatively widens to `always_true()` when arity > 16.
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "Wide")),
        InhabitedFn::always_true()
    );
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "RecursiveWide")),
        InhabitedFn::always_true()
    );
    assert_eq!(placed_codes(&db), vec![]);
}

#[test]
fn conjunctive_subsumption_and_distributive_antichains_compute_exact_bitmasks() {
    let src = concat!(
        "record Pair<A, B> { A a; B b }\n",
        "record BadPair { Pair<BadPair, string> p }\n",
        "union Subsumed<A, B> = OnlyA(A a) | Both(A a, B b)\n",
        "union Either<A, B> = Left(A a) | Right(B b)\n",
        "record Dist<A, B, C> { Either<A, B> x; Either<A, C> y }\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "Pair")).masks(),
        &[0b11]
    );
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "BadPair")),
        InhabitedFn::FALSE
    );
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "Subsumed")).masks(),
        &[0b01]
    );
    assert_eq!(
        inhabited(&db, type_def_key_by_name(&db, "lib/a.lr", "Dist")).masks(),
        &[0b001, 0b110]
    );

    assert_eq!(
        file_diags_rendered(&db, "lib/a.lr"),
        vec![RenderedDiag::expected(
            T008::Record { name: "BadPair" },
            "lib/a.lr",
            src,
            "BadPair",
            0,
        )]
    );
}

#[test]
fn never_nullable_never_pii_owned_fn_field_and_union_type_case_inhabitation() {
    let uninhabited_src = concat!(
        "record HasNever { never x }\n",
        "record PiiLoop { Pii<PiiLoop> x }\n",
        "record OwnedLoop { Owned<OwnedLoop> x }\n",
        "union SelfTypeCase = type SelfTypeCase\n",
    );
    let db_bad = make_db(&[("lib/bad.lr", uninhabited_src)]);
    for name in ["HasNever", "PiiLoop", "OwnedLoop", "SelfTypeCase"] {
        assert_eq!(
            inhabited(&db_bad, type_def_key_by_name(&db_bad, "lib/bad.lr", name)),
            InhabitedFn::FALSE,
            "`{name}` must be uninhabited"
        );
    }
    assert_eq!(
        file_diags_rendered(&db_bad, "lib/bad.lr"),
        vec![
            RenderedDiag::expected(
                T008::Record { name: "HasNever" },
                "lib/bad.lr",
                uninhabited_src,
                "HasNever",
                0,
            ),
            RenderedDiag::expected(
                T008::Record { name: "PiiLoop" },
                "lib/bad.lr",
                uninhabited_src,
                "PiiLoop",
                0,
            ),
            RenderedDiag::expected(
                T008::Record { name: "OwnedLoop" },
                "lib/bad.lr",
                uninhabited_src,
                "OwnedLoop",
                0,
            ),
            RenderedDiag::expected(
                T008::Union {
                    name: "SelfTypeCase",
                },
                "lib/bad.lr",
                uninhabited_src,
                "SelfTypeCase",
                0,
            ),
        ]
    );

    // `never?` and function-typed fields `() => Loop` are inhabited (zero errors).
    let inhabited_src = concat!(
        "record NullableNever { never? x }\n",
        "record FnWrap { () => FnWrap cb }\n",
    );
    let db_ok = make_db(&[("lib/ok.lr", inhabited_src)]);
    assert_eq!(
        inhabited(
            &db_ok,
            type_def_key_by_name(&db_ok, "lib/ok.lr", "NullableNever")
        ),
        InhabitedFn::always_true()
    );
    assert_eq!(
        inhabited(&db_ok, type_def_key_by_name(&db_ok, "lib/ok.lr", "FnWrap")),
        InhabitedFn::always_true()
    );
    assert_eq!(placed_codes(&db_ok), vec![]);
}
