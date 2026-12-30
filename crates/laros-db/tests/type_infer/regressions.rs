//! Round 2 production-fix regression tests:
//! - Outer constructor mismatches when inner `InferVar`s are present (`[]`, `Set()`, `[][0]`).
//! - Top-level `ItemKind::Constant` initializer fit check and rule-9 `Conversion` recording.
//! - Early-exit narrowing ordering in `check_if_stmt` (no resurrection after `else` mutation).
//! - Chained nullish coalescing (`a ?? b ?? "default"` and `a ?? b`).
//! - `join_with_unify` skipping leading `Ty::Never` (`match` arm returning early + `Ok`/`Err`).
//! - Unary `-` on invalid operand suppresses cascading `T010::Mismatch`.
//! - A lambda whose parameter has no name yet has the parser's error, and none about the parameter's type.

use laros_db::{ItemId, body, parse};
use laros_diagnostics::messages::{S020, T010, T011, T014};
use laros_diagnostics::{Message, NoSource};
use laros_hir::{BinaryOp, Expr};
use laros_types::{Conversion, Ty, TypeDefId};

use crate::programs::unmarked;
use crate::{
    RenderedDiag, fp, infer_diags_rendered, infer_named, item_key, make_db, render_diags, std_id,
};

#[test]
fn outer_constructor_mismatch_with_inner_infer_vars_emits_t010_mismatch() {
    let src = concat!(
        "function void badContainers() {\n",
        "  string a = []\n",
        "  number c = [][0]\n",
        "  log.info(\"v\", a: a, c: c)\n",
        "}\n",
        "function number badRet() {\n",
        "  return []\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    let diags = infer_diags_rendered(&db, "lib/a.lr", "badContainers");
    assert_eq!(
        diags,
        vec![
            RenderedDiag::expected(
                T010::Mismatch {
                    found: "List",
                    expected: "string",
                },
                "lib/a.lr",
                src,
                "[]",
                0,
            ),
            RenderedDiag::expected(T010::UnreadableEmptyList {}, "lib/a.lr", src, "[]", 1),
        ]
    );

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badRet"),
        vec![RenderedDiag::expected(
            T010::Mismatch {
                found: "List",
                expected: "number",
            },
            "lib/a.lr",
            src,
            "[]",
            2,
        )]
    );
}

#[test]
#[ignore = "waits for calls that compare what they give with what's expected before they ask for a type"]
fn an_empty_set_where_a_text_is_expected_is_a_mismatch_and_not_asked_for_its_item_type() {
    let src = concat!(
        "function void bad() {\n",
        "  string b = Set()\n",
        "  log.info(\"v\", b: b)\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "bad"),
        vec![RenderedDiag::expected(
            T010::Mismatch {
                found: "Set<Unknown>",
                expected: "string",
            },
            "lib/a.lr",
            src,
            "Set()",
            0,
        )]
    );
}

#[test]
fn top_level_constant_checks_initializer_fit_and_records_union_conversion() {
    let src = concat!(
        "record User { string id }\n",
        "union Account = type User | Guest\n",
        "number PORT = \"not a number\"\n",
        "User ADMIN = User { id: \"1\" }\n",
        "Account DEFAULT = ADMIN\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let account_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Account"));

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "PORT"),
        vec![RenderedDiag::expected(
            T010::Mismatch {
                found: "string",
                expected: "number",
            },
            "lib/a.lr",
            src,
            "\"not a number\"",
            0,
        )]
    );

    let default_res = infer_named(&db, "lib/a.lr", "DEFAULT");
    assert_eq!(default_res.diagnostics, vec![]);
    assert_eq!(
        default_res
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
}

#[test]
fn early_exit_if_does_not_resurrect_narrowing_mutated_in_else_branch() {
    let src = concat!(
        "function number noElseResurrection(string? initial) {\n",
        "  mut string? s = initial\n",
        "  if (s == null) {\n",
        "    return 0\n",
        "  } else {\n",
        "    s = null\n",
        "  }\n",
        "  return s.length\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "noElseResurrection"),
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
}

#[test]
fn chained_nullish_coalescing_infers_exact_types_with_zero_errors() {
    let src = concat!(
        "function string pick(string? a, string? b) {\n",
        "  string? opt = a ?? b\n",
        "  string s = a ?? b ?? \"default\"\n",
        "  log.info(\"v\", opt: opt)\n",
        "  return s\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let fn_key = item_key(&db, "lib/a.lr", "pick");
    let b = body(&db, ItemId::new(&db, fn_key));
    let res = infer_named(&db, "lib/a.lr", "pick");
    assert_eq!(res.diagnostics, vec![]);

    let nullish_tys: Vec<Ty> = b
        .exprs
        .iter()
        .filter(|&(_, e)| {
            matches!(
                e,
                Expr::Binary {
                    op: BinaryOp::Nullish,
                    ..
                }
            )
        })
        .map(|(id, _)| res.block.expr_ty.get(id).cloned().expect("nullish expr_ty"))
        .collect();
    assert_eq!(
        nullish_tys,
        vec![
            Ty::nullable(Ty::STRING),
            Ty::nullable(Ty::STRING),
            Ty::STRING,
        ]
    );
}

#[test]
fn match_join_skips_leading_never_arm_and_unifies_ok_and_err_arms() {
    // Synthesized (`expected == None`) `match` so `join_with_unify` executes across the arms.
    let src = concat!(
        "union Mode = A | B | C\n",
        "function void run(Mode x) {\n",
        "  log.info(\"r\", r: match (x) {\n",
        "    A => { return }\n",
        "    B => Result.Ok(1)\n",
        "    C => Result.Err(\"bad\")\n",
        "  })\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let fn_key = item_key(&db, "lib/a.lr", "run");
    let b = body(&db, ItemId::new(&db, fn_key));
    let res = infer_named(&db, "lib/a.lr", "run");
    assert_eq!(res.diagnostics, vec![]);

    let match_expr = b
        .exprs
        .iter()
        .find_map(|(id, e)| matches!(e, Expr::Match { .. }).then_some(id))
        .expect("Match expr");
    assert_eq!(
        res.block.expr_ty.get(match_expr),
        Some(&Ty::std_adt(std_id("Result"), [Ty::NUMBER, Ty::STRING]))
    );
}

#[test]
fn nullish_coalescing_checks_lhs_against_expected_and_records_behind_null_conversion() {
    let src = concat!(
        "record User { string id }\n",
        "union Account = type User | Guest\n",
        "function string badSimple(number? numOpt) {\n",
        "  string s = numOpt ?? \"fallback\"\n",
        "  return s\n",
        "}\n",
        "function string badChained(number? numOpt, string? strOpt) {\n",
        "  string s = numOpt ?? strOpt ?? \"fallback\"\n",
        "  return s\n",
        "}\n",
        "function Account okConvert(User? userOpt) {\n",
        "  Account a = userOpt ?? Guest\n",
        "  return a\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let account_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Account"));

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badSimple"),
        vec![RenderedDiag::expected(
            T010::Mismatch {
                found: "number?",
                expected: "string?",
            },
            "lib/a.lr",
            src,
            "numOpt",
            1,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badChained"),
        vec![RenderedDiag::expected(
            T010::Mismatch {
                found: "number?",
                expected: "string?",
            },
            "lib/a.lr",
            src,
            "numOpt",
            3,
        )]
    );

    let conv_key = item_key(&db, "lib/a.lr", "okConvert");
    let conv_body = body(&db, ItemId::new(&db, conv_key));
    let conv_res = infer_named(&db, "lib/a.lr", "okConvert");
    assert_eq!(conv_res.diagnostics, vec![]);
    let user_opt_expr = conv_body
        .exprs
        .iter()
        .find_map(|(_, e)| {
            if let Expr::Binary {
                op: BinaryOp::Nullish,
                lhs,
                ..
            } = e
            {
                Some(*lhs)
            } else {
                None
            }
        })
        .expect("userOpt lhs expr");
    assert_eq!(
        conv_res.block.conversions.get(&user_opt_expr),
        Some(&Conversion {
            path: vec![(account_def, 0)],
            behind_null: true,
        })
    );
}

#[test]
fn match_arm_block_checks_expected_type_and_records_union_conversion() {
    let src = concat!(
        "record User { string id }\n",
        "union Account = type User | Guest\n",
        "function string badBlockExpr(number x) {\n",
        "  string s = match (x) {\n",
        "    1 => { 42 }\n",
        "    _ => \"ok\"\n",
        "  }\n",
        "  return s\n",
        "}\n",
        "function string badBlockVoid(number x) {\n",
        "  string s = match (x) {\n",
        "    1 => { number y = 1 }\n",
        "    _ => \"ok\"\n",
        "  }\n",
        "  return s\n",
        "}\n",
        "function Account okBlockConvert(number x, User user) {\n",
        "  Account a = match (x) {\n",
        "    1 => { user }\n",
        "    _ => Guest\n",
        "  }\n",
        "  return a\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    let account_def = TypeDefId::Item(item_key(&db, "lib/a.lr", "Account"));

    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badBlockExpr"),
        vec![RenderedDiag::expected(
            T010::Mismatch {
                found: "number",
                expected: "string",
            },
            "lib/a.lr",
            src,
            "42",
            0,
        )]
    );
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badBlockVoid"),
        vec![RenderedDiag::expected(
            T010::Mismatch {
                found: "void",
                expected: "string",
            },
            "lib/a.lr",
            src,
            "match (x) {\n    1 => { number y = 1 }\n    _ => \"ok\"\n  }",
            0,
        )]
    );

    let conv_res = infer_named(&db, "lib/a.lr", "okBlockConvert");
    assert_eq!(conv_res.diagnostics, vec![]);
    assert_eq!(
        conv_res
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
}

#[test]
fn unary_negation_on_non_number_suppresses_cascading_t010_mismatch() {
    let src = concat!(
        "function number badNeg() {\n",
        "  number x = -\"hi\"\n",
        "  return x\n",
        "}\n",
    );
    let db = make_db(&[("lib/a.lr", src)]);
    assert_eq!(
        infer_diags_rendered(&db, "lib/a.lr", "badNeg"),
        vec![RenderedDiag::expected(
            T011::Arithmetic {
                op: "-",
                found: "string",
            },
            "lib/a.lr",
            src,
            "\"hi\"",
            0,
        )]
    );
}

/// While somebody types `(string name) => …`, the name is missing for a moment. The error about the type stands at the
/// name, so there's no place for it yet.
#[test]
fn a_lambda_whose_parameter_has_no_name_yet_has_the_parsers_error_only() {
    const PATH: &str = "ui/a.component.lr";
    let no_name = || Message::from(S020::NameAfterAType { kind: "parameter" });
    let other_type = |name, written, given| {
        Message::from(T010::LambdaParam {
            name,
            written,
            given,
        })
    };
    for (line, says) in [
        ("<p>@{names.map((string«») => 1).length}</p>", no_name()),
        ("<p>@{names.map((number«») => 1).length}</p>", no_name()),
        (
            "<p>@{names.map((number «n») => 1).length}</p>",
            other_type("n", "number", "string"),
        ),
        (
            "<p>@{names.map((string name, string«») => 1).length}</p>",
            no_name(),
        ),
        (
            "<p>@{names.map((string name, string «i») => 1).length}</p>",
            other_type("i", "string", "number"),
        ),
        ("<Picker on:changed=@{(string«») => save()} />", no_name()),
        (
            "<Picker on:changed=@{(string «v») => save()} />",
            other_type("v", "string", "number"),
        ),
        (
            "<button on:click=@{(number«») => save()}>Save</button>",
            no_name(),
        ),
    ] {
        let (source, places) = unmarked(&format!(
            "component Picker(void changed(number value)) {{ <p>Pick</p> }}
component Show(List<string> names) {{
  function void save() {{ log.info(\"saved\") }}
  {line}
}}
"
        ));
        let db = make_db(&[(PATH, &source)]);
        let file = db.laros_file(&fp(PATH)).expect("a Laros file");
        let mut found = render_diags(&db, parse(&db, file).errors());
        found.extend(infer_diags_rendered(&db, PATH, "Show"));

        let place = places[0].clone();
        let expected = RenderedDiag {
            code: says.code(),
            file: PATH.into(),
            text: Some(source[place.start as usize..place.end as usize].into()),
            range: Some(place),
            message: says.text(&NoSource),
            fix: says.help(&NoSource),
        };
        assert_eq!(found, [expected], "{line}");
    }
}
