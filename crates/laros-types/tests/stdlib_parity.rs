//! Parity and completeness tests for `laros_types::StdLib`.
//!
//! Verifies 100% coverage of `StdKind::Type` entries in `laros_hir::StdId::all()`, arities and
//! default type arguments, Core-5 member tables, full `StdTyExpr::to_ty` materialization,
//! foreign-language aliases (`ForeignReplacement`), `optional_index_param` flags, and
//! `SpecialMember` markers.

use std::collections::BTreeSet;

use laros_hir::{StdId, StdKind};
use laros_types::{
    ForeignReplacement, MemberKind, Prim, SpecialMember, StdLib, StdTyExpr, Ty, TypeDefId,
    TypeParamId, print_ty,
};

#[test]
fn stdlib_covers_every_std_kind_type_entry_in_hir_table() {
    let lib = StdLib::get();
    let missing: Vec<&'static str> = StdId::all()
        .filter(|id| id.kind() == StdKind::Type)
        .filter(|&id| lib.lookup_type(id).is_none())
        .map(StdId::name)
        .collect();
    assert_eq!(
        missing,
        Vec::<&str>::new(),
        "every StdKind::Type entry in laros_hir::STD_TABLE must be registered in laros_types::StdLib"
    );

    // Structural invariants on every registered entry.
    for (id, entry) in lib.all_type_defs() {
        assert_eq!(id.name(), entry.name);
        assert!(
            entry.min_arity <= entry.max_arity,
            "{}: min_arity {} > max_arity {}",
            entry.name,
            entry.min_arity,
            entry.max_arity
        );
        assert_eq!(
            entry.type_params.len(),
            usize::from(entry.max_arity),
            "{}: type_params length must equal max_arity",
            entry.name
        );
        assert_eq!(
            entry.default_args.len(),
            usize::from(entry.max_arity - entry.min_arity),
            "{}: default_args length must equal max_arity - min_arity",
            entry.name
        );
        let by_name = lib
            .lookup_type_by_name(entry.name)
            .unwrap_or_else(|| panic!("lookup_type_by_name failed for `{}`", entry.name));
        assert_eq!(by_name.id, id);
        assert_eq!(by_name.entry, entry);
    }
}

#[test]
fn stdlib_generic_arities_defaults_interfaces_and_later_flags_match_spec() {
    let lib = StdLib::get();

    // Generic types with defaults.
    let async_def = lib.lookup_type_by_name("Async").expect("Async").entry;
    assert_eq!(async_def.type_params, &["T", "E", "S"]);
    assert_eq!((async_def.min_arity, async_def.max_arity), (1, 3));
    assert_eq!(async_def.default_args, &[StdTyExpr::Never, StdTyExpr::Void]);

    let stream_def = lib.lookup_type_by_name("Stream").expect("Stream").entry;
    assert_eq!(stream_def.type_params, &["C", "E"]);
    assert_eq!((stream_def.min_arity, stream_def.max_arity), (1, 2));
    assert_eq!(stream_def.default_args, &[StdTyExpr::Never]);

    for name in ["Action", "Form"] {
        let def = lib.lookup_type_by_name(name).expect(name).entry;
        assert_eq!(def.type_params, &["I", "T", "E"]);
        assert_eq!((def.min_arity, def.max_arity), (2, 3));
        assert_eq!(def.default_args, &[StdTyExpr::Never]);
    }

    // All fixed-arity generic stdlib types.
    for (name, expected_params) in [
        ("List", &["T"][..]),
        ("Map", &["K", "V"][..]),
        ("MapEntry", &["K", "V"][..]),
        ("Set", &["T"][..]),
        ("Money", &["C"][..]),
        ("Result", &["T", "E"][..]),
        ("RequestError", &["E"][..]),
        ("Pii", &["T"][..]),
        ("Owned", &["T"][..]),
        ("WorkerValue", &["T"][..]),
        ("Field", &["T"][..]),
        ("Draft", &["T"][..]),
        ("Component", &["P"][..]),
        ("Counter", &["L"][..]),
        ("Gauge", &["L", "V"][..]),
        ("Histogram", &["L", "V"][..]),
    ] {
        let def = lib.lookup_type_by_name(name).expect(name).entry;
        let arity = expected_params.len() as u8;
        assert_eq!(def.type_params, expected_params, "{name}");
        assert_eq!((def.min_arity, def.max_arity), (arity, arity), "{name}");
        assert_eq!(def.default_args, &[], "{name}");
    }

    // Built-in interfaces: Comparable is a constraint, Live<T> is NOT a constraint.
    let comparable = lib
        .lookup_type_by_name("Comparable")
        .expect("Comparable")
        .entry;
    assert!(comparable.is_interface);
    assert!(comparable.is_constraint);
    assert_eq!((comparable.min_arity, comparable.max_arity), (0, 0));

    let live = lib.lookup_type_by_name("Live").expect("Live").entry;
    assert!(live.is_interface);
    assert!(!live.is_constraint);
    assert_eq!((live.min_arity, live.max_arity), (1, 1));

    // Reserved `later` types.
    let later_names: BTreeSet<&str> = lib
        .all_type_defs()
        .filter(|(_, e)| e.is_later)
        .map(|(_, e)| e.name)
        .collect();
    assert_eq!(
        later_names,
        BTreeSet::from(["Breaker", "Component", "Locale"])
    );
}

#[test]
fn core_5_member_tables_are_complete_and_consistent() {
    let lib = StdLib::get();

    let member_summary = |owner: &str| -> Vec<(&'static str, MemberKind)> {
        lib.members_of(owner)
            .iter()
            .map(|m| (m.name, m.kind))
            .collect()
    };

    assert_eq!(
        member_summary("string"),
        vec![
            ("length", MemberKind::Property),
            ("isEmpty", MemberKind::Property),
            ("characters", MemberKind::Property),
            ("lines", MemberKind::Property),
            ("trim", MemberKind::Method),
            ("trimStart", MemberKind::Method),
            ("trimEnd", MemberKind::Method),
            ("toLowerCase", MemberKind::Method),
            ("toUpperCase", MemberKind::Method),
            ("startsWith", MemberKind::Method),
            ("endsWith", MemberKind::Method),
            ("includes", MemberKind::Method),
            ("indexOf", MemberKind::Method),
            ("lastIndexOf", MemberKind::Method),
            ("take", MemberKind::Method),
            ("takeLast", MemberKind::Method),
            ("skip", MemberKind::Method),
            ("skipLast", MemberKind::Method),
            ("split", MemberKind::Method),
            ("replaceAll", MemberKind::Method),
            ("replaceFirst", MemberKind::Method),
            ("find", MemberKind::Method),
            ("findAll", MemberKind::Method),
            ("padStart", MemberKind::Method),
            ("padEnd", MemberKind::Method),
            ("repeat", MemberKind::Method),
            ("normalize", MemberKind::Method),
            ("compare", MemberKind::Method),
            ("from", MemberKind::StaticFn),
        ]
    );

    assert_eq!(
        member_summary("number"),
        vec![
            ("parse", MemberKind::StaticFn),
            ("compare", MemberKind::Method),
        ]
    );

    assert_eq!(
        member_summary("List"),
        vec![
            ("length", MemberKind::Property),
            ("isEmpty", MemberKind::Property),
            ("first", MemberKind::Property),
            ("last", MemberKind::Property),
            ("appended", MemberKind::Method),
            ("append", MemberKind::MutatingMethod),
            ("appendedAll", MemberKind::Method),
            ("appendAll", MemberKind::MutatingMethod),
            ("prepended", MemberKind::Method),
            ("prepend", MemberKind::MutatingMethod),
            ("inserted", MemberKind::Method),
            ("insert", MemberKind::MutatingMethod),
            ("removedAt", MemberKind::Method),
            ("removeAt", MemberKind::MutatingMethod),
            ("removedWhere", MemberKind::Method),
            ("removeWhere", MemberKind::MutatingMethod),
            ("with", MemberKind::Method),
            ("moved", MemberKind::Method),
            ("move", MemberKind::MutatingMethod),
            ("sorted", MemberKind::Method),
            ("sort", MemberKind::MutatingMethod),
            ("sortedBy", MemberKind::Method),
            ("sortBy", MemberKind::MutatingMethod),
            ("sortedWith", MemberKind::Method),
            ("sortWith", MemberKind::MutatingMethod),
            ("reversed", MemberKind::Method),
            ("reverse", MemberKind::MutatingMethod),
            ("has", MemberKind::Method),
            ("indexOf", MemberKind::Method),
            ("find", MemberKind::Method),
            ("findLast", MemberKind::Method),
            ("indexWhere", MemberKind::Method),
            ("count", MemberKind::Method),
            ("any", MemberKind::Method),
            ("all", MemberKind::Method),
            ("filter", MemberKind::Method),
            ("map", MemberKind::Method),
            ("flatMap", MemberKind::Method),
            ("forEach", MemberKind::Method),
            ("reduce", MemberKind::Method),
            ("take", MemberKind::Method),
            ("takeLast", MemberKind::Method),
            ("skip", MemberKind::Method),
            ("skipLast", MemberKind::Method),
            ("distinct", MemberKind::Method),
            ("distinctBy", MemberKind::Method),
            ("chunked", MemberKind::Method),
            ("groupedBy", MemberKind::Method),
            ("indexedBy", MemberKind::Method),
            ("min", MemberKind::Method),
            ("max", MemberKind::Method),
            ("minBy", MemberKind::Method),
            ("maxBy", MemberKind::Method),
            ("sum", MemberKind::Method),
            ("sumIn", MemberKind::Method),
            ("join", MemberKind::Method),
            ("range", MemberKind::StaticFn),
        ]
    );

    assert_eq!(
        member_summary("Map"),
        vec![
            ("length", MemberKind::Property),
            ("isEmpty", MemberKind::Property),
            ("keys", MemberKind::Property),
            ("values", MemberKind::Property),
            ("entries", MemberKind::Property),
            ("with", MemberKind::Method),
            ("set", MemberKind::MutatingMethod),
            ("removed", MemberKind::Method),
            ("remove", MemberKind::MutatingMethod),
            ("updated", MemberKind::Method),
            ("update", MemberKind::MutatingMethod),
            ("get", MemberKind::Method),
            ("has", MemberKind::Method),
            ("filter", MemberKind::Method),
            ("mapValues", MemberKind::Method),
            ("forEach", MemberKind::Method),
            ("from", MemberKind::StaticFn),
        ]
    );

    assert_eq!(
        member_summary("Result"),
        vec![
            ("orBug", MemberKind::Method),
            ("orUnavailable", MemberKind::Method),
            ("map", MemberKind::Method),
            ("mapError", MemberKind::Method),
        ]
    );

    // Every mutating method on List and Map has a copy_twin that exists as a non-mutating Method.
    for owner in ["List", "Map"] {
        for m in lib.members_of(owner) {
            assert_eq!(lib.lookup_member(owner, m.name), Some(*m));
            if m.kind == MemberKind::MutatingMethod {
                let twin_name = m
                    .flags
                    .copy_twin
                    .unwrap_or_else(|| panic!("{owner}.{} is missing copy_twin", m.name));
                let twin = lib
                    .lookup_member(owner, twin_name)
                    .unwrap_or_else(|| panic!("{owner}.{twin_name} copy_twin not found"));
                assert_eq!(twin.kind, MemberKind::Method);
            }
        }
    }

    // Verify exact set of `optional_index_param: true` members on List.
    let index_param_methods: BTreeSet<&str> = lib
        .members_of("List")
        .iter()
        .filter(|m| m.flags.optional_index_param)
        .map(|m| m.name)
        .collect();
    assert_eq!(
        index_param_methods,
        BTreeSet::from([
            "all",
            "any",
            "count",
            "filter",
            "find",
            "forEach",
            "indexWhere",
            "map",
        ])
    );

    // Verify all_members count matches the sum of the 5 owners.
    let total_by_owner = ["string", "number", "List", "Map", "Result"]
        .iter()
        .map(|o| lib.members_of(o).len())
        .sum::<usize>();
    assert_eq!(lib.all_members().len(), total_by_owner);
}

#[test]
fn all_core_5_member_types_materialize_cleanly_with_valid_arities_and_no_unknown() {
    let lib = StdLib::get();

    let assert_valid_ty = |ty: &Ty, ctx: &str| {
        assert!(
            !ty.contains_unknown(),
            "{ctx} materialized to Unknown: {}",
            print_ty(ty)
        );
        fn check_adt_arities(lib: &StdLib, ty: &Ty, ctx: &str) {
            match ty {
                Ty::Adt(adt) => {
                    if let TypeDefId::Std(id) = adt.def {
                        let entry = lib
                            .lookup_type(id)
                            .unwrap_or_else(|| panic!("{ctx}: missing std type `{}`", id.name()));
                        let n = adt.args.len();
                        assert!(
                            n >= usize::from(entry.min_arity) && n <= usize::from(entry.max_arity),
                            "{ctx}: `{}` got {n} args, expected {}..={}",
                            id.name(),
                            entry.min_arity,
                            entry.max_arity
                        );
                    }
                    for arg in &adt.args {
                        check_adt_arities(lib, arg, ctx);
                    }
                }
                Ty::Nullable(inner) | Ty::Pii(inner) | Ty::Owned(inner) => {
                    check_adt_arities(lib, inner, ctx);
                }
                Ty::Fn(fn_ty) => {
                    for p in &fn_ty.params {
                        check_adt_arities(lib, p, ctx);
                    }
                    check_adt_arities(lib, &fn_ty.ret, ctx);
                }
                Ty::Prim(_)
                | Ty::Void
                | Ty::Never
                | Ty::Unknown
                | Ty::JsValue
                | Ty::SelfTy
                | Ty::Param(_)
                | Ty::Var(_)
                | Ty::Package(_)
                | Ty::CatchErr(_) => {}
            }
        }
        check_adt_arities(lib, ty, ctx);
    };

    for m in lib.all_members() {
        let owner_entry = lib
            .lookup_type_by_name(m.owner)
            .unwrap_or_else(|| panic!("owner `{}` not in StdLib", m.owner));
        let owner_arity = u32::from(owner_entry.entry.max_arity);
        let self_ty = Ty::adt(
            TypeDefId::Std(owner_entry.id),
            (0..owner_arity)
                .map(|i| Ty::Param(TypeParamId(i)))
                .collect::<Vec<_>>(),
        );

        let ret_ty = m.ret.to_ty(Some(&self_ty), 0, owner_arity);
        assert_valid_ty(&ret_ty, &format!("{}.{} return", m.owner, m.name));

        for p in m.params {
            let p_ty = p.ty.to_ty(Some(&self_ty), 0, owner_arity);
            assert_valid_ty(&p_ty, &format!("{}.{}(param {})", m.owner, m.name, p.name));
            if let Some(alt) = p.alt_ty {
                let alt_ty = alt.to_ty(Some(&self_ty), 0, owner_arity);
                assert_valid_ty(
                    &alt_ty,
                    &format!("{}.{}(alt param {})", m.owner, m.name, p.name),
                );
            }
        }
    }
}

#[test]
fn foreign_language_aliases_and_special_member_markers_resolve_accurately() {
    let lib = StdLib::get();

    let expected_aliases = [
        ("List", "push", ForeignReplacement::Member("append")),
        ("List", "concat", ForeignReplacement::Member("appended")),
        ("List", "slice", ForeignReplacement::Member("take")),
        ("List", "size", ForeignReplacement::Member("length")),
        ("List", "len", ForeignReplacement::Member("length")),
        ("List", "iter", ForeignReplacement::Member("map")),
        ("List", "collect", ForeignReplacement::Member("map")),
        (
            "List",
            "clone",
            ForeignReplacement::Guidance("values are immutable in Laros"),
        ),
        ("List", "some", ForeignReplacement::Member("any")),
        ("List", "every", ForeignReplacement::Member("all")),
        ("Map", "size", ForeignReplacement::Member("length")),
        ("Map", "len", ForeignReplacement::Member("length")),
        ("Map", "delete", ForeignReplacement::Member("remove")),
        ("Map", "fromEntries", ForeignReplacement::Member("from")),
        (
            "Map",
            "clone",
            ForeignReplacement::Guidance("values are immutable in Laros"),
        ),
        ("string", "upper", ForeignReplacement::Member("toUpperCase")),
        (
            "string",
            "toUpper",
            ForeignReplacement::Member("toUpperCase"),
        ),
        ("string", "substring", ForeignReplacement::Member("take")),
        ("string", "slice", ForeignReplacement::Member("take")),
        ("string", "size", ForeignReplacement::Member("length")),
        ("string", "len", ForeignReplacement::Member("length")),
        (
            "string",
            "toString",
            ForeignReplacement::Guidance("string interpolation `\"@{value}\"`"),
        ),
        (
            "number",
            "toString",
            ForeignReplacement::Guidance("string interpolation `\"@{value}\"`"),
        ),
        ("number", "parseInt", ForeignReplacement::Member("parse")),
        ("number", "parseFloat", ForeignReplacement::Member("parse")),
        ("Result", "unwrap", ForeignReplacement::Member("orBug")),
        ("Result", "expect", ForeignReplacement::Member("orBug")),
        (
            "Result",
            "clone",
            ForeignReplacement::Guidance("values are immutable in Laros"),
        ),
    ];

    for (owner, foreign, replacement) in expected_aliases {
        let alias = lib
            .lookup_foreign_alias(owner, foreign)
            .unwrap_or_else(|| panic!("missing foreign alias `{owner}.{foreign}`"));
        assert_eq!(alias.owner, owner);
        assert_eq!(alias.foreign, foreign);
        assert_eq!(alias.replacement, replacement);
        if let ForeignReplacement::Member(target) = replacement {
            assert!(
                lib.lookup_member(owner, target).is_some(),
                "alias `{owner}.{foreign}` targets missing member `{owner}.{target}`"
            );
        }
    }

    // `length` is a real property on string/List/Map and must NOT be shadowed as a foreign alias.
    for owner in ["string", "List", "Map"] {
        assert_eq!(
            lib.lookup_foreign_alias(owner, "length"),
            None,
            "`{owner}.length` must not be registered as a foreign alias"
        );
    }

    // Special-rule markers on List members.
    assert_eq!(
        lib.lookup_member("List", "sum").and_then(|m| m.special),
        Some(SpecialMember::ListSum)
    );
    assert_eq!(
        lib.lookup_member("List", "join").and_then(|m| m.special),
        Some(SpecialMember::ListJoin)
    );
    for comparable_method in [
        "sorted", "sort", "sortedBy", "sortBy", "min", "max", "minBy", "maxBy",
    ] {
        assert_eq!(
            lib.lookup_member("List", comparable_method)
                .and_then(|m| m.special),
            Some(SpecialMember::RequiresComparable),
            "List.{comparable_method}"
        );
    }
    assert!(
        lib.lookup_member("List", "filter")
            .unwrap()
            .flags
            .pure_callback
    );
}

#[test]
fn std_ty_expr_materializes_self_ty_owner_and_method_params_into_ty() {
    let lib = StdLib::get();
    let map_sig = lib.lookup_member("List", "map").expect("List.map");
    assert_eq!(map_sig.type_params, &["U"]);
    assert_eq!(map_sig.params.len(), 1);

    // Owner param T maps to `#1` (offset 0), method param U maps to `#2` (offset 1).
    let param_ty = map_sig.params[0].ty.to_ty(None, 0, 1);
    let ret_ty = map_sig.ret.to_ty(None, 0, 1);
    assert_eq!(print_ty(&param_ty).as_ref(), "(#1) => #2");
    assert_eq!(print_ty(&ret_ty).as_ref(), "List<#2>");

    // SelfTy substitutes `self_ty` when provided, and yields `Unknown` when `None`.
    assert_eq!(StdTyExpr::SelfTy.to_ty(None, 0, 0), Ty::Unknown);
    assert_eq!(StdTyExpr::SelfTy.to_ty(Some(&Ty::STRING), 0, 0), Ty::STRING);

    // Direct StdTyExpr variants.
    assert_eq!(StdTyExpr::Prim(Prim::String).to_ty(None, 0, 0), Ty::STRING);
    assert_eq!(StdTyExpr::Void.to_ty(None, 0, 0), Ty::Void);
    assert_eq!(StdTyExpr::Never.to_ty(None, 0, 0), Ty::Never);
    assert_eq!(
        StdTyExpr::OwnerParam(0).to_ty(None, 2, 5),
        Ty::Param(TypeParamId(2))
    );
    assert_eq!(
        StdTyExpr::MethodParam(1).to_ty(None, 2, 5),
        Ty::Param(TypeParamId(6))
    );
    let pii_str = StdTyExpr::Pii(&StdTyExpr::Prim(Prim::String)).to_ty(None, 0, 0);
    assert_eq!(pii_str, Ty::pii(Ty::STRING));
    let list_id = StdId::of("List", StdKind::Type).expect("List");
    assert_eq!(
        StdTyExpr::Adt {
            name: "List",
            args: &[StdTyExpr::Prim(Prim::Number)],
        }
        .to_ty(None, 0, 0),
        Ty::adt(TypeDefId::Std(list_id), [Ty::NUMBER])
    );
}
