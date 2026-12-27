//! Exhaustive tests for `resolve_body`, `resolve_signature_body`, and `compute_body_kinds`, and
//! the helpers the resolution tests share.

mod attribute_arguments;
mod body_function_scope;
mod body_kinds;
mod broken_where_clauses;
mod capitalized_names_that_wait;
mod cleanup_scope;
mod field_names;
mod furthest_value_behind_calls;
mod generics_and_pats;
mod initializer_call_order;
mod initializers_in_every_body;
mod initializers_that_call_a_constant;
mod is_targets;
mod items;
mod key_errors;
mod kinds_in_each_kind_of_declaration;
mod marked;
mod names_in_every_part_of_a_body;
mod names_of_body_functions;
mod names_that_resolve;
mod nearest_name_by_kind;
mod nested_function_defaults;
mod parameters_taken_apart;
mod project_members;
mod redeclared_names;
mod replaced_and_unknown_names;
mod self_outside_interfaces;
mod signature_scope;
mod signature_types;
mod statements_in_a_test;
mod stray_at_else;
mod tasks_named_by_their_function;
mod types_in_heads;
mod undefined_as_a_value;
mod values_that_read_themselves;
mod what_an_action_runs_later;
mod where_names;
mod whole_file;
mod worked_scope_examples;

use std::collections::BTreeMap;

use laros_base::{ArenaMap, Idx, Name};
use laros_diagnostics::{
    Arg, Code, Diagnostic, Message, NoteId,
    messages::{F005, F007, F034},
};
use laros_hir::{
    Body, BodyKind, BodyOwner, BodyResolution, Expr, ExprId, FileKind, ItemKind, LocalId, Path,
    Resolution, ResolveAnchor, TypeRef, compute_body_kinds, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::{
    lower_body_alone, lower_signature_alone, resolve_body_alone, resolve_scope_among,
    resolve_signature_alone,
};
use crate::{
    RelatedLocal, RelatedLocalKind, body_anchor, fp, quick_fix, related_local, render_diag_fix,
    render_diag_message, said,
};

pub(crate) fn resolve_first_item(
    path_str: &str,
    file_kind: FileKind,
    src: &str,
    allow_syntax_errors: bool,
) -> (Body, BodyResolution) {
    let path = fp(path_str);
    let parsed = parse_file(&path, src);
    if !allow_syntax_errors {
        assert_eq!(parsed.errors(), &[], "syntax errors in `{path_str}`");
    }
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let (scope, scope_errors) =
        resolve_scope_among(&path, file_kind, &tree, std::slice::from_ref(&path), |_| {
            None
        });
    assert_eq!(scope_errors, vec![], "scope errors in `{path_str}`");
    let item = &tree.items[0];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) = lower_body_alone(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    let res = resolve_body_alone(&item.key, file_kind, &body, &scope);
    (body, res)
}

/// The signature body of the first declaration of `src`, and its resolution: the types its
/// signature writes, its attribute arguments and its defaults (Compiler → 10. The front end →
/// Bodies, "What becomes a body").
pub(crate) fn resolve_first_signature(
    path_str: &str,
    file_kind: FileKind,
    src: &str,
) -> (Body, BodyResolution) {
    let path = fp(path_str);
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[], "syntax errors in `{path_str}`");
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let (scope, scope_errors) =
        resolve_scope_among(&path, file_kind, &tree, std::slice::from_ref(&path), |_| {
            None
        });
    assert_eq!(scope_errors, vec![], "scope errors in `{path_str}`");
    let item = &tree.items[0];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) = lower_signature_alone(&BodyOwner::cast(decl).expect("a declaration"));
    let res = resolve_signature_alone(&item.key, file_kind, &body, &scope);
    (body, res)
}

/// One resolution diagnostic as these tests read it: its code, the node it points at, its
/// message and help (places printed by [`crate::NamedPlaces`]), and the local whose place it
/// prints. Its quick fix stands behind the help, as [`fixed`] writes it.
pub(crate) type Full = (Code, ResolveAnchor, String, String, Option<RelatedLocal>);

/// An expected error that says `message`, as [`Full`].
pub(crate) fn full_at(
    at: ResolveAnchor,
    message: impl Into<Message>,
    related: Option<RelatedLocal>,
) -> Full {
    let (code, text, help) = said(message);
    (code, at, text, help, related)
}

/// `error` with the quick fix `edit`, written as [`quick_fix`] does.
pub(crate) fn fixed(mut error: Full, edit: &str) -> Full {
    error.3 = format!("{}\n[quick fix, {edit}]", error.3);
    error
}

/// `d` as [`Full`].
pub(crate) fn full_of(d: &Diagnostic) -> Full {
    let error = (
        d.code(),
        body_anchor(d),
        render_diag_message(&d.message),
        render_diag_fix(&d.message),
        related_local(d),
    );
    match quick_fix(d) {
        Some(edit) => fixed(error, &edit),
        None => error,
    }
}

/// Every diagnostic of `res`, in order, as [`Full`].
pub(crate) fn full(res: &BodyResolution) -> Vec<Full> {
    res.diagnostics.iter().map(full_of).collect()
}

/// The one local of `body` named `name`.
pub(crate) fn local(body: &Body, name: &str) -> LocalId {
    let found: Vec<LocalId> = body
        .locals
        .iter()
        .filter(|(_, l)| l.name == Name::new(name))
        .map(|(id, _)| id)
        .collect();
    match found.as_slice() {
        [one] => *one,
        other => panic!("expected one local `{name}`, found {other:?}"),
    }
}

/// Every expression resolution of `res`, in arena order, as the name written and what it
/// resolves to: `local open#1`, `item Line`, `std List`, or the resolution itself.
pub(crate) fn named_resolutions(body: &Body, res: &BodyResolution) -> Vec<(String, String)> {
    res.expr_resolutions
        .iter()
        .map(|(id, resolution)| {
            let written = if let Expr::Path(path) = &body.exprs[id] {
                path.segments
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(".")
            } else {
                format!("{:?}", body.exprs[id])
            };
            (written, resolution_text(body, resolution))
        })
        .collect()
}

/// Every named type `body` writes, in arena order, as written and as it resolves in `res`: like
/// [`named_resolutions`], for types.
pub(crate) fn type_names(body: &Body, res: &BodyResolution) -> Vec<(String, String)> {
    res.type_resolutions
        .iter()
        .map(|(id, r)| {
            let written = if let TypeRef::Named { path, .. } = &body.types[id] {
                path.segments
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(".")
            } else {
                format!("{:?}", body.types[id])
            };
            (written, resolution_text(body, r))
        })
        .collect()
}

/// A resolution as [`named_resolutions`] prints it.
pub(crate) fn resolution_text(body: &Body, resolution: &Resolution) -> String {
    match resolution {
        Resolution::Local(id) => format!("local {}#{}", body.locals[*id].name, id.into_raw()),
        Resolution::Item(key) => {
            if let laros_hir::ItemName::Ident(name) = &key.name {
                format!("item {name}")
            } else {
                format!("item {:?}", key.name)
            }
        }
        Resolution::Std(id) => format!("std {}", id.name()),
        Resolution::Currency(id) => format!("currency {}", id.name()),
        Resolution::TypeParam(_)
        | Resolution::SelfType
        | Resolution::External(_)
        | Resolution::CaseWaiting
        | Resolution::FieldWaiting
        | Resolution::Unknown => format!("{resolution:?}"),
    }
}

/// Every expression of `body` that is the bare name `name`, in arena order.
pub(crate) fn uses(body: &Body, name: &str) -> Vec<ExprId> {
    body.exprs
        .iter()
        .filter(|(_, e)| matches!(e, Expr::Path(p) if *p == Path::single(Name::new(name))))
        .map(|(id, _)| id)
        .collect()
}

#[test]
fn compute_body_kinds_propagates_waited_calls_top_down_and_only_for_first_action_arg() {
    let src = concat!(
        "component Runner(List<number> items) {\n",
        "  Action<void> act = action(() => {\n",
        "    function void helper() {\n",
        "      List<number> xs = items.map((number x) => x * 2)\n",
        "    }\n",
        "    helper()\n",
        "  })\n",
        "  <div />\n",
        "}\n",
    );
    let (body, res) = resolve_first_item(
        "components/runner.component.lr",
        FileKind::Component,
        src,
        false,
    );
    assert_eq!(res.diagnostics, vec![], "got: {}", res.dump());
    let kinds = compute_body_kinds(ItemKind::Component, FileKind::Component, &body, &res);
    assert_eq!(kinds.root, BodyKind::Lifetime);
    assert_eq!(
        kinds.inner,
        BTreeMap::from([
            (Idx::from_raw(0), BodyKind::WaitedCalls),
            (Idx::from_raw(1), BodyKind::WaitedCalls),
            (Idx::from_raw(2), BodyKind::WaitedCalls),
        ])
    );

    // Only `args.first()` of `action(...)` becomes `WaitedCalls`; a 2nd lambda argument stays `Lifetime`.
    let two_args_src = concat!(
        "component TwoArgs() {\n",
        "  Action<void> act = action(() => {}, () => {})\n",
        "  <div />\n",
        "}\n",
    );
    let (body2, res2) = resolve_first_item(
        "components/two-args.component.lr",
        FileKind::Component,
        two_args_src,
        false,
    );
    assert_eq!(res2.diagnostics, vec![], "got: {}", res2.dump());
    let kinds2 = compute_body_kinds(ItemKind::Component, FileKind::Component, &body2, &res2);
    assert_eq!(kinds2.root, BodyKind::Lifetime);
    assert_eq!(
        kinds2.inner,
        BTreeMap::from([
            (Idx::from_raw(0), BodyKind::WaitedCalls),
            (Idx::from_raw(1), BodyKind::Lifetime),
        ])
    );
}

#[test]
fn signature_body_resolves_record_fields_and_decl_vs_field_attribute_scopes() {
    let path = fp("db/items.lr");
    let src = concat!(
        "tag Todos\n",
        "@reads(Todos)\n",
        "function void list(number limit) {}\n",
        "record Bad {\n",
        "  Bogus a\n",
        "  number dup\n",
        "  number dup\n",
        "}\n",
        "record Checked {\n",
        "  number a\n",
        "  @check(a > 0)\n",
        "  number b\n",
        "}\n",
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

    // 1. Declaration attribute `@reads(Todos)` sees `file_scope` (+ params) -> 0 diagnostics.
    let fn_item = &tree.items[1];
    let fn_decl = smap
        .item_ptr(&fn_item.key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (fn_sig, _) =
        lower_signature_alone(&BodyOwner::cast(fn_decl.clone()).expect("a declaration"));
    let fn_sig_res = resolve_signature_alone(&fn_item.key, FileKind::Database, &fn_sig, &scope);
    assert_eq!(fn_sig_res.diagnostics, vec![], "got: {}", fn_sig_res.dump());
    assert_eq!(
        fn_sig_res.expr_resolutions,
        ArenaMap::from_iter([(
            Idx::from_raw(0),
            Resolution::Item(tree.items[0].key.clone()),
        )])
    );

    // 2. `record Bad { Bogus a; number dup; number dup }` -> `F034` on the type `Bogus`
    //    (Declarations → Scope, "no type named Ordr is declared or imported") and `F005` on the
    //    second `dup`, whose message says what the first one is, and its line.
    let bad_item = &tree.items[2];
    let bad_decl = smap
        .item_ptr(&bad_item.key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (bad_sig, _) =
        lower_signature_alone(&BodyOwner::cast(bad_decl.clone()).expect("a declaration"));
    let bad_sig_res = resolve_signature_alone(&bad_item.key, FileKind::Database, &bad_sig, &scope);
    assert_eq!(
        full(&bad_sig_res),
        vec![
            full_at(
                ResolveAnchor::TypeSegment {
                    ty: Idx::from_raw(0),
                    segment: 0,
                },
                F034::Unknown { name: "Bogus" },
                None
            ),
            full_at(
                ResolveAnchor::Local(Idx::from_raw(2)),
                F005::AnythingElse {
                    name: "dup",
                    first: NoteId::OnLine.with([
                        Arg::from(NoteId::TheField),
                        Arg::from("[Bad signature local 1]")
                    ])
                },
                Some(RelatedLocal {
                    local: Idx::from_raw(1),
                    kind: RelatedLocalKind::FirstDeclared,
                })
            ),
        ],
        "got: {}",
        bad_sig_res.dump()
    );

    // 3. Field attribute `@check(a > 0)` sees `file_scope` only (NOT sibling field `a`) -> `F007` on `a`.
    let checked_item = &tree.items[3];
    let checked_decl = smap
        .item_ptr(&checked_item.key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (checked_sig, _) =
        lower_signature_alone(&BodyOwner::cast(checked_decl.clone()).expect("a declaration"));
    let checked_res =
        resolve_signature_alone(&checked_item.key, FileKind::Database, &checked_sig, &scope);
    assert_eq!(
        full(&checked_res),
        vec![full_at(
            ResolveAnchor::Expr(Idx::from_raw(0)),
            F007::Unknown { name: "a" },
            None
        )],
        "got: {}",
        checked_res.dump()
    );
}
