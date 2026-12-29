//! Unit tests for `laros_types::ty` (`Ty`, `TypeDefId`, `print_ty`, `print_ty_with`).

use laros_base::{FilePath, ItemKey, ItemKind, ItemName, Name};
use laros_hir::{CurrencyId, StdId, StdKind};
use laros_types::{
    CatchId, InferVar, PkgTypeId, Prim, Ty, TypeDefId, TypeParamId, print_ty, print_ty_with,
};

fn std_id(name: &str) -> StdId {
    StdId::of(name, StdKind::Type)
        .or_else(|| StdId::of(name, StdKind::Api))
        .unwrap_or_else(|| panic!("missing StdId `{name}`"))
}

fn user_item_def(name: &str) -> TypeDefId {
    TypeDefId::Item(ItemKey {
        file: FilePath::new("lib/a.lr").expect("valid path"),
        container: None,
        kind: ItemKind::Record,
        name: ItemName::Ident(Name::new(name)),
        nth: 0,
    })
}

#[test]
fn print_ty_formats_every_variant_deterministically() {
    let list_id = std_id("List");
    let map_id = std_id("Map");
    let user_def = user_item_def("User");
    let usd = CurrencyId::of("Usd").expect("Usd currency");

    let cases: Vec<(Ty, &str)> = vec![
        (Ty::STRING, "string"),
        (Ty::NUMBER, "number"),
        (Ty::BOOLEAN, "boolean"),
        (Ty::Void, "void"),
        (Ty::Never, "never"),
        (Ty::Unknown, "Unknown"),
        (Ty::JsValue, "JsValue"),
        (Ty::SelfTy, "Self"),
        (Ty::Param(TypeParamId(0)), "#1"),
        (Ty::Param(TypeParamId(1)), "#2"),
        (Ty::Param(TypeParamId(2)), "#3"),
        (Ty::Var(InferVar(0)), "?0"),
        (Ty::Var(InferVar(42)), "?42"),
        (
            Ty::Package(PkgTypeId {
                package: "chart.js".into(),
                name: "Chart".into(),
            }),
            "chart.js.Chart",
        ),
        (
            Ty::Package(PkgTypeId {
                package: "".into(),
                name: "Router".into(),
            }),
            "Router",
        ),
        (Ty::CatchErr(CatchId(7)), "CatchErr#7"),
        (Ty::nullable(Ty::STRING), "string?"),
        (
            Ty::nullable(Ty::func([Ty::NUMBER, Ty::STRING], Ty::BOOLEAN)),
            "((number, string) => boolean)?",
        ),
        (Ty::adt(user_def, []), "User"),
        (Ty::adt(TypeDefId::Currency(usd), []), "Usd"),
        (Ty::std_adt(list_id, [Ty::STRING]), "List<string>"),
        (
            Ty::std_adt(
                map_id,
                [Ty::Param(TypeParamId(0)), Ty::Param(TypeParamId(1))],
            ),
            "Map<#1, #2>",
        ),
        (Ty::func([Ty::NUMBER], Ty::Void), "(number) => void"),
        (
            Ty::func([], Ty::std_adt(list_id, [Ty::NUMBER])),
            "() => List<number>",
        ),
        (Ty::pii(Ty::STRING), "Pii<string>"),
        (Ty::nullable(Ty::pii(Ty::STRING)), "Pii<string>?"),
        (Ty::owned(Ty::NUMBER), "Owned<number>"),
    ];

    let rendered: Vec<(&str, Box<str>)> = cases
        .iter()
        .map(|(ty, expected)| (*expected, print_ty(ty)))
        .collect();
    for (expected, actual) in rendered {
        assert_eq!(actual.as_ref(), expected);
    }

    // Named type parameter rendering via `print_ty_with`.
    let generic_fn = Ty::func(
        [
            Ty::std_adt(list_id, [Ty::Param(TypeParamId(0))]),
            Ty::Param(TypeParamId(1)),
        ],
        Ty::nullable(Ty::Param(TypeParamId(0))),
    );
    let named = print_ty_with(&generic_fn, |id| match id.0 {
        0 => "T".into(),
        1 => "U".into(),
        n => format!("P{n}").into_boxed_str(),
    });
    assert_eq!(named.as_ref(), "(List<T>, U) => T?");
    assert_eq!(print_ty(&generic_fn).as_ref(), "(List<#1>, #2) => #1?");
}

#[test]
fn nullable_pii_and_owned_constructors_flatten_and_preserve_sentinels() {
    // T?? flattens to T?.
    let once = Ty::nullable(Ty::STRING);
    let twice = Ty::nullable(once.clone());
    assert_eq!(twice, once);
    assert_eq!(print_ty(&twice).as_ref(), "string?");

    // Unknown? == Unknown; Never? == Nullable(Never) (`never?`), distinct from Never.
    assert_eq!(Ty::nullable(Ty::Unknown), Ty::Unknown);
    let nullable_never = Ty::nullable(Ty::Never);
    assert_ne!(nullable_never, Ty::Never);
    assert_eq!(print_ty(&nullable_never).as_ref(), "never?");
    assert_eq!(Ty::nullable(nullable_never.clone()), nullable_never);

    // Pii<Unknown> == Unknown, Owned<Unknown> == Unknown.
    assert_eq!(Ty::pii(Ty::Unknown), Ty::Unknown);
    assert_eq!(Ty::owned(Ty::Unknown), Ty::Unknown);

    // Non-Unknown types are wrapped properly.
    assert_eq!(print_ty(&Ty::pii(Ty::BOOLEAN)).as_ref(), "Pii<boolean>");
    assert_eq!(print_ty(&Ty::owned(Ty::STRING)).as_ref(), "Owned<string>");

    // Prim::as_str.
    assert_eq!(Prim::String.as_str(), "string");
    assert_eq!(Prim::Number.as_str(), "number");
    assert_eq!(Prim::Boolean.as_str(), "boolean");
}

#[test]
fn subst_params_replaces_deeply_and_flattens_nested_nullable() {
    let list_id = std_id("List");
    let map_id = std_id("Map");

    let template = Ty::func(
        [
            Ty::nullable(Ty::Param(TypeParamId(0))),
            Ty::std_adt(
                map_id,
                [
                    Ty::Param(TypeParamId(1)),
                    Ty::pii(Ty::owned(Ty::std_adt(list_id, [Ty::Param(TypeParamId(0))]))),
                ],
            ),
        ],
        Ty::Param(TypeParamId(2)), // out of bounds -> preserved
    );

    // Substituting Param(0) = string? into Nullable(Param(0)) must flatten to string?.
    let substituted = template.subst_params(&[Ty::nullable(Ty::STRING), Ty::NUMBER]);
    assert_eq!(
        print_ty(&substituted).as_ref(),
        "(string?, Map<number, Pii<Owned<List<string?>>>>) => #3"
    );

    // Substituting Param(0) = never into Nullable(Param(0)) yields `never?` (Box<never> with `T?`).
    let box_nullable = Ty::nullable(Ty::Param(TypeParamId(0)));
    assert_eq!(
        print_ty(&box_nullable.subst_params(&[Ty::Never])).as_ref(),
        "never?"
    );

    // `subst_params` preserves `Ty::SelfTy`; `subst_self` replaces `Ty::SelfTy` deeply and
    // flattens nested `Nullable`.
    let self_method = Ty::func(
        [
            Ty::SelfTy,
            Ty::nullable(Ty::SelfTy),
            Ty::std_adt(list_id, [Ty::SelfTy]),
        ],
        Ty::pii(Ty::owned(Ty::SelfTy)),
    );
    assert_eq!(self_method.subst_params(&[Ty::STRING]), self_method);
    let replaced_plain = self_method.subst_self(&Ty::NUMBER);
    assert_eq!(
        print_ty(&replaced_plain).as_ref(),
        "(number, number?, List<number>) => Pii<Owned<number>>"
    );
    let replaced_nullable = self_method.subst_self(&Ty::nullable(Ty::STRING));
    assert_eq!(
        print_ty(&replaced_nullable).as_ref(),
        "(string?, string?, List<string?>) => Pii<Owned<string?>>"
    );

    // Empty args or parameter-free types are returned unchanged.
    assert_eq!(template.subst_params(&[]), template);
    let concrete = Ty::std_adt(list_id, [Ty::STRING]);
    assert_eq!(concrete.subst_params(&[Ty::NUMBER]), concrete);
}

#[test]
fn unknown_param_var_predicates_and_mismatch_suppression_check_all_depths() {
    let list_id = std_id("List");
    let map_id = std_id("Map");

    let deep_unknown = Ty::std_adt(
        map_id,
        [
            Ty::STRING,
            Ty::nullable(Ty::func([Ty::NUMBER], Ty::std_adt(list_id, [Ty::Unknown]))),
        ],
    );
    let clean = Ty::std_adt(list_id, [Ty::STRING]);
    let with_param = Ty::pii(Ty::std_adt(list_id, [Ty::Param(TypeParamId(0))]));
    let with_var = Ty::owned(Ty::func([Ty::Var(InferVar(1))], Ty::Void));

    assert!(Ty::Unknown.is_unknown());
    assert!(!deep_unknown.is_unknown());
    assert!(deep_unknown.contains_unknown());
    assert!(!clean.contains_unknown());
    assert!(deep_unknown.should_suppress_mismatch(&clean));
    assert!(clean.should_suppress_mismatch(&deep_unknown));
    assert!(!clean.should_suppress_mismatch(&Ty::NUMBER));

    assert!(with_param.contains_param());
    assert!(!clean.contains_param());
    assert!(!with_param.contains_var());

    assert!(with_var.contains_var());
    assert!(!clean.contains_var());
    assert!(!with_var.contains_param());
}

/// Puts a type inside another one.
type Around = fn(Ty) -> Ty;

/// Every place that a type has for another one, in the middle of the others where it isn't the only one.
const PLACES: [(&str, Around); 6] = [
    ("nullable", Ty::nullable),
    ("Pii", Ty::pii),
    ("Owned", Ty::owned),
    ("type argument", |ty| {
        Ty::std_adt(std_id("Async"), [Ty::STRING, ty, Ty::NUMBER])
    }),
    ("parameter", |ty| {
        Ty::func([Ty::STRING, ty, Ty::NUMBER], Ty::BOOLEAN)
    }),
    ("result", |ty| Ty::func([Ty::STRING], ty)),
];

/// Whether a type holds an `Unknown`, a type parameter, a variable of inference and a `Self`, in this order.
fn held(ty: &Ty) -> [bool; 4] {
    [
        ty.contains_unknown(),
        ty.contains_param(),
        ty.contains_var(),
        ty.contains_self(),
    ]
}

#[test]
fn a_type_holds_what_is_at_any_place_inside_it_until_something_else_takes_the_place() {
    const NOTHING: [bool; 4] = [false; 4];
    type Replace = fn(&Ty, &Ty) -> Ty;
    // `Unknown` is never replaced.
    let parts: [(Ty, [bool; 4], Option<Replace>); 4] = [
        (Ty::Unknown, [true, false, false, false], None),
        (
            Ty::Param(TypeParamId(0)),
            [false, true, false, false],
            Some(|ty, by| ty.subst_params(std::slice::from_ref(by))),
        ),
        (
            Ty::Var(InferVar(3)),
            [false, false, true, false],
            Some(|ty, by| ty.subst_vars(&|v| (v == InferVar(3)).then(|| by.clone()))),
        ),
        (
            Ty::SelfTy,
            [false, false, false, true],
            Some(Ty::subst_self),
        ),
    ];

    for (outer_place, outer) in PLACES {
        for (inner_place, inner) in PLACES {
            let around = |part: &Ty| outer(inner(part.clone()));
            let place = format!("{outer_place} of {inner_place}");
            assert_eq!(held(&around(&Ty::BOOLEAN)), NOTHING, "boolean, {place}");
            for (part, holds, replace) in &parts {
                let ty = around(part);
                assert_eq!(held(&ty), *holds, "{part:?}, {place}");
                let Some(replace) = replace else { continue };
                // By a type that holds nothing, and by each of the other parts.
                let plain = replace(&ty, &Ty::BOOLEAN);
                assert_eq!(plain, around(&Ty::BOOLEAN), "{part:?}, {place}");
                assert_eq!(held(&plain), NOTHING, "{part:?}, {place}");
                for (other, holds, _) in &parts {
                    let replaced = replace(&ty, other);
                    assert_eq!(replaced, around(other), "{part:?}, {place}");
                    assert_eq!(held(&replaced), *holds, "{other:?} for {part:?}, {place}");
                }
            }
        }
    }
}

#[test]
fn a_type_still_holds_the_parts_that_a_replacement_leaves() {
    let map = |key, value| Ty::std_adt(std_id("Map"), [key, value]);
    let ty = Ty::func(
        [
            map(Ty::Param(TypeParamId(0)), Ty::Param(TypeParamId(1))),
            Ty::owned(Ty::Var(InferVar(0))),
            Ty::pii(Ty::Var(InferVar(1))),
        ],
        Ty::nullable(Ty::SelfTy),
    );
    assert_eq!(held(&ty), [false, true, true, true]);

    // One of the two type parameters, then both.
    let ty = ty.subst_params(&[Ty::STRING]);
    assert_eq!(
        print_ty(&ty).as_ref(),
        "(Map<string, #2>, Owned<?0>, Pii<?1>) => Self?"
    );
    assert_eq!(held(&ty), [false, true, true, true]);
    let ty = ty.subst_params(&[Ty::STRING, Ty::NUMBER]);
    assert_eq!(held(&ty), [false, false, true, true]);

    // One of the two variables, then both.
    let ty = ty.subst_vars(&|var| (var == InferVar(1)).then_some(Ty::STRING));
    assert_eq!(held(&ty), [false, false, true, true]);
    let ty = ty.subst_vars(&|_| Some(Ty::NUMBER));
    assert_eq!(held(&ty), [false, false, false, true]);

    let ty = ty.subst_self(&Ty::BOOLEAN);
    assert_eq!(held(&ty), [false; 4]);
    assert_eq!(
        print_ty(&ty).as_ref(),
        "(Map<string, number>, Owned<number>, Pii<string>) => boolean?"
    );
}

#[test]
fn type_depth_matches_spec_nesting_counts() {
    let list_id = std_id("List");
    let user_def = user_item_def("User");

    assert_eq!(Ty::STRING.depth(), 0);
    assert_eq!(Ty::Void.depth(), 0);
    assert_eq!(Ty::Never.depth(), 0);
    assert_eq!(Ty::Unknown.depth(), 0);
    assert_eq!(Ty::SelfTy.depth(), 0);
    assert_eq!(Ty::Param(TypeParamId(0)).depth(), 0);
    assert_eq!(Ty::adt(user_def, []).depth(), 0);

    assert_eq!(Ty::nullable(Ty::STRING).depth(), 1);
    assert_eq!(Ty::std_adt(list_id, [Ty::STRING]).depth(), 1);
    assert_eq!(
        Ty::std_adt(list_id, [Ty::std_adt(list_id, [Ty::STRING])]).depth(),
        2
    );
    assert_eq!(
        Ty::func(
            [Ty::NUMBER, Ty::std_adt(list_id, [Ty::STRING])],
            Ty::BOOLEAN
        )
        .depth(),
        2
    );
}

#[test]
fn type_def_id_accessors_work_for_item_std_and_currency() {
    let item_def = user_item_def("Invoice");
    let list_id = std_id("List");
    let std_def = TypeDefId::Std(list_id);
    let inr = CurrencyId::of("Inr").expect("Inr currency");
    let curr_def = TypeDefId::Currency(inr);

    assert_eq!(item_def.name(), "Invoice");
    assert!(item_def.as_item().is_some());
    assert!(!item_def.is_std(list_id));

    assert_eq!(std_def.name(), "List");
    assert!(std_def.as_item().is_none());
    assert!(std_def.is_std(list_id));

    assert_eq!(curr_def.name(), "Inr");
    assert!(curr_def.as_item().is_none());
    assert!(!curr_def.is_std(list_id));
}
