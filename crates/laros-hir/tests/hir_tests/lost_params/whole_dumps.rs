//! The lists that lost parameters, in whole dumps of the bodies that hold them: what stands around
//! a lost one, like a default or an attribute, goes by its place too.

use laros_diagnostics::Code;
use laros_hir::{FunctionSig, Signature, WrittenType};

use super::Place::{Kept, Lost};
use super::{Lowered, in_the_item_tree, lowered};

/// The first, the middle and the last parameter of a function, of a function and a lambda in it, and
/// of a lambda in one of its defaults.
#[test]
fn a_function_with_lists_in_it_shows_each_lost_parameter_at_its_place() {
    let src = concat!(
        "function void f({ x }, number a,\n",
        "  [y],\n",
        "  string b = (({ p }, number c) => c),\n",
        "  { id: key }: Props) {\n",
        "  function number g({ p }, number c,\n",
        "    [q], string d = p,\n",
        "    ...rest) { return q }\n",
        "  keep((string e, { r }, number h) => r)\n",
        "}\n",
    );
    let Lowered {
        item,
        block,
        signature,
    } = lowered(
        "lib/a.lr",
        src,
        false,
        &[
            Code::S108,
            Code::S108,
            Code::S108,
            Code::S108,
            Code::S108,
            Code::S108,
            Code::S068,
            Code::S108,
        ],
    );
    let mut params = in_the_item_tree(&[
        Lost(&["x"]),
        Kept("number", "a"),
        Lost(&["y"]),
        Kept("string", "b"),
        Lost(&["key"]),
    ]);
    params[3].has_default = true;
    let expected = Signature::Function(FunctionSig {
        returns: Some(WrittenType::new("void")),
        type_params: vec![],
        params,
        clauses: vec![],
    });
    assert_eq!(item.signature, expected);
    let expected = r#"root: b2
params:
  l0 (<missing>)
  l1 (a)
  l2 (<missing>)
  l3 (b)
  l4 (<missing>)
locals:
  l0: Local { name: Name(<missing>), origin: LostParam { names: [Name("x")] } }
  l1: Local { name: Name("a"), origin: Param }
  l2: Local { name: Name(<missing>), origin: LostParam { names: [Name("y")] } }
  l3: Local { name: Name("b"), origin: Param }
  l4: Local { name: Name(<missing>), origin: LostParam { names: [Name("key")] } }
  l5: Local { name: Name("g"), origin: Function }
  l6: Local { name: Name(<missing>), origin: LostParam { names: [Name("p")] } }
  l7: Local { name: Name("c"), origin: Param }
  l8: Local { name: Name(<missing>), origin: LostParam { names: [Name("q")] } }
  l9: Local { name: Name("d"), origin: Param }
  l10: Local { name: Name(<missing>), origin: LostParam { names: [Name("rest")] } }
  l11: Local { name: Name("e"), origin: Param }
  l12: Local { name: Name(<missing>), origin: LostParam { names: [Name("r")] } }
  l13: Local { name: Name("h"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0)], role: Value }
  b1: Block { stmts: [Idx(2)], role: Lambda }
  b2: Block { stmts: [Idx(1), Idx(3)], role: Unused }
stmts:
  s0: Return(Some(Idx(1)))
  s1: Function(Idx(0))
  s2: Expr(Idx(3))
  s3: Expr(Idx(5))
exprs:
  e0: Path(Path { segments: [Name("p")] })
  e1: Path(Path { segments: [Name("q")] })
  e2: Path(Path { segments: [Name("keep")] })
  e3: Path(Path { segments: [Name("r")] })
  e4: Lambda(Idx(1))
  e5: Call { callee: Idx(2), type_args: [], args: [CallArg { name: None, value: Idx(4) }] }
types:
  t0: Named { path: Path { segments: [Name("number")] }, args: [] }
  t1: Missing
  t2: Named { path: Path { segments: [Name("number")] }, args: [] }
  t3: Missing
  t4: Named { path: Path { segments: [Name("string")] }, args: [] }
  t5: Missing
  t6: Named { path: Path { segments: [Name("string")] }, args: [] }
  t7: Missing
  t8: Named { path: Path { segments: [Name("number")] }, args: [] }
inner:
  in0: InnerBody { name: Some(Name("g")), local: Some(Idx(5)), origin: NestedFunction { is_void: false }, type_params: [], params: [(Idx(6), Idx(1)), (Idx(7), Idx(2)), (Idx(8), Idx(3)), (Idx(9), Idx(4)), (Idx(10), Idx(5))], return_type: Some(Idx(0)), clauses: [], attr_args: [], param_defaults: [(Idx(9), Idx(0))], block: Idx(0) }
  in1: InnerBody { name: None, local: None, origin: Lambda, type_params: [], params: [(Idx(11), Idx(6)), (Idx(12), Idx(7)), (Idx(13), Idx(8))], return_type: None, clauses: [], attr_args: [], param_defaults: [], block: Idx(1) }
"#;
    assert_eq!(block.dump(), expected);
    let expected = r#"root: b1
params:
  l0 (<missing>): t1
  l1 (a): t2
  l2 (<missing>): t3
  l3 (b): t4
  l6 (<missing>): t7
returns: t0
locals:
  l0: Local { name: Name(<missing>), origin: LostParam { names: [Name("x")] } }
  l1: Local { name: Name("a"), origin: Param }
  l2: Local { name: Name(<missing>), origin: LostParam { names: [Name("y")] } }
  l3: Local { name: Name("b"), origin: Param }
  l4: Local { name: Name(<missing>), origin: LostParam { names: [Name("p")] } }
  l5: Local { name: Name("c"), origin: Param }
  l6: Local { name: Name(<missing>), origin: LostParam { names: [Name("key")] } }
blocks:
  b0: Block { stmts: [Idx(0)], role: Lambda }
  b1: Block { stmts: [], role: Unused }
stmts:
  s0: Expr(Idx(0))
exprs:
  e0: Path(Path { segments: [Name("c")] })
  e1: Lambda(Idx(0))
types:
  t0: Named { path: Path { segments: [Name("void")] }, args: [] }
  t1: Missing
  t2: Named { path: Path { segments: [Name("number")] }, args: [] }
  t3: Missing
  t4: Named { path: Path { segments: [Name("string")] }, args: [] }
  t5: Missing
  t6: Named { path: Path { segments: [Name("number")] }, args: [] }
  t7: Missing
inner:
  in0: InnerBody { name: None, local: None, origin: Lambda, type_params: [], params: [(Idx(4), Idx(5)), (Idx(5), Idx(6))], return_type: None, clauses: [], attr_args: [], param_defaults: [], block: Idx(0) }
signature_entries:
  param_defaults: (Idx(3), Idx(1))
"#;
    assert_eq!(signature.dump(), expected);
}

#[test]
fn a_methods_default_and_its_code_name_the_parameter_after_a_lost_one() {
    let src = concat!(
        "record R { }\n",
        "impl R { function void m([y], number n = 1,\n",
        "  ...rest) { log.info(n) } }\n",
    );
    let codes = [Code::S108, Code::S068];
    let method = lowered("lib/a.lr", src, true, &codes);
    let expected = r#"root: b0
params:
  l0 (<missing>)
  l1 (n)
  l2 (<missing>)
locals:
  l0: Local { name: Name(<missing>), origin: LostParam { names: [Name("y")] } }
  l1: Local { name: Name("n"), origin: Param }
  l2: Local { name: Name(<missing>), origin: LostParam { names: [Name("rest")] } }
blocks:
  b0: Block { stmts: [Idx(0)], role: Unused }
stmts:
  s0: Expr(Idx(3))
exprs:
  e0: Path(Path { segments: [Name("log")] })
  e1: Field { base: Idx(0), name: Name("info"), optional: false }
  e2: Path(Path { segments: [Name("n")] })
  e3: Call { callee: Idx(1), type_args: [], args: [CallArg { name: None, value: Idx(2) }] }
"#;
    assert_eq!(method.block.dump(), expected);
    let expected = r#"root: b0
params:
  l0 (<missing>): t1
  l1 (n): t2
  l2 (<missing>): t3
returns: t0
locals:
  l0: Local { name: Name(<missing>), origin: LostParam { names: [Name("y")] } }
  l1: Local { name: Name("n"), origin: Param }
  l2: Local { name: Name(<missing>), origin: LostParam { names: [Name("rest")] } }
blocks:
  b0: Block { stmts: [], role: Unused }
exprs:
  e0: Lit(Number(1))
types:
  t0: Named { path: Path { segments: [Name("void")] }, args: [] }
  t1: Missing
  t2: Named { path: Path { segments: [Name("number")] }, args: [] }
  t3: Missing
signature_entries:
  param_defaults: (Idx(1), Idx(0))
"#;
    assert_eq!(method.signature.dump(), expected);
}

#[test]
fn a_tags_check_is_on_the_parameter_after_a_lost_one() {
    let src = "tag T({ id }: Props, @check(min(1)) number n,\n  ...rest)\n";
    let codes = [Code::S108, Code::S068];
    let tag = lowered("db/a.lr", src, false, &codes);
    let expected = r#"root: b0
params:
  l0 (<missing>)
  l1 (n)
  l2 (<missing>)
locals:
  l0: Local { name: Name(<missing>), origin: LostParam { names: [Name("id")] } }
  l1: Local { name: Name("n"), origin: Param }
  l2: Local { name: Name(<missing>), origin: LostParam { names: [Name("rest")] } }
blocks:
  b0: Block { stmts: [], role: Unused }
"#;
    assert_eq!(tag.block.dump(), expected);
    let expected = r#"root: b0
params:
  l0 (<missing>): t0
  l1 (n): t1
  l2 (<missing>): t2
locals:
  l0: Local { name: Name(<missing>), origin: LostParam { names: [Name("id")] } }
  l1: Local { name: Name("n"), origin: Param }
  l2: Local { name: Name(<missing>), origin: LostParam { names: [Name("rest")] } }
blocks:
  b0: Block { stmts: [], role: Unused }
exprs:
  e0: Path(Path { segments: [Name("min")] })
  e1: Lit(Number(1))
  e2: Call { callee: Idx(0), type_args: [], args: [CallArg { name: None, value: Idx(1) }] }
types:
  t0: Missing
  t1: Named { path: Path { segments: [Name("number")] }, args: [] }
  t2: Missing
signature_entries:
  param_attr_args: MemberAttrArgs { member: Idx(1), attr: Name("check"), args: Some([CallArg { name: None, value: Idx(2) }]) }
"#;
    assert_eq!(tag.signature.dump(), expected);
}

#[test]
fn a_union_cases_attribute_is_on_the_field_after_a_lost_one() {
    let src = "union Shape = Square | Circle({ x }, @named(\"r\") number r,\n  [y]) | type R\n";
    let codes = [Code::S108, Code::S108];
    let union = lowered("lib/a.lr", src, false, &codes);
    let expected = r#"root: b0
member ()
member (<missing>: t0, r: t1, <missing>: t2)
member t3
blocks:
  b0: Block { stmts: [], role: Unused }
exprs:
  e0: Lit(String("r"))
types:
  t0: Missing
  t1: Named { path: Path { segments: [Name("number")] }, args: [] }
  t2: Missing
  t3: Named { path: Path { segments: [Name("R")] }, args: [] }
signature_entries:
  union_attr_args: UnionAttrArgs { member: 1, field: Some(1), attr: Name("named"), args: Some([CallArg { name: None, value: Idx(0) }]) }
"#;
    assert_eq!(union.signature.dump(), expected);
}

/// A parameter written as a function, `void each({ x }, number n)`, is one parameter with a
/// function type, and there a lost one is a type like the others: a missing one, at its place.
#[test]
fn a_parameter_written_as_a_function_has_a_missing_type_where_it_lost_one() {
    let src = concat!(
        "function void f(void each({ x }, number n),\n",
        "  void last(number m, void deep([y]))) { }\n",
    );
    let codes = [Code::S108, Code::S108];
    let function = lowered("lib/a.lr", src, false, &codes);
    let expected = r#"root: b0
params:
  l0 (each): t4
  l1 (last): t10
returns: t0
locals:
  l0: Local { name: Name("each"), origin: Param }
  l1: Local { name: Name("last"), origin: Param }
blocks:
  b0: Block { stmts: [], role: Unused }
types:
  t0: Named { path: Path { segments: [Name("void")] }, args: [] }
  t1: Named { path: Path { segments: [Name("void")] }, args: [] }
  t2: Missing
  t3: Named { path: Path { segments: [Name("number")] }, args: [] }
  t4: Function { params: [Idx(2), Idx(3)], ret: Idx(1) }
  t5: Named { path: Path { segments: [Name("void")] }, args: [] }
  t6: Named { path: Path { segments: [Name("number")] }, args: [] }
  t7: Named { path: Path { segments: [Name("void")] }, args: [] }
  t8: Missing
  t9: Function { params: [Idx(8)], ret: Idx(7) }
  t10: Function { params: [Idx(6), Idx(9)], ret: Idx(5) }
"#;
    assert_eq!(function.signature.dump(), expected);
}
