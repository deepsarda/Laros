//! "Parentheses end the chain. In `(a?.b).c`, the value in the parentheses may be `null`, so `.c`
//! on it is an error" (Language specification → Expressions → Member access and indexing, rule
//! 2), while in `a?.b.c` nothing after the `?.` runs when `a` is `null`. The two are different
//! code, so their bodies differ. "A `?` ends its chain" too, and only behind parentheses does its value
//! go on (Errors → The ? operator, rule 9). Parentheses that end no chain change nothing.

use laros_hir::{BodyOwner, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::lower_body_alone;
use crate::fp;
use crate::same_lines::assert_same_lines;

/// The body of a function whose one statement is `value`, printed whole.
#[track_caller]
fn body_of(value: &str) -> String {
    let file = fp("lib/a.lr");
    let src = format!("function void f(Row? a, number n) {{ keep({value}) }}\n");
    let parsed = parse_file(&file, &src);
    assert_eq!(parsed.errors(), &[], "{src}");
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    let (body, _) = lower_body_alone(&owner);
    assert_eq!(body.diagnostics, [], "{src}");
    body.dump()
}

/// The parentheses are a value of their own, "kept only where a member, a call, an index or a
/// postfix ? follows" (Compiler → 10. The front end → Bodies).
#[test]
fn a_body_shows_where_a_chain_ends() {
    let body = r#"root: b0
params:
  l0 (a)
  l1 (n)
locals:
  l0: Local { name: Name("a"), origin: Param }
  l1: Local { name: Name("n"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0)], role: Unused }
stmts:
  s0: Expr(Idx(5))
exprs:
  e0: Path(Path { segments: [Name("keep")] })
  e1: Path(Path { segments: [Name("a")] })
  e2: Field { base: Idx(1), name: Name("b"), optional: true }
  e3: ChainEnd(Idx(2))
  e4: Field { base: Idx(3), name: Name("c"), optional: false }
  e5: Call { callee: Idx(0), type_args: [], args: [CallArg { name: None, value: Idx(4) }] }
"#;
    assert_same_lines!(body_of("(a?.b).c"), body);
}

/// What may follow the parentheses and what may stand in them: a field, a call, an index and a
/// postfix `?`.
#[test]
fn a_chain_that_goes_on_after_parentheses_is_other_code_than_one_without_them() {
    for (ended, whole) in [
        ("(a?.b).c", "a?.b.c"),
        ("(a?.b).c()", "a?.b.c()"),
        ("(a?.b)[0]", "a?.b[0]"),
        ("(a?.b)(1)", "a?.b(1)"),
        ("(a?.b)?", "a?.b?"),
        ("(a?.b)?.c", "a?.b?.c"),
        ("(a?.b()).c", "a?.b().c"),
        ("(a?.b[0]).c", "a?.b[0].c"),
        ("(a?.b?)[0]", "a?.b?[0]"),
        ("(a?.b?)()", "a?.b?()"),
        ("(a?.b.c).d", "a?.b.c.d"),
        ("(a?.b).c.d", "a?.b.c.d"),
        ("(a?.b.c).d", "(a?.b).c.d"),
        ("(n.a?.b).c", "n.a?.b.c"),
        ("(n()?).c", "n()?.c"),
        ("(n()?).c", "n()? .c"),
        ("(n()?)[0]", "n()?[0]"),
        ("(n()?)(1)", "n()?(1)"),
        ("(n().b?).c", "n().b? .c"),
    ] {
        assert_ne!(body_of(ended), body_of(whole), "{ended} and {whole}");
    }
}

#[test]
fn a_second_pair_of_parentheses_ends_the_same_chain() {
    assert_same_lines!(body_of("((a?.b)).c"), body_of("(a?.b).c"));
    assert_same_lines!(body_of("(((a?.b.c))).d"), body_of("(a?.b.c).d"));
}

/// In `((a?.b).c).d` the chain ended at the inner pair, and the outer pair holds no `?.` of its
/// own.
#[test]
fn a_chain_that_ended_further_inside_is_not_ended_again() {
    assert_same_lines!(body_of("((a?.b).c).d"), body_of("(a?.b).c.d"));
    assert_same_lines!(body_of("((a?.b)[0])()"), body_of("(a?.b)[0]()"));
}

/// With no `?.` in them, or with nothing of a chain after them, parentheses only group.
#[test]
fn parentheses_that_end_no_chain_leave_no_trace() {
    for (grouped, plain) in [
        ("(n)", "n"),
        ("((n))", "n"),
        ("(n * n) + n", "n * n + n"),
        ("(a)?.b.c", "a?.b.c"),
        ("(a.b).c", "a.b.c"),
        ("(a.b)()", "a.b()"),
        ("(n()).c", "n().c"),
        ("(n()?)", "n()?"),
        ("(n()?) == n", "n()? == n"),
        ("(a[0]).c", "a[0].c"),
        ("(a.b)?.c.d", "a.b?.c.d"),
        ("(a.b(n?.c)).d", "a.b(n?.c).d"),
        ("(a[n?.c]).d", "a[n?.c].d"),
        ("(a?.b)", "a?.b"),
        ("(a?.b) == n", "a?.b == n"),
        ("n + (a?.b)", "n + a?.b"),
        ("(a?.b) ?? n", "a?.b ?? n"),
        ("!(a?.b)", "!a?.b"),
        ("[(a?.b)]", "[a?.b]"),
        ("[(n)]", "[n]"),
        ("a?.b((n))", "a?.b(n)"),
        ("a?.b[(n)]", "a?.b[n]"),
    ] {
        assert_same_lines!(body_of(grouped), body_of(plain), "{grouped} and {plain}");
    }
}
