//! Programs whose types once came out wrong, and the messages of `T010`–`T024` that `diagnostics.rs` doesn't have.

use laros_diagnostics::{
    Arg,
    messages::{T010, T011, T012, T014, T015, T016, T017, T018, T019, T020, T024},
};
use laros_types::{Conversion, TypeDefId};

use crate::{RenderedDiag, infer_diags_rendered, infer_named, item_key, make_db};

#[test]
fn cyclic_newtype_comparison_terminates_without_stack_overflow() {
    let src = concat!(
        "newtype Loop(Loop)\n",
        "function boolean cmp(Loop a, Loop b) { return a < b }\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "cmp"),
        vec![RenderedDiag::expected(
            T011::Comparison {
                left: "Loop",
                right: "Loop",
                op: "<",
            },
            "lib/a.lr",
            src,
            "a < b",
            0,
        )]
    );
}

#[test]
fn ok_err_branches_and_lists_join_cleanly_and_result_try_records_err_union_conversion() {
    let src = concat!(
        "record SubErr { string msg }\n",
        "union SuperErr = type SubErr | Other\n",
        "function Result<number, string> branchJoin(boolean b) {\n",
        "  Result<number, string> r = if (b) Ok(1) else Err(\"bad\")\n",
        "  return r\n",
        "}\n",
        "function List<Result<number, string>> listJoin() {\n",
        "  return [Ok(1), Err(\"bad\")]\n",
        "}\n",
        "function Result<number, SuperErr> widenTry(Result<number, SubErr> r) {\n",
        "  number n = r?\n",
        "  return Ok(n)\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let super_err_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "SuperErr"));

    assert_eq!(infer_diags_rendered(&db, "lib/a.lr", "branchJoin"), vec![]);
    assert_eq!(infer_diags_rendered(&db, "lib/a.lr", "listJoin"), vec![]);

    let try_res = infer_named(&db, "lib/a.lr", "widenTry");
    assert_eq!(try_res.diagnostics, vec![]);
    assert_eq!(
        try_res
            .block
            .error_conversions
            .values()
            .cloned()
            .collect::<Vec<_>>(),
        vec![Conversion {
            path: vec![(super_err_def, 0)],
            behind_null: false,
        }]
    );
}

#[test]
fn unifier_respects_invariance_and_fn_return_union_site_restriction() {
    let src = concat!(
        "record User { string id }\n",
        "union Account = type User | Guest\n",
        "function void takeFn(Account f(number n)) { log.info(\"f\", a: f(1)) }\n",
        "function void badFnReturn(User u) {\n",
        "  takeFn((number n) => u)\n",
        "}\n",
        "function void takeRes(Result<Account, string> r) { log.info(\"r\", r: r) }\n",
        "function void badResInvariance(Result<User, string> resArg) {\n",
        "  takeRes(resArg)\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let account_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Account"));

    // Writing an explicit lambda `(number n) => u` checks `u` at `FitSite::Normal` against
    // `Account`, so it succeeds and records a rule-9 `Conversion` (contrasting with `callBad`
    // passing a function value `makeUser` below).
    let lambda_res = infer_named(&db, "lib/a.lr", "badFnReturn");
    assert_eq!(lambda_res.diagnostics, vec![]);
    assert_eq!(
        lambda_res
            .block
            .conversions
            .values()
            .cloned()
            .collect::<Vec<_>>(),
        vec![Conversion {
            path: vec![(account_def, 0)],
            behind_null: false,
        }]
    );

    // `Result<User, string>` does NOT unify with `Result<Account, string>`.
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badResInvariance"),
        vec![RenderedDiag::expected(
            T010::Mismatch {
                expected: "Result<Account, string>",
                found: "Result<User, string>",
            },
            "lib/a.lr",
            src,
            "resArg",
            1,
        )]
    );

    // Passing a function value `() => User` where `() => Account` is expected emits `T010.fn-return-union`.
    let fn_val_src = concat!(
        "record User { string id }\n",
        "union Account = type User | Guest\n",
        "function User makeUser() { return User { id: \"1\" } }\n",
        "function void takeFn(Account f()) { log.info(\"f\", a: f()) }\n",
        "function void callBad() { takeFn(makeUser) }\n",
    );
    let db2 = make_db(&[("lib/b.lr", fn_val_src)]);
    assert_eq!(
        infer_diags_rendered(&db2, "lib/b.lr", "callBad"),
        vec![RenderedDiag::expected(
            T010::FnReturnUnion {
                found: "User",
                expected: "Account",
                union: "Account",
            },
            "lib/b.lr",
            fn_val_src,
            "makeUser",
            1,
        )]
    );
}

#[test]
fn non_nullable_null_comparison_nested_break_missing_return_action_literal_and_union_ctor() {
    let src = concat!(
        "record User { string id }\n",
        "union Account = type User | Guest\n",
        "function boolean cmpNull(number x) {\n",
        "  return x == null || 5 == null\n",
        "}\n",
        "function void nestedBreakAndReturn(boolean flag) {\n",
        "  while (true) {\n",
        "    function number innerBreak() {\n",
        "      break\n",
        "    }\n",
        "    function number innerNoRet() {\n",
        "      if (flag) { return 1 }\n",
        "    }\n",
        "    log.info(\"i\", i: innerBreak(), j: innerNoRet())\n",
        "    break\n",
        "  }\n",
        "}\n",
        "function Account badCtor(User u) {\n",
        "  Account a = Account(42)\n",
        "  Account b = Account(u, u)\n",
        "  log.info(\"v\", a: a)\n",
        "  return b\n",
        "}\n",
        "function boolean badNullableIs(Account a) { return a is User? }\n",
    );
    let comp_src = concat!(
        "component Panel() {\n",
        "  Action<void, number> a = action(42)\n",
        "  <p>ok</p>\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src), ("components/p.component.lr", comp_src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "cmpNull"),
        vec![
            RenderedDiag::expected(
                T011::Comparison {
                    left: "number",
                    right: "null",
                    op: "==",
                },
                "lib/a.lr",
                src,
                "x == null",
                0,
            ),
            RenderedDiag::expected(
                T011::Comparison {
                    left: "number",
                    right: "null",
                    op: "==",
                },
                "lib/a.lr",
                src,
                "5 == null",
                0,
            ),
        ]
    );

    // `break` inside nested `function innerBreak()` inside a `while` loop emits `T018`,
    // and missing return in nested `function innerNoRet()` emits `T017::MissingReturn`.
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "nestedBreakAndReturn"),
        vec![
            RenderedDiag::expected(T018::BreakOutsideLoop {}, "lib/a.lr", src, "break", 0),
            RenderedDiag::expected(
                T017::MissingReturn { expected: "number" },
                "lib/a.lr",
                src,
                "function number innerNoRet() {\n      if (flag) { return 1 }\n    }",
                0,
            ),
        ]
    );

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badCtor"),
        vec![
            RenderedDiag::expected(
                T010::Mismatch {
                    expected: "Account",
                    found: "number",
                },
                "lib/a.lr",
                src,
                "42",
                0,
            ),
            RenderedDiag::expected(
                T015::WrongArgCount {
                    callee: "Account",
                    expected: "1 argument",
                    found: Arg::Count(2),
                },
                "lib/a.lr",
                src,
                "Account(u, u)",
                0,
            ),
        ]
    );

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badNullableIs"),
        vec![RenderedDiag::expected(
            T012::NotMember {
                target: "User?",
                found: "Account",
            },
            "lib/a.lr",
            src,
            "a is User?",
            0,
        )]
    );

    assert_eq!(
        infer_diags_rendered(&db, "components/p.component.lr", "Panel"),
        vec![RenderedDiag::expected(
            T015::InvalidTaskArg { name: "action" },
            "components/p.component.lr",
            comp_src,
            "42",
            0,
        )]
    );
}

#[test]
fn wrong_operands_members_loops_indexes_returns_arguments_tries_awaits_and_raises_each_say_so() {
    let src = concat!(
        "record User { string name }\n",
        "function void joinsAndOps(boolean b, User usr, string txt, number count) {\n",
        "  List<number> l1 = [1, \"x\"]\n",
        "  number a = txt - 1\n",
        "  boolean c = usr < usr\n",
        "  string interp = \"@{usr}\"\n",
        "  string missing = usr.nope\n",
        "  count = 2\n",
        "  for (number x of count) { log.info(\"x\", x: x) }\n",
        "  number idx1 = count[0]\n",
        "  number? idx2 = l1[\"k\"]\n",
        "  log.info(\"v\", a: a, c: c, interp: interp, missing: missing, idx1: idx1, idx2: idx2)\n",
        "}\n",
        "function void voidRet() { return 1 }\n",
        "function number missingRetVal() { return }\n",
        "function Result<number, string> errMismatch(Result<number, number> res, number? opt, number plain) {\n",
        "  number a = res?\n",
        "  number b = opt?\n",
        "  number c = plain?\n",
        "  return Ok(a + b + c)\n",
        "}\n",
        "function number add(number a, number b) { return a + b }\n",
        "function number tooManyArgs() { return add(1, 2, 3) }\n",
    );
    let comp_src = concat!(
        "component BadComp(number val) {\n",
        "  derived number x = await val\n",
        "  raise val\n",
        "  <p>@{x}</p>\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src), ("components/bad.component.lr", comp_src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "joinsAndOps"),
        vec![
            RenderedDiag::expected(
                T010::Mismatch {
                    expected: "number",
                    found: "string",
                },
                "lib/a.lr",
                src,
                "\"x\"",
                0,
            ),
            RenderedDiag::expected(
                T011::Arithmetic {
                    op: "-",
                    found: "string",
                },
                "lib/a.lr",
                src,
                "txt",
                1,
            ),
            RenderedDiag::expected(
                T011::Comparison {
                    left: "User",
                    right: "User",
                    op: "<",
                },
                "lib/a.lr",
                src,
                "usr < usr",
                0,
            ),
            RenderedDiag::expected(
                T011::NotTextInterp { found: "User" },
                "lib/a.lr",
                src,
                "usr",
                3,
            ),
            RenderedDiag::expected(
                T014::NoSuchMember {
                    ty: "User",
                    name: "nope",
                },
                "lib/a.lr",
                src,
                "usr.nope",
                0,
            ),
            RenderedDiag::expected(
                T016::NotMutable { name: "count" },
                "lib/a.lr",
                src,
                "count",
                1
            ),
            RenderedDiag::expected(
                T020::NotIterable { found: "number" },
                "lib/a.lr",
                src,
                "count",
                2,
            ),
            RenderedDiag::expected(
                T024::NotIndexable { found: "number" },
                "lib/a.lr",
                src,
                "count[0]",
                0,
            ),
            RenderedDiag::expected(
                T024::IndexNotNumber { found: "string" },
                "lib/a.lr",
                src,
                "\"k\"",
                0,
            ),
        ]
    );

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "voidRet"),
        vec![RenderedDiag::expected(
            T017::VoidReturnsValue {},
            "lib/a.lr",
            src,
            "return 1",
            0,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "missingRetVal"),
        vec![RenderedDiag::expected(
            T017::ReturnMissingValue { expected: "number" },
            "lib/a.lr",
            src,
            "return",
            1,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "errMismatch"),
        vec![
            RenderedDiag::expected(
                T019::ErrMismatch {
                    found: "number",
                    expected: "string",
                },
                "lib/a.lr",
                src,
                "res?",
                0,
            ),
            RenderedDiag::expected(
                T019::OnNullable { inner: "number" },
                "lib/a.lr",
                src,
                "opt?",
                0,
            ),
            RenderedDiag::expected(
                T019::OnPlainValue { found: "number" },
                "lib/a.lr",
                src,
                "plain?",
                0,
            ),
        ]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "tooManyArgs"),
        vec![RenderedDiag::expected(
            T015::WrongArgCount {
                callee: "add",
                expected: "2 arguments",
                found: Arg::Count(3),
            },
            "lib/a.lr",
            src,
            "add(1, 2, 3)",
            0,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "components/bad.component.lr", "BadComp"),
        vec![
            RenderedDiag::expected(
                T018::AwaitNotAsync { found: "number" },
                "components/bad.component.lr",
                comp_src,
                "val",
                1,
            ),
            RenderedDiag::expected(
                T018::RaiseWrongType { found: "number" },
                "components/bad.component.lr",
                comp_src,
                "val",
                2,
            ),
        ]
    );
}

#[test]
fn unreadable_literals_join_mismatches_and_lambda_mixed_result_emit_exact_codes() {
    let src = concat!(
        "function void f(boolean b, Result<number, string> r) {\n",
        "  log.info(\"v\", a: null, b: [], c: {}, d: [1, \"x\"], e: if (b) 1 else \"x\")\n",
        "  List<Result<number, string>> xs = [r]\n",
        "  log.info(\"m\", m: xs.map((Result<number, string> item) => item? + 1))\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "f"),
        vec![
            RenderedDiag::expected(T010::UnreadableNull {}, "lib/a.lr", src, "null", 0),
            RenderedDiag::expected(T010::UnreadableEmptyList {}, "lib/a.lr", src, "[]", 0),
            RenderedDiag::expected(T010::UnreadableEmptyMap {}, "lib/a.lr", src, "{}", 0),
            RenderedDiag::expected(
                T010::ListJoinMismatch {
                    first: "number",
                    second: "string",
                },
                "lib/a.lr",
                src,
                "[1, \"x\"]",
                0,
            ),
            RenderedDiag::expected(
                T010::BranchJoinMismatch {
                    first: "number",
                    second: "string",
                },
                "lib/a.lr",
                src,
                "if (b) 1 else \"x\"",
                0,
            ),
            RenderedDiag::expected(
                T019::LambdaMixedResult { ok: "number" },
                "lib/a.lr",
                src,
                "(Result<number, string> item) => item? + 1",
                0,
            ),
        ]
    );
}
