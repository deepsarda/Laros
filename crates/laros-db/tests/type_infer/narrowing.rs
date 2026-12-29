//! Flow-sensitive narrowing tests: `is`, `== null`/`!= null` (including reversed `null == x`),
//! `Result`, `!`/`&&`/`||` combinators, field-place narrowing, 2-member vs 3-member unions,
//! `while` loops, reassignment/branch/loop invalidation, reactive lifetimes, and zero leaked
//! `Ty::Var` in `res.block.narrowings`.

use laros_base::Name;
use laros_db::{ItemId, body};
use laros_diagnostics::messages::{T010, T012, T014, T016};
use laros_hir::Expr;
use laros_types::{MemberRef, Narrowed, Narrowing, Place, PlaceRoot, Ty, TypeDefId};

use crate::{RenderedDiag, infer_diags_rendered, infer_named, item_key, make_db, std_id};

#[test]
fn is_null_result_and_logical_combinators_record_exact_narrowings_and_member_refs() {
    let src = concat!(
        "record Profile { string bio }\n",
        "record User { string name; Profile? profile }\n",
        "union Shape = Circle(number radius) | Square(number side)\n",
        "function number testAll(User? u, Shape s, Result<number, string> r) {\n",
        "  if (u != null && u.profile != null) {\n",
        "    string b = u.profile.bio\n",
        "    log.info(\"bio\", bio: b)\n",
        "  }\n",
        "  if (null == u) {\n",
        "    return 0\n",
        "  }\n",
        "  string stillPresent = u.name\n",
        "  if (!(s is Circle)) {\n",
        "    number side = s.side\n",
        "    log.info(\"not circle\", name: stillPresent, side: side)\n",
        "  } else {\n",
        "    number rad = s.radius\n",
        "    log.info(\"circle\", rad: rad)\n",
        "  }\n",
        "  if (r is Ok) {\n",
        "    log.info(\"ok\", r: r)\n",
        "    return 1\n",
        "  }\n",
        "  return 2\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let fn_key = item_key(&db, "lib/a.lr", "testAll");
    let user_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "User"));
    let profile_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Profile"));
    let shape_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Shape"));

    let b = body(&db, ItemId::new(&db, fn_key));
    let res = infer_named(&db, "lib/a.lr", "testAll");
    assert_eq!(res.diagnostics, vec![]);

    let u_local = b
        .locals
        .iter()
        .find_map(|(id, l)| (l.name.as_str() == "u").then_some(id))
        .unwrap();
    let s_local = b
        .locals
        .iter()
        .find_map(|(id, l)| (l.name.as_str() == "s").then_some(id))
        .unwrap();
    let r_local = b
        .locals
        .iter()
        .find_map(|(id, l)| (l.name.as_str() == "r").then_some(id))
        .unwrap();

    // Verify `u.profile` populated `res.block.members`, `s.side` resolved to `CaseField` (2-member
    // union `if_false` narrowing!), and `s.radius` resolved to `CaseField` (case 0, field 0).
    let members: Vec<&MemberRef> = res.block.members.values().collect();
    assert!(members.contains(&&MemberRef::Field {
        owner: user_def.clone(),
        index: 1,
    }));
    assert!(members.contains(&&MemberRef::Field {
        owner: profile_def.clone(),
        index: 0,
    }));
    assert!(members.contains(&&MemberRef::CaseField {
        union_def: shape_def.clone(),
        case_index: 1,
        field_index: 0,
    }));
    assert!(members.contains(&&MemberRef::CaseField {
        union_def: shape_def.clone(),
        case_index: 0,
        field_index: 0,
    }));

    // Verify exact field-place narrowing `u.profile -> Profile` and reversed `null == u`
    // (`if_false: u -> User`).
    let profile_place = Place {
        root: PlaceRoot::Local(u_local),
        fields: vec![Name::new("profile")],
    };
    assert!(res.block.narrowings.values().any(|n| {
        n.if_true.contains(&(
            profile_place.clone(),
            Narrowed {
                ty: Ty::adt(profile_def.clone(), []),
                case: None,
            },
        ))
    }));
    assert!(res.block.narrowings.values().any(|n| {
        n.if_false.contains(&(
            Place::local(u_local),
            Narrowed {
                ty: Ty::adt(user_def.clone(), []),
                case: None,
            },
        ))
    }));
    // Verify `!(s is Circle)` swapped `if_true` (case 1: Square) and `if_false` (case 0: Circle).
    assert!(res.block.narrowings.values().any(|n| {
        n.if_true
            == vec![(
                Place::local(s_local),
                Narrowed {
                    ty: Ty::adt(shape_def.clone(), []),
                    case: Some(1),
                },
            )]
            && n.if_false
                == vec![(
                    Place::local(s_local),
                    Narrowed {
                        ty: Ty::adt(shape_def.clone(), []),
                        case: Some(0),
                    },
                )]
    }));
    // Verify `r is Ok` records exact `Result<number, string>` case 0 (`if_true`) and case 1 (`if_false`).
    let result_ty = Ty::std_adt(std_id("Result"), [Ty::NUMBER, Ty::STRING]);
    assert!(res.block.narrowings.values().any(|n| {
        n.if_true
            == vec![(
                Place::local(r_local),
                Narrowed {
                    ty: result_ty.clone(),
                    case: Some(0),
                },
            )]
            && n.if_false
                == vec![(
                    Place::local(r_local),
                    Narrowed {
                        ty: result_ty.clone(),
                        case: Some(1),
                    },
                )]
    }));
}

#[test]
fn or_and_combinators_record_exact_narrowings_and_narrowed_expr_ty() {
    let src = concat!(
        "record User { string name }\n",
        "function string greet(User? a, User? b) {\n",
        "  if (a == null || b == null) {\n",
        "    return \"missing\"\n",
        "  }\n",
        "  return \"@{a.name} & @{b.name}\"\n",
        "}\n",
        "function string bothPresent(User? a) {\n",
        "  if (a != null || a != null) {\n",
        "    return a.name\n",
        "  }\n",
        "  return \"none\"\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let user_ty = Ty::adt(TypeDefId::Item(item_key(&db, "lib/a.lr", "User")), []);

    let greet_key = item_key(&db, "lib/a.lr", "greet");
    let greet_body = body(&db, ItemId::new(&db, greet_key));
    let greet_res = infer_named(&db, "lib/a.lr", "greet");
    assert_eq!(greet_res.diagnostics, vec![]);

    let a_id = greet_body
        .locals
        .iter()
        .find_map(|(id, l)| (l.name.as_str() == "a").then_some(id))
        .unwrap();
    let b_id = greet_body
        .locals
        .iter()
        .find_map(|(id, l)| (l.name.as_str() == "b").then_some(id))
        .unwrap();
    assert!(greet_res.block.narrowings.values().any(|n| {
        *n == Narrowing {
            if_true: vec![],
            if_false: vec![
                (
                    Place::local(a_id),
                    Narrowed {
                        ty: user_ty.clone(),
                        case: None,
                    },
                ),
                (
                    Place::local(b_id),
                    Narrowed {
                        ty: user_ty.clone(),
                        case: None,
                    },
                ),
            ],
        }
    }));

    // Verify `a` in `a.name` after early return has narrowed `expr_ty == User`.
    let field_receivers: Vec<&Ty> = greet_body
        .exprs
        .iter()
        .filter_map(|(_, e)| {
            if let Expr::Field { base, .. } = e {
                greet_res.block.expr_ty.get(*base)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(field_receivers, vec![&user_ty, &user_ty]);

    // `a != null || a != null` intersects `if_true` to narrow `a` in the true branch!
    assert_eq!(infer_diags_rendered(&db, "lib/a.lr", "bothPresent"), vec![]);
}

#[test]
fn reassignment_branch_mutation_loop_exit_and_three_member_union_do_not_unsoundly_narrow() {
    let src = concat!(
        "function number afterReassign(string? x) {\n",
        "  mut string? s = x\n",
        "  if (s != null) {\n",
        "    s = null\n",
        "    return s.length\n",
        "  }\n",
        "  return 0\n",
        "}\n",
        "function number noResurrection(string? x, boolean b) {\n",
        "  mut string? s = x\n",
        "  if (s != null) {\n",
        "    if (b) { s = null }\n",
        "    return s.length\n",
        "  }\n",
        "  return 0\n",
        "}\n",
        "function string noLoopLeak(List<number> xs, string? y) {\n",
        "  for (number x of xs) {\n",
        "    log.info(\"x\", x: x)\n",
        "    if (y == null) { return \"\" }\n",
        "  }\n",
        "  return y\n",
        "}\n",
        "union Tri = One(number a) | Two(number b) | Three(number c)\n",
        "function number threeMemberFalse(Tri tri) {\n",
        "  if (!(tri is One)) {\n",
        "    return tri.b\n",
        "  }\n",
        "  return 0\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "afterReassign"),
        vec![RenderedDiag::expected(
            T014::NullableReceiver {
                inner: "string",
                name: "length",
            },
            "lib/a.lr",
            src,
            "s.length",
            0,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "noResurrection"),
        vec![RenderedDiag::expected(
            T014::NullableReceiver {
                inner: "string",
                name: "length",
            },
            "lib/a.lr",
            src,
            "s.length",
            1,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "noLoopLeak"),
        vec![RenderedDiag::expected(
            T010::Mismatch {
                expected: "string",
                found: "string?",
            },
            "lib/a.lr",
            src,
            "y",
            2,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "threeMemberFalse"),
        vec![RenderedDiag::expected(
            T014::FieldNotOnUnion {
                name: "b",
                r#type: "Tri",
            },
            "lib/a.lr",
            src,
            "tri.b",
            0,
        )]
    );
}

#[test]
fn pre_loop_while_and_reactive_invalidation_fire_only_when_narrowed_member_is_needed() {
    let assigned_src = concat!(
        "function number badFor(string? initial, List<string?> items) {\n",
        "  mut string? x = initial\n",
        "  if (x != null) {\n",
        "    for (string? next of items) {\n",
        "      number len = x.length\n",
        "      log.info(\"len\", len: len)\n",
        "      x = next\n",
        "    }\n",
        "  }\n",
        "  return 0\n",
        "}\n",
        "function number okOptChainInLoop(string? initial, List<string?> items) {\n",
        "  mut string? x = initial\n",
        "  if (x != null) {\n",
        "    for (string? next of items) {\n",
        "      number len = x?.length ?? 0\n",
        "      log.info(\"len\", len: len)\n",
        "      x = next\n",
        "    }\n",
        "  }\n",
        "  return 0\n",
        "}\n",
        "function number whileNarrow(string? initial) {\n",
        "  mut string? x = initial\n",
        "  while (x != null) {\n",
        "    number len = x.length\n",
        "    log.info(\"len\", len: len)\n",
        "    x = null\n",
        "  }\n",
        "  return 0\n",
        "}\n",
        "function number goodPreserved(string? initial, List<number> items) {\n",
        "  mut string? x = initial\n",
        "  if (x != null) {\n",
        "    for (number n of items) {\n",
        "      number len = x.length + n\n",
        "      log.info(\"len\", len: len)\n",
        "    }\n",
        "  }\n",
        "  return 0\n",
        "}\n",
    );
    let db = make_db(&[("lib/loops.lr", assigned_src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/loops.lr", "badFor"),
        vec![RenderedDiag::expected(
            T016::NarrowingEndedByLoop { name: "x" },
            "lib/loops.lr",
            assigned_src,
            "x.length",
            0,
        )]
    );
    // Valid `x?.length` after loop invalidation must NOT emit false `T016`.
    assert_eq!(
        infer_diags_rendered(&db, "lib/loops.lr", "okOptChainInLoop"),
        vec![]
    );
    // `while (x != null)` narrows `x` inside the loop body even when `x = null` is assigned.
    assert_eq!(
        infer_diags_rendered(&db, "lib/loops.lr", "whileNarrow"),
        vec![]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/loops.lr", "goodPreserved"),
        vec![]
    );

    // Reactive narrowing in markup + handler invalidation (and `?.` in handler stays valid!).
    let comp_src = concat!(
        "record User { string name }\n",
        "component Profile(User? user, void save(string name)) {\n",
        "  @if (user != null) {\n",
        "    <p>@{user.name}</p>\n",
        "    <button on:click=@{() => save(user.name)}>Save</button>\n",
        "    <button on:click=@{() => save(user?.name ?? \"\")}>Safe</button>\n",
        "  }\n",
        "}\n",
    );
    let db_c = make_db(&[("components/profile.component.lr", comp_src)]);
    assert_eq!(
        infer_diags_rendered(&db_c, "components/profile.component.lr", "Profile"),
        vec![RenderedDiag::expected(
            T016::NarrowingEndedByHandler { name: "user" },
            "components/profile.component.lr",
            comp_src,
            "user.name",
            1,
        )]
    );
}

#[test]
fn is_on_nullable_user_vs_invalid_markup_and_zero_leaked_var_in_lambda_narrowing() {
    let src = concat!(
        "record User { string name }\n",
        "function string okUser(User? u) {\n",
        "  if (u is User) { return u.name }\n",
        "  return \"\"\n",
        "}\n",
        "function boolean badMarkup(string? s) { return s is Markup }\n",
        "function List<boolean> noVarLeak() {\n",
        "  List<Result<number, string>> xs = [Ok(1)]\n",
        "  return xs.map((Result<number, string> x) => x is Ok)\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    assert_eq!(infer_diags_rendered(&db, "lib/a.lr", "okUser"), vec![]);
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badMarkup"),
        vec![RenderedDiag::expected(
            T012::NotMember {
                target: "Markup",
                found: "string?",
            },
            "lib/a.lr",
            src,
            "s is Markup",
            0,
        )]
    );
    let res = infer_named(&db, "lib/a.lr", "noVarLeak");
    assert_eq!(res.diagnostics, vec![]);
}
