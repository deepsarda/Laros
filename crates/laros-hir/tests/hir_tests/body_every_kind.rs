//! A body with one of each: every operator, assignment, kind of value and timer, with the whole
//! body it lowers to (Compiler → 10. The front end → Bodies). Type checking and the later stages
//! read an operator or a kind from here and from nowhere else, so one lowered as another would
//! compile to code that does something else.

use laros_diagnostics::{BodyNode, messages::S094};
use laros_hir::{Body, BodyDiagnostic, BodyOwner, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::lower_body_alone;
use crate::fp;
use crate::same_lines::assert_same_lines;

/// The block body of the one declaration of `src`.
#[track_caller]
fn lowered(path: &str, src: &str) -> Body {
    let file = fp(path);
    let parsed = parse_file(&file, src);
    assert_eq!(parsed.errors(), &[]);
    assert_eq!(parsed.syntax().text(), src);
    let (tree, map) = lower_item_tree(&file, &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
    lower_body_alone(&owner).0
}

/// The block body of the one declaration of `src`, printed whole.
#[track_caller]
fn body_of(path: &str, src: &str) -> String {
    lowered(path, src).dump()
}

/// Every operator of Expressions, an operand of each side by its own name, so two swapped
/// operands show as two swapped operators do.
#[test]
fn every_operator_is_lowered_as_itself() {
    let src = concat!(
        "function void f(number a, number b, boolean p, boolean q, Row? row) {\n",
        "  keep(a * b, a / b, a % b, a + b, a - b)\n",
        "  keep(a < b, a <= b, a > b, a >= b, a == b, a != b)\n",
        "  keep(p && q, p || q, row ?? a)\n",
        "  keep(!p, -a, load()?)\n",
        "  keep(row.size, row?.size, row[a], row is Row)\n",
        "}\n",
    );
    let body = r#"root: b0
params:
  l0 (a)
  l1 (b)
  l2 (p)
  l3 (q)
  l4 (row)
locals:
  l0: Local { name: Name("a"), origin: Param }
  l1: Local { name: Name("b"), origin: Param }
  l2: Local { name: Name("p"), origin: Param }
  l3: Local { name: Name("q"), origin: Param }
  l4: Local { name: Name("row"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0), Idx(1), Idx(2), Idx(3), Idx(4)], role: Unused }
stmts:
  s0: Expr(Idx(16))
  s1: Expr(Idx(36))
  s2: Expr(Idx(47))
  s3: Expr(Idx(56))
  s4: Expr(Idx(67))
exprs:
  e0: Path(Path { segments: [Name("keep")] })
  e1: Path(Path { segments: [Name("a")] })
  e2: Path(Path { segments: [Name("b")] })
  e3: Binary { op: Mul, lhs: Idx(1), rhs: Idx(2) }
  e4: Path(Path { segments: [Name("a")] })
  e5: Path(Path { segments: [Name("b")] })
  e6: Binary { op: Div, lhs: Idx(4), rhs: Idx(5) }
  e7: Path(Path { segments: [Name("a")] })
  e8: Path(Path { segments: [Name("b")] })
  e9: Binary { op: Rem, lhs: Idx(7), rhs: Idx(8) }
  e10: Path(Path { segments: [Name("a")] })
  e11: Path(Path { segments: [Name("b")] })
  e12: Binary { op: Add, lhs: Idx(10), rhs: Idx(11) }
  e13: Path(Path { segments: [Name("a")] })
  e14: Path(Path { segments: [Name("b")] })
  e15: Binary { op: Sub, lhs: Idx(13), rhs: Idx(14) }
  e16: Call { callee: Idx(0), type_args: [], args: [CallArg { name: None, value: Idx(3) }, CallArg { name: None, value: Idx(6) }, CallArg { name: None, value: Idx(9) }, CallArg { name: None, value: Idx(12) }, CallArg { name: None, value: Idx(15) }] }
  e17: Path(Path { segments: [Name("keep")] })
  e18: Path(Path { segments: [Name("a")] })
  e19: Path(Path { segments: [Name("b")] })
  e20: Binary { op: Lt, lhs: Idx(18), rhs: Idx(19) }
  e21: Path(Path { segments: [Name("a")] })
  e22: Path(Path { segments: [Name("b")] })
  e23: Binary { op: Le, lhs: Idx(21), rhs: Idx(22) }
  e24: Path(Path { segments: [Name("a")] })
  e25: Path(Path { segments: [Name("b")] })
  e26: Binary { op: Gt, lhs: Idx(24), rhs: Idx(25) }
  e27: Path(Path { segments: [Name("a")] })
  e28: Path(Path { segments: [Name("b")] })
  e29: Binary { op: Ge, lhs: Idx(27), rhs: Idx(28) }
  e30: Path(Path { segments: [Name("a")] })
  e31: Path(Path { segments: [Name("b")] })
  e32: Binary { op: Eq, lhs: Idx(30), rhs: Idx(31) }
  e33: Path(Path { segments: [Name("a")] })
  e34: Path(Path { segments: [Name("b")] })
  e35: Binary { op: Ne, lhs: Idx(33), rhs: Idx(34) }
  e36: Call { callee: Idx(17), type_args: [], args: [CallArg { name: None, value: Idx(20) }, CallArg { name: None, value: Idx(23) }, CallArg { name: None, value: Idx(26) }, CallArg { name: None, value: Idx(29) }, CallArg { name: None, value: Idx(32) }, CallArg { name: None, value: Idx(35) }] }
  e37: Path(Path { segments: [Name("keep")] })
  e38: Path(Path { segments: [Name("p")] })
  e39: Path(Path { segments: [Name("q")] })
  e40: Binary { op: And, lhs: Idx(38), rhs: Idx(39) }
  e41: Path(Path { segments: [Name("p")] })
  e42: Path(Path { segments: [Name("q")] })
  e43: Binary { op: Or, lhs: Idx(41), rhs: Idx(42) }
  e44: Path(Path { segments: [Name("row")] })
  e45: Path(Path { segments: [Name("a")] })
  e46: Binary { op: Nullish, lhs: Idx(44), rhs: Idx(45) }
  e47: Call { callee: Idx(37), type_args: [], args: [CallArg { name: None, value: Idx(40) }, CallArg { name: None, value: Idx(43) }, CallArg { name: None, value: Idx(46) }] }
  e48: Path(Path { segments: [Name("keep")] })
  e49: Path(Path { segments: [Name("p")] })
  e50: Unary { op: Not, operand: Idx(49) }
  e51: Path(Path { segments: [Name("a")] })
  e52: Unary { op: Neg, operand: Idx(51) }
  e53: Path(Path { segments: [Name("load")] })
  e54: Call { callee: Idx(53), type_args: [], args: [] }
  e55: Try(Idx(54))
  e56: Call { callee: Idx(48), type_args: [], args: [CallArg { name: None, value: Idx(50) }, CallArg { name: None, value: Idx(52) }, CallArg { name: None, value: Idx(55) }] }
  e57: Path(Path { segments: [Name("keep")] })
  e58: Path(Path { segments: [Name("row")] })
  e59: Field { base: Idx(58), name: Name("size"), optional: false }
  e60: Path(Path { segments: [Name("row")] })
  e61: Field { base: Idx(60), name: Name("size"), optional: true }
  e62: Path(Path { segments: [Name("row")] })
  e63: Path(Path { segments: [Name("a")] })
  e64: Index { base: Idx(62), index: Idx(63) }
  e65: Path(Path { segments: [Name("row")] })
  e66: Is { value: Idx(65), target: Idx(0) }
  e67: Call { callee: Idx(57), type_args: [], args: [CallArg { name: None, value: Idx(59) }, CallArg { name: None, value: Idx(61) }, CallArg { name: None, value: Idx(64) }, CallArg { name: None, value: Idx(66) }] }
types:
  t0: Named { path: Path { segments: [Name("Row")] }, args: [] }
"#;
    assert_same_lines!(body_of("lib/a.lr", src), body);
}

/// Each kind of value a component declares, then a function of it with each assignment and each
/// timer. Every value and every assignment has a number of its own.
#[test]
fn every_kind_of_value_assignment_and_timer_is_lowered_as_itself() {
    let src = concat!(
        "component C() {\n",
        "  number fixed = 1\n",
        "  mut number count = 2\n",
        "  derived number orders = await load()\n",
        "  source Instant now = sources.clock(every: 1m)\n",
        "  url mut number page = 3\n",
        "  url mut Link? next\n",
        "  local mut string? theme = null\n",
        "  function void change() {\n",
        "    count = 4\n",
        "    count += 5\n",
        "    count -= 6\n",
        "    count *= 7\n",
        "    count /= 8\n",
        "    count %= 9\n",
        "    after(5s) { }\n",
        "    every(2m) { }\n",
        "    everyFrame(number dt) { }\n",
        "  }\n",
        "}\n",
    );
    let body = r#"root: b4
locals:
  l0: Local { name: Name("fixed"), origin: Value(Const) }
  l1: Local { name: Name("count"), origin: Value(Mut) }
  l2: Local { name: Name("orders"), origin: Value(Derived) }
  l3: Local { name: Name("now"), origin: Value(Source) }
  l4: Local { name: Name("page"), origin: Value(UrlMut) }
  l5: Local { name: Name("next"), origin: Value(UrlMut) }
  l6: Local { name: Name("theme"), origin: Value(LocalMut) }
  l7: Local { name: Name("change"), origin: Function }
  l8: Local { name: Name("dt"), origin: Param }
blocks:
  b0: Block { stmts: [], role: Unused }
  b1: Block { stmts: [], role: Unused }
  b2: Block { stmts: [], role: Unused }
  b3: Block { stmts: [Idx(7), Idx(8), Idx(9), Idx(10), Idx(11), Idx(12), Idx(13), Idx(14), Idx(15)], role: Unused }
  b4: Block { stmts: [Idx(0), Idx(1), Idx(2), Idx(3), Idx(4), Idx(5), Idx(6), Idx(16)], role: Markup }
stmts:
  s0: Value { attr_args: [], kind: Const, ty: Idx(0), local: Idx(0), init: Some(Idx(0)) }
  s1: Value { attr_args: [], kind: Mut, ty: Idx(1), local: Idx(1), init: Some(Idx(1)) }
  s2: Value { attr_args: [], kind: Derived, ty: Idx(2), local: Idx(2), init: Some(Idx(4)) }
  s3: Value { attr_args: [], kind: Source, ty: Idx(3), local: Idx(3), init: Some(Idx(8)) }
  s4: Value { attr_args: [], kind: UrlMut, ty: Idx(4), local: Idx(4), init: Some(Idx(9)) }
  s5: Value { attr_args: [], kind: UrlMut, ty: Idx(6), local: Idx(5), init: None }
  s6: Value { attr_args: [], kind: LocalMut, ty: Idx(8), local: Idx(6), init: Some(Idx(10)) }
  s7: Assign { target: Idx(11), op: Assign, value: Idx(12) }
  s8: Assign { target: Idx(13), op: AddAssign, value: Idx(14) }
  s9: Assign { target: Idx(15), op: SubAssign, value: Idx(16) }
  s10: Assign { target: Idx(17), op: MulAssign, value: Idx(18) }
  s11: Assign { target: Idx(19), op: DivAssign, value: Idx(20) }
  s12: Assign { target: Idx(21), op: RemAssign, value: Idx(22) }
  s13: Expr(Idx(24))
  s14: Expr(Idx(26))
  s15: Expr(Idx(27))
  s16: Function(Idx(0))
exprs:
  e0: Lit(Number(1))
  e1: Lit(Number(2))
  e2: Path(Path { segments: [Name("load")] })
  e3: Call { callee: Idx(2), type_args: [], args: [] }
  e4: Unary { op: Await, operand: Idx(3) }
  e5: Path(Path { segments: [Name("sources")] })
  e6: Field { base: Idx(5), name: Name("clock"), optional: false }
  e7: Lit(Duration { value: 1, unit: M })
  e8: Call { callee: Idx(6), type_args: [], args: [CallArg { name: Some(Name("every")), value: Idx(7) }] }
  e9: Lit(Number(3))
  e10: Null
  e11: Path(Path { segments: [Name("count")] })
  e12: Lit(Number(4))
  e13: Path(Path { segments: [Name("count")] })
  e14: Lit(Number(5))
  e15: Path(Path { segments: [Name("count")] })
  e16: Lit(Number(6))
  e17: Path(Path { segments: [Name("count")] })
  e18: Lit(Number(7))
  e19: Path(Path { segments: [Name("count")] })
  e20: Lit(Number(8))
  e21: Path(Path { segments: [Name("count")] })
  e22: Lit(Number(9))
  e23: Lit(Duration { value: 5, unit: S })
  e24: Timer { kind: After, arg: Some(Idx(23)), param: None, block: Idx(0) }
  e25: Lit(Duration { value: 2, unit: M })
  e26: Timer { kind: Every, arg: Some(Idx(25)), param: None, block: Idx(1) }
  e27: Timer { kind: EveryFrame, arg: None, param: Some((Idx(8), Idx(10))), block: Idx(2) }
types:
  t0: Named { path: Path { segments: [Name("number")] }, args: [] }
  t1: Named { path: Path { segments: [Name("number")] }, args: [] }
  t2: Named { path: Path { segments: [Name("number")] }, args: [] }
  t3: Named { path: Path { segments: [Name("Instant")] }, args: [] }
  t4: Named { path: Path { segments: [Name("number")] }, args: [] }
  t5: Named { path: Path { segments: [Name("Link")] }, args: [] }
  t6: Nullable(Idx(5))
  t7: Named { path: Path { segments: [Name("string")] }, args: [] }
  t8: Nullable(Idx(7))
  t9: Named { path: Path { segments: [Name("void")] }, args: [] }
  t10: Named { path: Path { segments: [Name("number")] }, args: [] }
inner:
  in0: InnerBody { name: Some(Name("change")), local: Some(Idx(7)), origin: NestedFunction { is_void: true }, type_params: [], params: [], return_type: Some(Idx(9)), clauses: [], attr_args: [], param_defaults: [], block: Idx(3) }
"#;
    assert_same_lines!(body_of("lib/c.component.lr", src), body);
}

/// Alone, and behind each of the words that take a `:`.
#[test]
fn every_kind_of_attribute_is_lowered_as_itself() {
    let src = concat!(
        "component C(boolean done, number level, void save()) {\n",
        "  <button title=\"a\" class:done=@{done} style:opacity=@{level} on:click=@{save}>b</button>\n",
        "}\n",
    );
    let body = r#"root: b0
params:
  l0 (done)
  l1 (level)
  l2 (save)
locals:
  l0: Local { name: Name("done"), origin: Param }
  l1: Local { name: Name("level"), origin: Param }
  l2: Local { name: Name("save"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0)], role: Markup }
stmts:
  s0: Markup(Idx(0))
exprs:
  e0: Path(Path { segments: [Name("done")] })
  e1: Path(Path { segments: [Name("level")] })
  e2: Path(Path { segments: [Name("save")] })
elements:
  el0: Element { tag: Name("button"), is_component: false, has_closing_tag: true, attrs: [Attr { prefix: Plain, name: Name("title"), value: Text("a") }, Attr { prefix: Class, name: Name("done"), value: Value(Idx(0)) }, Attr { prefix: Style, name: Name("opacity"), value: Value(Idx(1)) }, Attr { prefix: On, name: Name("click"), value: Value(Idx(2)) }], children: [Text("b")] }
"#;
    assert_same_lines!(body_of("lib/c.component.lr", src), body);
}

/// No variable can be made in `() => open = true`, so the body says which assignments are all that a lambda
/// does. In a block one can be, whatever else stands there.
#[test]
fn an_assignment_that_is_all_a_lambda_does_is_told_from_those_in_a_block() {
    let src = concat!(
        "function void f() {\n",
        "  run(() => open = true)\n",
        "  run(() => { open = false; count = 1 })\n",
        "  run(() => count += 2)\n",
        "}\n",
    );
    let body = r#"root: b3
blocks:
  b0: Block { stmts: [Idx(0)], role: Lambda }
  b1: Block { stmts: [Idx(2), Idx(3)], role: Lambda }
  b2: Block { stmts: [Idx(5)], role: Lambda }
  b3: Block { stmts: [Idx(1), Idx(4), Idx(6)], role: Unused }
stmts:
  s0: Assign { target: Idx(1), op: Assign, value: Idx(2) }
  s1: Expr(Idx(4))
  s2: Assign { target: Idx(6), op: Assign, value: Idx(7) }
  s3: Assign { target: Idx(8), op: Assign, value: Idx(9) }
  s4: Expr(Idx(11))
  s5: Assign { target: Idx(13), op: AddAssign, value: Idx(14) }
  s6: Expr(Idx(16))
exprs:
  e0: Path(Path { segments: [Name("run")] })
  e1: Path(Path { segments: [Name("open")] })
  e2: Lit(Bool(true))
  e3: Lambda(Idx(0))
  e4: Call { callee: Idx(0), type_args: [], args: [CallArg { name: None, value: Idx(3) }] }
  e5: Path(Path { segments: [Name("run")] })
  e6: Path(Path { segments: [Name("open")] })
  e7: Lit(Bool(false))
  e8: Path(Path { segments: [Name("count")] })
  e9: Lit(Number(1))
  e10: Lambda(Idx(1))
  e11: Call { callee: Idx(5), type_args: [], args: [CallArg { name: None, value: Idx(10) }] }
  e12: Path(Path { segments: [Name("run")] })
  e13: Path(Path { segments: [Name("count")] })
  e14: Lit(Number(2))
  e15: Lambda(Idx(2))
  e16: Call { callee: Idx(12), type_args: [], args: [CallArg { name: None, value: Idx(15) }] }
inner:
  in0: InnerBody { name: None, local: None, origin: Lambda, type_params: [], params: [], return_type: None, clauses: [], attr_args: [], param_defaults: [], block: Idx(0) }
  in1: InnerBody { name: None, local: None, origin: Lambda, type_params: [], params: [], return_type: None, clauses: [], attr_args: [], param_defaults: [], block: Idx(1) }
  in2: InnerBody { name: None, local: None, origin: Lambda, type_params: [], params: [], return_type: None, clauses: [], attr_args: [], param_defaults: [], block: Idx(2) }
all_that_a_lambda_does: s0, s5
"#;
    assert_same_lines!(body_of("lib/a.lr", src), body);
}

/// `in0.0` is the first type parameter of the function that the line `in0` is about. Lowering finds no error
/// there itself, so this one is put in by hand.
#[test]
fn an_error_at_a_type_parameter_of_a_function_inside_names_it_as_the_functions_own_line_does() {
    let src = "function void f() {\n  function T same<T>(T a) { return a }\n}\n";
    let mut body = lowered("lib/a.lr", src);
    body.diagnostics.push(BodyDiagnostic {
        message: S094::If {}.into(),
        node: BodyNode::TypeParam {
            function: 0,
            param: 0,
        },
    });
    let printed = r#"root: b1
locals:
  l0: Local { name: Name("same"), origin: Function }
  l1: Local { name: Name("a"), origin: Param }
blocks:
  b0: Block { stmts: [Idx(0)], role: Value }
  b1: Block { stmts: [Idx(1)], role: Unused }
stmts:
  s0: Return(Some(Idx(0)))
  s1: Function(Idx(0))
exprs:
  e0: Path(Path { segments: [Name("a")] })
types:
  t0: Named { path: Path { segments: [Name("T")] }, args: [] }
  t1: Named { path: Path { segments: [Name("T")] }, args: [] }
inner:
  in0: InnerBody { name: Some(Name("same")), local: Some(Idx(0)), origin: NestedFunction { is_void: false }, type_params: [Name("T")], params: [(Idx(1), Idx(1))], return_type: Some(Idx(0)), clauses: [], attr_args: [], param_defaults: [], block: Idx(0) }
diagnostics:
  S094 at in0.0: []
"#;
    assert_same_lines!(body.dump(), printed);
}
