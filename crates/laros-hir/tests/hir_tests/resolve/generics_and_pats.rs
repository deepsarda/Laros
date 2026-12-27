//! Regression tests for generic nested function type parameters (`<T>`) and qualified
//! `Pat::Case` resolution (`F007`/`F008` on unresolved qualifiers vs `CaseWaiting` on unqualified).

use laros_base::{ArenaMap, Idx, Name};
use laros_diagnostics::messages::{F007, F034};
use laros_hir::{
    Body, BodyOwner, CallArg, ExprId, FileKind, MemberAttrArgs, Pat, Path, Resolution,
    ResolveAnchor, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::{lower_signature_alone, resolve_scope_among, resolve_signature_alone};
use crate::fp;
use crate::resolve::{full, full_at, resolve_first_item};
use crate::same_lines::assert_same_lines;

#[test]
fn generic_nested_function_binds_type_params_in_body_and_resolution() {
    let src = concat!(
        "function void outer() {\n",
        "  function T id<T>(T x) {\n",
        "    return x\n",
        "  }\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("lib/nested-generic.lr", FileKind::Ordinary, src, false);

    assert_eq!(body.diagnostics, vec![]);
    assert_eq!(body.inner.len(), 1);
    assert_eq!(
        body.inner[Idx::from_raw(0)].type_params,
        vec![Name::new("T")]
    );
    assert_same_lines!(
        body.dump(),
        concat!(
            "root: b1\n",
            "locals:\n",
            "  l0: Local { name: Name(\"id\"), origin: Function }\n",
            "  l1: Local { name: Name(\"x\"), origin: Param }\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0)], role: Value }\n",
            "  b1: Block { stmts: [Idx(1)], role: Unused }\n",
            "stmts:\n",
            "  s0: Return(Some(Idx(0)))\n",
            "  s1: Function(Idx(0))\n",
            "exprs:\n",
            "  e0: Path(Path { segments: [Name(\"x\")] })\n",
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"T\")] }, args: [] }\n",
            "  t1: Named { path: Path { segments: [Name(\"T\")] }, args: [] }\n",
            "inner:\n",
            "  in0: InnerBody { name: Some(Name(\"id\")), local: Some(Idx(0)), origin: NestedFunction { is_void: false }, type_params: [Name(\"T\")], params: [(Idx(1), Idx(1))], return_type: Some(Idx(0)), clauses: [], attr_args: [], param_defaults: [], block: Idx(0) }\n",
        )
    );

    assert_eq!(res.diagnostics, vec![], "got: {}", res.dump());
    assert_eq!(
        res.type_resolutions,
        ArenaMap::from_iter([
            (Idx::from_raw(0), Resolution::TypeParam(Name::new("T"))),
            (Idx::from_raw(1), Resolution::TypeParam(Name::new("T"))),
        ])
    );
    assert_eq!(
        res.expr_resolutions,
        ArenaMap::from_iter([(Idx::from_raw(0), Resolution::Local(Idx::from_raw(1)))])
    );
}

#[test]
fn a_case_pattern_behind_a_name_that_is_no_union_is_an_unknown_name() {
    let src = concat!(
        "function number classify(number x) {\n",
        "  return match (x) {\n",
        "    typo.Circle(r) => r\n",
        "    UnknownUnion.Circle(r) => r\n",
        "    Math.Circle(r) => r\n",
        "    Circle(r) => r\n",
        "    _ => 0\n",
        "  }\n",
        "}\n",
    );
    let (body, res) = resolve_first_item("lib/qual-pat.lr", FileKind::Ordinary, src, false);

    let pat_id_for = |segments: &[&str]| {
        let want = Path {
            segments: segments.iter().map(|&s| Name::new(s)).collect(),
        };
        body.pats
            .iter()
            .find(|(_, p)| matches!(p, Pat::Case { path, .. } if *path == want))
            .map(|(id, _)| id)
            .unwrap_or_else(|| panic!("case pattern {segments:?} not found"))
    };
    let p_typo = pat_id_for(&["typo", "Circle"]);
    let p_unknown_union = pat_id_for(&["UnknownUnion", "Circle"]);
    let p_math = pat_id_for(&["Math", "Circle"]);
    let p_unqualified = pat_id_for(&["Circle"]);

    assert_eq!(
        full(&res),
        [
            full_at(
                ResolveAnchor::Pat(p_typo),
                F034::UnknownInLowercase {
                    name: "typo",
                    right: "Typo"
                },
                None
            ),
            full_at(
                ResolveAnchor::Pat(p_unknown_union),
                F034::Unknown {
                    name: "UnknownUnion"
                },
                None
            ),
            // A union's name goes here, so `math` for `Math` would be wrong.
            full_at(
                ResolveAnchor::Pat(p_math),
                F034::Unknown { name: "Math" },
                None
            ),
        ]
    );

    assert_eq!(res.pat_resolutions.get(p_typo), Some(&Resolution::Unknown));
    assert_eq!(
        res.pat_resolutions.get(p_unknown_union),
        Some(&Resolution::Unknown)
    );
    assert_eq!(res.pat_resolutions.get(p_math), Some(&Resolution::Unknown));
    assert_eq!(
        res.pat_resolutions.get(p_unqualified),
        Some(&Resolution::CaseWaiting)
    );
}

/// The one argument of the one attribute on a tag's parameters.
fn first_argument(tag: &Body) -> ExprId {
    let [MemberAttrArgs { args, .. }] = &tag.signature_entries.param_attr_args[..] else {
        panic!("one attribute: {}", tag.dump());
    };
    let Some([CallArg { value, .. }]) = args.as_deref() else {
        panic!("one argument: {}", tag.dump());
    };
    *value
}

#[test]
fn a_tags_signature_body_lowers_and_resolves_its_parameters_attribute_arguments() {
    let path = fp("db/param-attrs.lr");
    let src = concat!(
        "number limit = 1\n",
        "tag Greet(@min(bogus) number count)\n",
        "tag Fine(@min(limit) number count)\n",
    );
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let (scope, scope_errors) = resolve_scope_among(
        &path,
        FileKind::Database,
        &tree,
        std::slice::from_ref(&path),
        |_| None,
    );
    assert_eq!(scope_errors, vec![]);

    let greet_item = &tree.items[1];
    let greet_decl = smap
        .item_ptr(&greet_item.key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (greet_sig, _) =
        lower_signature_alone(&BodyOwner::cast(greet_decl.clone()).expect("a declaration"));
    let bogus_expr = first_argument(&greet_sig);
    let greet_res =
        resolve_signature_alone(&greet_item.key, FileKind::Database, &greet_sig, &scope);
    assert_eq!(
        full(&greet_res),
        [full_at(
            ResolveAnchor::Expr(bogus_expr),
            F007::Unknown { name: "bogus" },
            None
        )],
        "got: {}",
        greet_res.dump()
    );

    let ok_item = &tree.items[2];
    let ok_decl = smap
        .item_ptr(&ok_item.key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (ok_sig, _) =
        lower_signature_alone(&BodyOwner::cast(ok_decl.clone()).expect("a declaration"));
    let limit_expr = first_argument(&ok_sig);
    let ok_res = resolve_signature_alone(&ok_item.key, FileKind::Database, &ok_sig, &scope);
    assert_eq!(ok_res.diagnostics, vec![], "got: {}", ok_res.dump());
    assert_eq!(
        ok_res.expr_resolutions,
        ArenaMap::from_iter([(limit_expr, Resolution::Item(tree.items[0].key.clone()))])
    );
}
