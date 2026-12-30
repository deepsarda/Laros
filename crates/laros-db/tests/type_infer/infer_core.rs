//! Complete `InferenceResult` structural assertions for bidirectional checking, expected-type
//! propagation, empty `{}`/`[]`/`null`, `CaseWaiting`/`FieldWaiting`, generic inference +
//! constraints, `record.with`, `List.sum`/`join`/`map`, `newtype.value`, `match`/`pat_ty`,
//! `??`/`?.`, `impl` methods & `self`, `List` indexing, `Pii<T>`, positive `Result?`, and
//! `compiled_against` isolation.

use std::collections::BTreeSet;

use laros_base::{FilePath, ItemKey, ItemKind, ItemName, Name};
use laros_db::{ItemId, TypeDefKeyId, body, impls_of};
use laros_diagnostics::messages::T010;
use laros_hir::{Expr, Stmt};
use laros_types::{
    CatchBlockInfo, Conversion, ImplOf, Instantiation, MemberRef, PlainTrySite, Ty, TypeDefId,
    print_ty,
};

use crate::{
    RenderedDiag, infer_diags_rendered, infer_named, item_key, library_function, make_db, std_id,
};

#[test]
fn full_inference_result_for_bidirectional_union_conversion_member_and_instantiation() {
    let src = concat!(
        "record User { string name }\n",
        "record UnusedSibling { number x }\n",
        "union Account = type User | Guest\n",
        "function T identity<T>(T x) where T is Comparable { return x }\n",
        "function void unusedHelper() {}\n",
        "function Account build(User u) {\n",
        "  string label = identity(u.name)\n",
        "  if (label.length > 0) {\n",
        "    return u\n",
        "  }\n",
        "  return Guest\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let build_key = item_key(&db, "lib/a.lr", "build");
    let user_key = item_key(&db, "lib/a.lr", "User");
    let account_key = item_key(&db, "lib/a.lr", "Account");
    let identity_key = item_key(&db, "lib/a.lr", "identity");
    let unused_rec_key = item_key(&db, "lib/a.lr", "UnusedSibling");
    let unused_fn_key = item_key(&db, "lib/a.lr", "unusedHelper");

    let b = body(&db, ItemId::new(&db, build_key.clone()));
    let res = infer_named(&db, "lib/a.lr", "build");

    assert_eq!(res.diagnostics, vec![]);
    assert_eq!(res.catch_blocks, vec![]);
    assert_eq!(res.block.plain_try_sites, vec![]);

    let local_types: Vec<(&str, String)> = b
        .locals
        .iter()
        .map(|(id, local)| {
            (
                local.name.as_str(),
                print_ty(res.block.local_ty.get(id).expect("local ty")).into_string(),
            )
        })
        .collect();
    assert_eq!(
        local_types,
        vec![
            ("u", String::from("User")),
            ("label", String::from("string")),
        ]
    );

    let members: Vec<MemberRef> = res.block.members.values().cloned().collect();
    assert_eq!(
        members,
        vec![
            MemberRef::Field {
                owner: TypeDefId::Item(user_key.clone()),
                index: 0,
            },
            MemberRef::Field {
                owner: TypeDefId::Std(std_id("string")),
                index: 0,
            },
        ]
    );

    let insts: Vec<&Instantiation> = res.block.instantiations.values().collect();
    assert_eq!(
        insts,
        vec![&Instantiation {
            type_args: vec![Ty::STRING],
            impls: vec![Some(ImplOf::BuiltIn)],
        }]
    );

    let conversions: Vec<&Conversion> = res.block.conversions.values().collect();
    assert_eq!(
        conversions,
        vec![&Conversion {
            path: vec![(TypeDefId::Item(account_key.clone()), 0)],
            behind_null: false,
        }]
    );

    let cases: Vec<(TypeDefId, usize)> = res.block.cases.values().cloned().collect();
    assert_eq!(cases, vec![(TypeDefId::Item(account_key.clone()), 1)]);

    // `compiled_against` includes every queried item and EXCLUDES unreferenced siblings.
    assert_eq!(
        res.compiled_against,
        BTreeSet::from([build_key, user_key, account_key, identity_key])
    );
    assert!(!res.compiled_against.contains(&unused_rec_key));
    assert!(!res.compiled_against.contains(&unused_fn_key));

    let types: Vec<Option<String>> = b
        .exprs
        .iter()
        .map(|(id, _)| Some(print_ty(res.block.expr_ty.get(id)?).into_string()))
        .collect();
    assert_eq!(
        types.iter().map(Option::as_deref).collect::<Vec<_>>(),
        [
            // The name `identity`: what's called directly is no value.
            None,
            // `identity(u.name)`
            Some("User"),
            Some("string"),
            Some("string"),
            // `label.length > 0`
            Some("string"),
            Some("number"),
            Some("number"),
            Some("boolean"),
            // `return u` and `return Guest`
            Some("User"),
            Some("Account"),
        ]
    );
}

#[test]
fn empty_literals_zero_field_record_and_mismatched_expected_types_check_expr_ty() {
    let ok_src = concat!(
        "record Empty {}\n",
        "function void f() {\n",
        "  Map<string, number> m = {}\n",
        "  Empty e = Empty\n",
        "  List<string> xs = []\n",
        "  string? opt = null\n",
        "  log.info(\"ok\", m: m, e: e, xs: xs, opt: opt)\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", ok_src)]);
    let key = item_key(&db, "lib/a.lr", "f");
    let b = body(&db, ItemId::new(&db, key));
    let res = infer_named(&db, "lib/a.lr", "f");
    assert_eq!(res.diagnostics, vec![]);

    // Assert exact `expr_ty` on each initializer expression (not just `local_ty`).
    let init_expr_types: Vec<(&str, String)> = b.blocks[b.root]
        .stmts
        .iter()
        .filter_map(|&sid| {
            if let Stmt::Value {
                local,
                init: Some(val_expr),
                ..
            } = &b.stmts[sid]
            {
                let ty = res.block.expr_ty.get(*val_expr).expect("init expr_ty");
                Some((b.locals[*local].name.as_str(), print_ty(ty).into_string()))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        init_expr_types,
        vec![
            ("m", String::from("Map<string, number>")),
            ("e", String::from("Empty")),
            ("xs", String::from("List<string>")),
            ("opt", String::from("string?")),
        ]
    );

    // Mismatched expected types on `{}`, `null`, bare case, and case call emit concrete T010.
    let bad_src = concat!(
        "record Empty {}\n",
        "union Shape = Circle(number r) | Point\n",
        "function void bad() {\n",
        "  Empty e = {}\n",
        "  number a = null\n",
        "  number b = {}\n",
        "  number c = Point\n",
        "  number d = Circle(1)\n",
        "  log.info(\"v\", e: e, a: a, b: b, c: c, d: d)\n",
        "}\n",
    );
    let db_bad = make_db(&[("lib/bad.lr", bad_src)]);
    assert_eq!(
        infer_diags_rendered(&db_bad, "lib/bad.lr", "bad"),
        vec![
            RenderedDiag::expected(
                T010::Mismatch {
                    expected: "Empty",
                    found: "Map",
                },
                "lib/bad.lr",
                bad_src,
                "{}",
                1,
            ),
            RenderedDiag::expected(
                T010::NullNotTaken { expected: "number" },
                "lib/bad.lr",
                bad_src,
                "null",
                0,
            ),
            RenderedDiag::expected(
                T010::Mismatch {
                    expected: "number",
                    found: "Map",
                },
                "lib/bad.lr",
                bad_src,
                "{}",
                2,
            ),
            RenderedDiag::expected(
                T010::Mismatch {
                    expected: "number",
                    found: "Point",
                },
                "lib/bad.lr",
                bad_src,
                "Point",
                1,
            ),
            RenderedDiag::expected(
                T010::Mismatch {
                    expected: "number",
                    found: "Circle",
                },
                "lib/bad.lr",
                bad_src,
                "Circle(1)",
                0,
            ),
        ]
    );
}

#[test]
fn case_waiting_record_with_newtype_value_and_list_specials_assert_full_result() {
    let src = concat!(
        "record User { string name; number age }\n",
        "newtype Email(string)\n",
        "union Status = Active | Paused\n",
        "function string work(User u, Email e, List<number> nums, List<string> words) {\n",
        "  Status s = Active\n",
        "  User older = u.with(age: u.age + 1)\n",
        "  string addr = e.value\n",
        "  number total = nums.sum()\n",
        "  string joined = words.join(\", \")\n",
        "  List<string> indexed = words.map((string w, number i) => \"@{i}:@{w}\")\n",
        "  mut List<number> copy = nums\n",
        "  copy.append(total)\n",
        "  List<number> next = nums.appended(total)\n",
        "  log.info(\"done\", s: s, older: older, addr: addr, joined: joined, indexed: indexed, copy: copy, next: next)\n",
        "  return joined\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let work_key = item_key(&db, "lib/a.lr", "work");
    let user_key = item_key(&db, "lib/a.lr", "User");
    let email_key = item_key(&db, "lib/a.lr", "Email");
    let status_key = item_key(&db, "lib/a.lr", "Status");

    let b = body(&db, ItemId::new(&db, work_key.clone()));
    let res = infer_named(&db, "lib/a.lr", "work");
    assert_eq!(res.diagnostics, vec![]);

    let user_def = TypeDefId::Item(user_key.clone());
    let email_def = TypeDefId::Item(email_key.clone());
    let status_def = TypeDefId::Item(status_key.clone());

    assert_eq!(
        res.block.cases.values().cloned().collect::<Vec<_>>(),
        vec![(status_def, 0)]
    );

    // Exact complete `res.block.members` sequence.
    assert_eq!(
        res.block.members.values().cloned().collect::<Vec<_>>(),
        vec![
            MemberRef::RecordWith {
                owner: user_def.clone(),
            },
            MemberRef::Field {
                owner: user_def,
                index: 1,
            },
            MemberRef::NewtypeValue { owner: email_def },
            library_function("List", "sum", 0, false),
            library_function("List", "join", 0, false),
            library_function("List", "map", 1, false),
            library_function("List", "appended", 0, true),
            library_function("List", "appended", 0, false),
            library_function("log", "info", 0, false),
        ]
    );

    let local_types: Vec<(&str, String)> = b
        .locals
        .iter()
        .map(|(id, local)| {
            (
                local.name.as_str(),
                print_ty(res.block.local_ty.get(id).expect("local ty")).into_string(),
            )
        })
        .collect();
    assert_eq!(
        local_types,
        vec![
            ("u", String::from("User")),
            ("e", String::from("Email")),
            ("nums", String::from("List<number>")),
            ("words", String::from("List<string>")),
            ("s", String::from("Status")),
            ("older", String::from("User")),
            ("addr", String::from("string")),
            ("total", String::from("number")),
            ("joined", String::from("string")),
            ("indexed", String::from("List<string>")),
            ("w", String::from("string")),
            ("i", String::from("number")),
            ("copy", String::from("List<number>")),
            ("next", String::from("List<number>")),
        ]
    );

    assert_eq!(
        res.compiled_against,
        BTreeSet::from([work_key, user_key, email_key, status_key])
    );
}

/// No file of the library declares these three, since the body around a call says what it takes. The callee names the
/// library's function all the same, as that of `log.info(…)` does.
#[test]
fn the_callee_of_async_all_settled_and_link_here_names_a_function_of_the_library() {
    let src = concat!(
        "function Result<number, string> one(number n) { return Ok(n) }\n",
        "function Result<List<number>, string> all() { return Ok(Async.all(one(1)?, one(2)?)) }\n",
        "function number settled() { return Async.settled(one(1), one(2)).length }\n",
        "page Search() {\n",
        "  url mut number page = 1\n",
        "  <a href=@{Link.here(page: 2)}>Next page</a>\n",
        "}\n",
    );
    let path = "routes/page.lr";
    let db = make_db(&[(path, src)]);
    for (item, owner, name) in [
        ("all", "Async", "all"),
        ("settled", "Async", "settled"),
        ("Search", "Link", "here"),
    ] {
        let res = infer_named(&db, path, item);
        assert_eq!(res.diagnostics, vec![], "{owner}.{name}");
        let body = body(&db, ItemId::new(&db, item_key(&db, path, item)));
        // The callee of `one(1)` is a name, which is no member.
        let member_called = |expr: &Expr| {
            if let Expr::Call { callee, .. } = expr {
                res.block.members.get(callee).cloned()
            } else {
                None
            }
        };
        let called = body.exprs.iter().filter_map(|(_, it)| member_called(it));
        let key = ItemKey {
            file: FilePath::new(&format!(".laros/std/{owner}.lr")).expect("a path"),
            kind: ItemKind::Function,
            name: ItemName::Ident(Name::new(name)),
            nth: 0,
            container: None,
        };
        let updates = false;
        assert_eq!(
            called.collect::<Vec<_>>(),
            [MemberRef::StdMember { key, updates }]
        );
    }
}

#[test]
fn plain_try_site_and_boundary_catch_block_are_recorded_with_exact_fields() {
    let fn_src = concat!(
        "function number fetchCount() { return 1 }\n",
        "function number load() {\n",
        "  number n = fetchCount()?\n",
        "  return n\n",
        "}\n",
    );
    let comp_src = concat!(
        "component Safe() {\n",
        "  <Boundary>\n",
        "    <p>ok</p>\n",
        "    @catch (err, ctx) {\n",
        "      <button on:click=@{() => ctx.retry()}>@{err}</button>\n",
        "    }\n",
        "  </Boundary>\n",
        "}\n",
    );
    let db = make_db(&[
        ("lib/a.lr", fn_src),
        ("components/safe.component.lr", comp_src),
    ]);

    let load_key = item_key(&db, "lib/a.lr", "load");
    let load_body = body(&db, ItemId::new(&db, load_key));
    let load_res = infer_named(&db, "lib/a.lr", "load");
    assert_eq!(load_res.diagnostics, vec![]);
    let (try_expr, operand_expr) = load_body
        .exprs
        .iter()
        .find_map(|(id, e)| {
            if let Expr::Try(inner) = e {
                Some((id, *inner))
            } else {
                None
            }
        })
        .expect("Try expr");
    assert_eq!(
        load_res.block.plain_try_sites,
        vec![PlainTrySite {
            try_expr,
            operand_expr,
            value_ty: Ty::NUMBER,
        }]
    );

    // Exact `CatchBlockInfo` fields + verify `@catch` body expressions were deferred.
    let safe_key = item_key(&db, "components/safe.component.lr", "Safe");
    let safe_body = body(&db, ItemId::new(&db, safe_key));
    let safe_res = infer_named(&db, "components/safe.component.lr", "Safe");
    assert_eq!(safe_res.diagnostics, vec![]);

    let boundary_el = safe_body
        .elements
        .iter()
        .find_map(|(id, el)| (el.tag == Name::new("Boundary")).then_some(id))
        .expect("Boundary element");
    let (catch_stmt, err_local, retry_local, catch_block) = safe_body
        .stmts
        .iter()
        .find_map(|(id, s)| {
            if let Stmt::Catch {
                error_local,
                retry_local,
                block,
            } = s
            {
                Some((id, *error_local, *retry_local, *block))
            } else {
                None
            }
        })
        .expect("Catch stmt");
    assert_eq!(
        safe_res.catch_blocks,
        vec![CatchBlockInfo {
            boundary_element: boundary_el,
            catch_stmt,
            error_local: err_local,
            retry_local,
            block: catch_block,
        }]
    );
    assert_eq!(safe_body.locals[err_local.unwrap()].name.as_str(), "err");
    assert_eq!(safe_body.locals[retry_local.unwrap()].name.as_str(), "ctx");
    // Expressions inside `@catch` block were NOT inferred (deferred to Phase 3).
    assert!(
        safe_body
            .exprs
            .iter()
            .any(|(id, _)| safe_res.block.expr_ty.get(id).is_none()),
        "expressions inside @catch block must remain deferred (unpopulated in expr_ty)"
    );
}

#[test]
fn a_call_keeps_the_impl_that_it_chose_for_a_constraint() {
    let src = concat!(
        "interface Labeled { function string label() }\n",
        "record Item { string name }\n",
        "impl Labeled for Item {\n",
        "  function string label() { return self.name }\n",
        "}\n",
        "function string show<T>(T x) where T is Labeled { return x.label() }\n",
        "function string run(Item i) { return show(i) }\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let run_key = item_key(&db, "lib/a.lr", "run");
    let show_key = item_key(&db, "lib/a.lr", "show");
    let item_key_val = item_key(&db, "lib/a.lr", "Item");

    let run_body = body(&db, ItemId::new(&db, run_key.clone()));
    let res = infer_named(&db, "lib/a.lr", "run");
    assert_eq!(res.diagnostics, vec![]);

    let call_expr = run_body
        .exprs
        .iter()
        .find_map(|(id, e)| matches!(e, Expr::Call { .. }).then_some(id))
        .expect("show(i) call expr");
    let item_def = TypeDefId::Item(item_key_val.clone());
    let impls = impls_of(&db, TypeDefKeyId::new(&db, item_def.clone()));

    assert_eq!(res.block.expr_ty.get(call_expr), Some(&Ty::STRING));
    assert_eq!(
        res.block.instantiations.get(&call_expr),
        Some(&Instantiation {
            type_args: vec![Ty::adt(item_def, [])],
            impls: vec![Some(ImplOf::Written(impls.blocks[0].impl_key.clone()))],
        })
    );
    assert_eq!(
        res.compiled_against,
        BTreeSet::from([run_key, show_key, item_key_val])
    );
}

#[test]
fn match_pat_ty_nullish_optional_chaining_impl_self_indexing_pii_and_result_try() {
    let src = concat!(
        "record User { string name }\n",
        "impl User {\n",
        "  function string greeting() { return \"Hi @{self.name}\" }\n",
        "}\n",
        "union Shape = Circle(number r) | Square(number s)\n",
        "function Result<string, string> demo(\n",
        "  User? u,\n",
        "  Shape shape,\n",
        "  List<number> nums,\n",
        "  Result<number, string> resVal,\n",
        "  Pii<string> email,\n",
        ") {\n",
        "  string? maybeName = u?.name\n",
        "  string name = maybeName ?? \"anon\"\n",
        "  number? first = nums[0]\n",
        "  number area = match (shape) {\n",
        "    Circle(r) => r * r\n",
        "    Square(s) => s * s\n",
        "  }\n",
        "  number okNum = resVal?\n",
        "  Pii<string> kept = email\n",
        "  string hi = User { name: name }.greeting()\n",
        "  log.info(\"ok\", first: first, area: area, okNum: okNum, kept: kept)\n",
        "  return Ok(hi)\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let user_key = item_key(&db, "lib/a.lr", "User");
    let greet_key = item_key(&db, "lib/a.lr", "greeting");
    let demo_key = item_key(&db, "lib/a.lr", "demo");

    // 1. `impl` method `self.name` resolves cleanly.
    let greet_res = infer_named(&db, "lib/a.lr", "greeting");
    assert_eq!(greet_res.diagnostics, vec![]);
    assert_eq!(
        greet_res
            .block
            .members
            .values()
            .cloned()
            .collect::<Vec<_>>(),
        vec![MemberRef::Field {
            owner: TypeDefId::Item(user_key.clone()),
            index: 0,
        }]
    );

    // 2. `demo`: match `pat_ty`, `?.`, `??`, `nums[0]: number?`, positive `Result?` (zero
    //    `plain_try_sites`), `Pii<string>`, and `ImplMethod` call.
    let demo_body = body(&db, ItemId::new(&db, demo_key));
    let demo_res = infer_named(&db, "lib/a.lr", "demo");
    assert_eq!(demo_res.diagnostics, vec![]);
    assert_eq!(
        demo_res.block.plain_try_sites,
        vec![],
        "Result? must unwrap directly without recording a PlainTrySite"
    );
    assert!(
        !demo_body.pats.is_empty(),
        "expected patterns in match arms"
    );
    for (pat_id, _) in demo_body.pats.iter() {
        let ty = demo_res
            .block
            .pat_ty
            .get(pat_id)
            .unwrap_or_else(|| panic!("missing pat_ty for {pat_id:?}"));
        assert!(!ty.is_unknown(), "unexpected Unknown pat_ty at {pat_id:?}");
    }
    assert!(demo_res.block.members.values().any(|m| {
        matches!(
            m,
            MemberRef::ImplMethod { owner, method_key, name }
                if *owner == TypeDefId::Item(user_key.clone())
                    && *method_key == greet_key
                    && *name == Name::new("greeting")
        )
    }));
}
