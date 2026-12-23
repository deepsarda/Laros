//! `x := 1` where a value stands declares `x` in Go and in Python, and is one error here: "The name
//! counts as declared, so neither it nor its uses add an error" (Language specification →
//! Expressions, rule 2). So a body holds the names that such a declaration would have declared,
//! and its value, whose own mistakes still show.

use laros_diagnostics::Code;
use laros_hir::{BodyOwner, lower_body, lower_item_tree, lower_signature_body};
use laros_syntax::parse_file;

use crate::fp;

/// The block body and the signature body of the function `src`, which has the errors `codes`.
#[track_caller]
fn dumps(src: &str, codes: &[Code]) -> [String; 2] {
    let file = fp("lib/a.lr");
    let parsed = parse_file(&file, src);
    let found: Vec<Code> = parsed.errors().iter().map(|error| error.code).collect();
    assert_eq!(found, codes, "{src}");
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    [
        lower_body(&owner).0.dump(),
        lower_signature_body(&owner).0.dump(),
    ]
}

/// A function's body whose one statement is `s0`, with these expressions.
fn one_statement(role: &str, statement: &str, exprs: &str) -> String {
    format!(
        "root: b0\nblocks:\n  b0: Block {{ stmts: [Idx(0)], role: {role} }}\nstmts:\n  s0: {statement}\nexprs:\n{exprs}"
    )
}

#[test]
fn a_name_before_a_colon_equals_is_refused_with_its_value() {
    for (argument, exprs) in [
        (
            "(x := 1), x",
            r#"  e2: Lit(Number(1))
  e3: Refused { names: [Name("x")], value: Idx(2) }
  e4: Path(Path { segments: [Name("x")] })
  e5: Call { callee: Idx(1), type_args: [], args: [CallArg { name: None, value: Idx(3) }, CallArg { name: None, value: Idx(4) }] }
"#,
        ),
        // The value goes on as far as it can.
        (
            "[x := 1 + 2]",
            r#"  e2: Lit(Number(1))
  e3: Lit(Number(2))
  e4: Binary { op: Add, lhs: Idx(2), rhs: Idx(3) }
  e5: Refused { names: [Name("x")], value: Idx(4) }
  e6: List([Idx(5)])
  e7: Call { callee: Idx(1), type_args: [], args: [CallArg { name: None, value: Idx(6) }] }
"#,
        ),
        // And the declaration ends with the brackets it stands in.
        (
            "(x := 1) + 2",
            r#"  e2: Lit(Number(1))
  e3: Refused { names: [Name("x")], value: Idx(2) }
  e4: Lit(Number(2))
  e5: Binary { op: Add, lhs: Idx(3), rhs: Idx(4) }
  e6: Call { callee: Idx(1), type_args: [], args: [CallArg { name: None, value: Idx(5) }] }
"#,
        ),
    ] {
        let src = format!("function void go() {{ log.info({argument}) }}\n");
        let [body, _] = dumps(&src, &[Code::S173]);
        let last = exprs.lines().count() + 1;
        let log = r#"  e0: Path(Path { segments: [Name("log")] })
  e1: Field { base: Idx(0), name: Name("info"), optional: false }
"#;
        let expected = one_statement(
            "Unused",
            &format!("Expr(Idx({last}))"),
            &format!("{log}{exprs}"),
        );
        assert_eq!(body, expected, "{src}");
    }
}

/// In `y := z := 1` the value of each is the rest of it.
#[test]
fn each_name_of_a_chain_is_refused_with_the_rest_of_it() {
    let src = "function number go() { return y := z := 1 }\n";
    let [body, _] = dumps(src, &[Code::S173]);
    let exprs = r#"  e0: Lit(Number(1))
  e1: Refused { names: [Name("z")], value: Idx(0) }
  e2: Refused { names: [Name("y")], value: Idx(1) }
"#;
    assert_eq!(body, one_statement("Value", "Return(Some(Idx(2)))", exprs));
}

/// Only a name is declared. `r.b` and `l[0]` are given a value, which needs what they're members of,
/// so both sides stay as they're written.
#[test]
fn a_member_or_an_item_before_a_colon_equals_declares_nothing() {
    for (target, target_exprs, last) in [
        (
            "r.b",
            r#"  e0: Path(Path { segments: [Name("r")] })
  e1: Field { base: Idx(0), name: Name("b"), optional: false }
"#,
            1,
        ),
        (
            "r[0]",
            r#"  e0: Path(Path { segments: [Name("r")] })
  e1: Lit(Number(0))
  e2: Index { base: Idx(0), index: Idx(1) }
"#,
            2,
        ),
    ] {
        let src = format!("function number go() {{ return {target} := 1 }}\n");
        let [body, _] = dumps(&src, &[Code::S173]);
        let (value, whole) = (last + 1, last + 2);
        let exprs = format!(
            "{target_exprs}  e{value}: Lit(Number(1))\n  e{whole}: Binary {{ op: Invalid, lhs: Idx({last}), rhs: Idx({value}) }}\n"
        );
        let statement = format!("Return(Some(Idx({whole})))");
        assert_eq!(body, one_statement("Value", &statement, &exprs), "{src}");
    }
}

/// `if (let user = find())` and `if (user := find())` are the one mistake in two languages, so the
/// rest of the compiler can't tell them apart.
#[test]
fn a_condition_that_declares_its_variable_is_refused_in_either_languages_way() {
    let expected = r#"root: b1
blocks:
  b0: Block { stmts: [Idx(0)], role: Unused }
  b1: Block { stmts: [Idx(1)], role: Unused }
stmts:
  s0: Expr(Idx(4))
  s1: If { cond: Idx(2), then_block: Idx(0), else_branch: None }
exprs:
  e0: Path(Path { segments: [Name("find")] })
  e1: Call { callee: Idx(0), type_args: [], args: [] }
  e2: Refused { names: [Name("user")], value: Idx(1) }
  e3: Path(Path { segments: [Name("user")] })
  e4: Call { callee: Idx(3), type_args: [], args: [] }
"#;
    for condition in ["let user = find()", "const user = find()", "user := find()"] {
        let src = format!("function void go() {{ if ({condition}) {{ user() }} }}\n");
        let [body, _] = dumps(&src, &[Code::S176]);
        assert_eq!(body, expected, "{src}");
    }
}

/// A parameter's default is in the signature's body.
#[test]
fn a_name_declared_in_a_parameters_default_is_refused_in_the_signature() {
    let src = "function void go(number n = (x := 1)) { }\n";
    let [body, signature] = dumps(src, &[Code::S173]);
    assert_eq!(
        body,
        concat!(
            "root: b0\n",
            "params:\n",
            "  l0 (n)\n",
            "locals:\n",
            "  l0: Local { name: Name(\"n\"), origin: Param }\n",
            "blocks:\n",
            "  b0: Block { stmts: [], role: Unused }\n",
        )
    );
    assert_eq!(
        signature,
        r#"root: b0
params:
  l0 (n): t1
returns: t0
locals:
  l0: Local { name: Name("n"), origin: Param }
blocks:
  b0: Block { stmts: [], role: Unused }
exprs:
  e0: Lit(Number(1))
  e1: Refused { names: [Name("x")], value: Idx(0) }
types:
  t0: Named { path: Path { segments: [Name("void")] }, args: [] }
  t1: Named { path: Path { segments: [Name("number")] }, args: [] }
signature_entries:
  param_defaults: (Idx(0), Idx(1))
"#
    );
}
