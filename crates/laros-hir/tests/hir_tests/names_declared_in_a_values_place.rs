//! `x := 1` in an `if` declares `x` in Go and in Python, and is one error here: "The name counts as
//! declared, so neither it nor its uses add an error" (Language specification → Expressions, rule 2). So a
//! body holds the names that such a declaration would have declared, and its value, whose own mistakes
//! still show.

use laros_diagnostics::Code;
use laros_hir::{BodyOwner, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::lower_body_alone;
use crate::same_lines::assert_same_lines;
use crate::{fp, shown_codes};

/// The body of the function `src`, which has the errors `codes`.
#[track_caller]
fn dump(src: &str, codes: &[Code]) -> String {
    let file = fp("lib/a.lr");
    let parsed = parse_file(&file, src);
    let found = shown_codes(&parsed);
    assert_eq!(found, codes, "{src}");
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    lower_body_alone(&owner).0.dump()
}

/// A function's body whose one statement is `s0`, with these expressions.
fn one_statement(role: &str, statement: &str, exprs: &str) -> String {
    format!(
        "root: b0\nblocks:\n  b0: Block {{ stmts: [Idx(0)], role: {role} }}\nstmts:\n  s0: {statement}\nexprs:\n{exprs}"
    )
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
        let body = dump(&src, &[Code::S173]);
        let (value, whole) = (last + 1, last + 2);
        let exprs = format!(
            "{target_exprs}  e{value}: Lit(Number(1))\n  e{whole}: Binary {{ op: Invalid, lhs: Idx({last}), rhs: Idx({value}) }}\n"
        );
        let statement = format!("Return(Some(Idx({whole})))");
        assert_same_lines!(body, one_statement("Value", &statement, &exprs), "{src}");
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
        let body = dump(&src, &[Code::S176]);
        assert_same_lines!(body, expected, "{src}");
    }
}
