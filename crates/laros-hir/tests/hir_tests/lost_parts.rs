//! What an error lost among the parts of something stays in the body as one with no name and no value, in
//! written order: "Among a call's arguments, a record's fields, a map's entries, a list's items and a tag's
//! attributes, it leaves one with no name and no value, so type checking doesn't say that what was lost
//! there is missing" (Compiler → 10. The front end → Bodies, its table). Each body here is printed whole,
//! with a lost part first, in the middle and last. A comma too many leaves none, and a list that lacks its
//! closing bracket has one more.

use laros_diagnostics::Code;
use laros_hir::{BodyOwner, lower_item_tree};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, lower_signature_alone};
use crate::same_lines::assert_same_lines;
use crate::{fp, shown_errors, syntax_range, unmarked};

/// The first declaration of `marked`. At each `«…»` stands a syntax error with the code of `codes` for it,
/// and there's no other error.
#[track_caller]
fn declaration_of(path: &str, marked: &str, codes: &[Code]) -> BodyOwner {
    let (src, places) = unmarked(marked);
    let parsed = parse_file(&fp(path), &src);
    assert_eq!(parsed.syntax().text(), src.as_str());
    let shown = shown_errors(&parsed);
    let errors: Vec<_> = (shown.iter())
        .map(|error| (error.code(), syntax_range(error).into()))
        .collect();
    let expected: Vec<_> = codes.iter().copied().zip(places).collect();
    assert_eq!(errors, expected, "{src}");
    let (tree, map) = lower_item_tree(&fp(path), &parsed.syntax());
    let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
    BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration")
}

/// The block body of that declaration, printed whole.
#[track_caller]
fn body_of(path: &str, marked: &str, codes: &[Code]) -> String {
    let owner = declaration_of(path, marked, codes);
    lower_body_alone(&owner).0.dump()
}

/// The block body of `owner` and then its signature body, printed whole.
fn both_bodies(owner: &BodyOwner) -> String {
    let [block, signature] = [lower_body_alone(owner), lower_signature_alone(owner)];
    format!("{}{}", block.0.dump(), signature.0.dump())
}

/// The `2` below the `1` lacks its comma, so it's lost too, and the `3` behind it isn't. In
/// the last call the `*` is lost, behind a comma too many.
#[test]
fn a_lost_argument_of_a_call_has_no_name_and_no_value() {
    let marked = concat!(
        "function void f() {\n",
        "  three(«...»rest, 1, two: 2)\n",
        "  three(1, «...»rest, two: 2)\n",
        "  three(1, two: 2, «...»rest)\n",
        "  three(1«»\n",
        "    2, 3)\n",
        "  three(1,«, *» \"b\")\n",
        "}\n",
    );
    let body = r#"root: b0
blocks:
  b0: Block { stmts: [Idx(0), Idx(1), Idx(2), Idx(3), Idx(4)], role: Unused }
stmts:
  s0: Expr(Idx(4))
  s1: Expr(Idx(9))
  s2: Expr(Idx(14))
  s3: Expr(Idx(19))
  s4: Expr(Idx(24))
exprs:
  e0: Path(Path { segments: [Name("three")] })
  e1: Missing
  e2: Lit(Number(1))
  e3: Lit(Number(2))
  e4: Call { callee: Idx(0), type_args: [], args: [CallArg { name: Some(Name(<missing>)), value: Idx(1) }, CallArg { name: None, value: Idx(2) }, CallArg { name: Some(Name("two")), value: Idx(3) }] }
  e5: Path(Path { segments: [Name("three")] })
  e6: Lit(Number(1))
  e7: Missing
  e8: Lit(Number(2))
  e9: Call { callee: Idx(5), type_args: [], args: [CallArg { name: None, value: Idx(6) }, CallArg { name: Some(Name(<missing>)), value: Idx(7) }, CallArg { name: Some(Name("two")), value: Idx(8) }] }
  e10: Path(Path { segments: [Name("three")] })
  e11: Lit(Number(1))
  e12: Lit(Number(2))
  e13: Missing
  e14: Call { callee: Idx(10), type_args: [], args: [CallArg { name: None, value: Idx(11) }, CallArg { name: Some(Name("two")), value: Idx(12) }, CallArg { name: Some(Name(<missing>)), value: Idx(13) }] }
  e15: Path(Path { segments: [Name("three")] })
  e16: Lit(Number(1))
  e17: Missing
  e18: Lit(Number(3))
  e19: Call { callee: Idx(15), type_args: [], args: [CallArg { name: None, value: Idx(16) }, CallArg { name: Some(Name(<missing>)), value: Idx(17) }, CallArg { name: None, value: Idx(18) }] }
  e20: Path(Path { segments: [Name("three")] })
  e21: Lit(Number(1))
  e22: Missing
  e23: Lit(String("b"))
  e24: Call { callee: Idx(20), type_args: [], args: [CallArg { name: None, value: Idx(21) }, CallArg { name: Some(Name(<missing>)), value: Idx(22) }, CallArg { name: None, value: Idx(23) }] }
"#;
    assert_same_lines!(
        body_of(
            "lib/a.lr",
            marked,
            &[Code::S159, Code::S159, Code::S159, Code::S020, Code::S020]
        ),
        body
    );
}

/// The same for the attribute above a function.
#[test]
fn a_lost_argument_of_an_attribute_has_no_name_and_no_value() {
    let marked = concat!(
        "component C() {\n",
        "  @limit(«...»rest, per: 1m)\n",
        "  function void save() { }\n",
        "}\n",
    );
    let body = r#"root: b1
locals:
  l0: Local { name: Name("save"), origin: Function }
blocks:
  b0: Block { stmts: [], role: Unused }
  b1: Block { stmts: [Idx(0)], role: Markup }
stmts:
  s0: Function(Idx(0))
exprs:
  e0: Missing
  e1: Lit(Duration { value: 1, unit: M })
types:
  t0: Named { path: Path { segments: [Name("void")] }, args: [] }
inner:
  in0: InnerBody { name: Some(Name("save")), local: Some(Idx(0)), origin: NestedFunction { is_void: true }, type_params: [], params: [], return_type: Some(Idx(0)), clauses: [], attr_args: [AttrArgs { attr: Name("limit"), args: Some([CallArg { name: Some(Name(<missing>)), value: Idx(0) }, CallArg { name: Some(Name("per")), value: Idx(1) }]) }], param_defaults: [], block: Idx(0) }
"#;
    assert_same_lines!(body_of("lib/c.component.lr", marked, &[Code::S159]), body);
}

/// With its type in front, and without.
#[test]
fn a_lost_field_of_a_record_has_no_name_and_no_value() {
    let marked = concat!(
        "function void f() {\n",
        "  save(Todo { «...»todo, done: true })\n",
        "  save(Todo { id: 1, «...»todo, done: true })\n",
        "  save({ id: 1, «...»todo })\n",
        "}\n",
    );
    let body = r#"root: b0
blocks:
  b0: Block { stmts: [Idx(0), Idx(1), Idx(2)], role: Unused }
stmts:
  s0: Expr(Idx(4))
  s1: Expr(Idx(10))
  s2: Expr(Idx(15))
exprs:
  e0: Path(Path { segments: [Name("save")] })
  e1: Missing
  e2: Lit(Bool(true))
  e3: Record { ty: Idx(0), fields: [(Name(<missing>), Idx(1)), (Name("done"), Idx(2))] }
  e4: Call { callee: Idx(0), type_args: [], args: [CallArg { name: None, value: Idx(3) }] }
  e5: Path(Path { segments: [Name("save")] })
  e6: Lit(Number(1))
  e7: Missing
  e8: Lit(Bool(true))
  e9: Record { ty: Idx(1), fields: [(Name("id"), Idx(6)), (Name(<missing>), Idx(7)), (Name("done"), Idx(8))] }
  e10: Call { callee: Idx(5), type_args: [], args: [CallArg { name: None, value: Idx(9) }] }
  e11: Path(Path { segments: [Name("save")] })
  e12: Lit(Number(1))
  e13: Missing
  e14: Map([(Name(Name("id")), Idx(12)), (Name(Name(<missing>)), Idx(13))])
  e15: Call { callee: Idx(11), type_args: [], args: [CallArg { name: None, value: Idx(14) }] }
types:
  t0: Named { path: Path { segments: [Name("Todo")] }, args: [] }
  t1: Named { path: Path { segments: [Name("Todo")] }, args: [] }
"#;
    assert_same_lines!(body_of("lib/a.lr", marked, &[Code::S159; 3]), body);
}

#[test]
fn a_lost_entry_of_a_map_has_no_key_and_no_value() {
    let marked = concat!(
        "function void f() {\n",
        "  save({ «...»rest, \"a\": 1 })\n",
        "  save({ \"a\": 1, «...»rest, \"b\": 2 })\n",
        "  save({ \"a\": 1, «...»rest })\n",
        "}\n",
    );
    let body = r#"root: b0
blocks:
  b0: Block { stmts: [Idx(0), Idx(1), Idx(2)], role: Unused }
stmts:
  s0: Expr(Idx(5))
  s1: Expr(Idx(13))
  s2: Expr(Idx(19))
exprs:
  e0: Path(Path { segments: [Name("save")] })
  e1: Missing
  e2: Lit(String("a"))
  e3: Lit(Number(1))
  e4: Map([(Name(Name(<missing>)), Idx(1)), (Value(Idx(2)), Idx(3))])
  e5: Call { callee: Idx(0), type_args: [], args: [CallArg { name: None, value: Idx(4) }] }
  e6: Path(Path { segments: [Name("save")] })
  e7: Lit(String("a"))
  e8: Lit(Number(1))
  e9: Missing
  e10: Lit(String("b"))
  e11: Lit(Number(2))
  e12: Map([(Value(Idx(7)), Idx(8)), (Name(Name(<missing>)), Idx(9)), (Value(Idx(10)), Idx(11))])
  e13: Call { callee: Idx(6), type_args: [], args: [CallArg { name: None, value: Idx(12) }] }
  e14: Path(Path { segments: [Name("save")] })
  e15: Lit(String("a"))
  e16: Lit(Number(1))
  e17: Missing
  e18: Map([(Value(Idx(15)), Idx(16)), (Name(Name(<missing>)), Idx(17))])
  e19: Call { callee: Idx(14), type_args: [], args: [CallArg { name: None, value: Idx(18) }] }
"#;
    assert_same_lines!(body_of("lib/a.lr", marked, &[Code::S159; 3]), body);
}

#[test]
fn a_lost_item_of_a_list_has_no_value() {
    let marked = concat!(
        "function void f() {\n",
        "  save([«...»rest, 1])\n",
        "  save([1, «...»rest, 2])\n",
        "  save([1, «...»rest])\n",
        "}\n",
    );
    let body = r#"root: b0
blocks:
  b0: Block { stmts: [Idx(0), Idx(1), Idx(2)], role: Unused }
stmts:
  s0: Expr(Idx(4))
  s1: Expr(Idx(10))
  s2: Expr(Idx(15))
exprs:
  e0: Path(Path { segments: [Name("save")] })
  e1: Missing
  e2: Lit(Number(1))
  e3: List([Idx(1), Idx(2)])
  e4: Call { callee: Idx(0), type_args: [], args: [CallArg { name: None, value: Idx(3) }] }
  e5: Path(Path { segments: [Name("save")] })
  e6: Lit(Number(1))
  e7: Missing
  e8: Lit(Number(2))
  e9: List([Idx(6), Idx(7), Idx(8)])
  e10: Call { callee: Idx(5), type_args: [], args: [CallArg { name: None, value: Idx(9) }] }
  e11: Path(Path { segments: [Name("save")] })
  e12: Lit(Number(1))
  e13: Missing
  e14: List([Idx(12), Idx(13)])
  e15: Call { callee: Idx(11), type_args: [], args: [CallArg { name: None, value: Idx(14) }] }
"#;
    assert_same_lines!(body_of("lib/a.lr", marked, &[Code::S159; 3]), body);
}

#[test]
fn a_lost_attribute_of_a_tag_has_no_name_and_no_value() {
    let marked = concat!(
        "component C() {\n",
        "  <Row «{...todo}» count=@{1} />\n",
        "  <Row count=@{1} «{...todo}» name=\"a\" />\n",
        "  <Row count=@{1} «{...todo}» />\n",
        "}\n",
    );
    let body = r#"root: b0
blocks:
  b0: Block { stmts: [Idx(0), Idx(1), Idx(2)], role: Markup }
stmts:
  s0: Markup(Idx(0))
  s1: Markup(Idx(1))
  s2: Markup(Idx(2))
exprs:
  e0: Lit(Number(1))
  e1: Lit(Number(1))
  e2: Lit(Number(1))
elements:
  el0: Element { tag: Name("Row"), is_component: true, has_closing_tag: false, attrs: [Attr { prefix: Plain, name: Name(<missing>), value: Missing }, Attr { prefix: Plain, name: Name("count"), value: Value(Idx(0)) }], children: [] }
  el1: Element { tag: Name("Row"), is_component: true, has_closing_tag: false, attrs: [Attr { prefix: Plain, name: Name("count"), value: Value(Idx(1)) }, Attr { prefix: Plain, name: Name(<missing>), value: Missing }, Attr { prefix: Plain, name: Name("name"), value: Text("a") }], children: [] }
  el2: Element { tag: Name("Row"), is_component: true, has_closing_tag: false, attrs: [Attr { prefix: Plain, name: Name("count"), value: Value(Idx(2)) }, Attr { prefix: Plain, name: Name(<missing>), value: Missing }], children: [] }
"#;
    assert_same_lines!(
        body_of("lib/c.component.lr", marked, &[Code::S159; 3]),
        body
    );
}

/// Nothing was lost at a comma too many, so the bodies are those of the code without it.
#[test]
fn a_comma_too_many_leaves_no_mark() {
    let in_a_function = [
        r#"save(1,«,» "b")"#,
        r#"save(«,»1, "b")"#,
        r#"save(1, "b",«,»)"#,
        "save(«,»)",
        "save([1,«,» 2])",
        "save({ a: 1,«,» b: 2 })",
        r#"save({ "a": 1,«,» "b": 2 })"#,
        r#"save(Todo { title: "x",«,» done: true })"#,
        "match (shape) { Circle(r,«,» s) => { } }",
    ];
    let in_a_component = [
        ("@limit(5,«,» per: 1m)\n  function void f() { }", Code::S020),
        (r#"<Row a="1"«,» b="2" />"#, Code::S078),
    ];
    let declarations = [
        "function void f(number a,«,» number b) { }",
        "function void f(Map<string,«,» number> a) { }",
        "@limit(5,«,» per: 1m)\nfunction void f() { }",
    ];
    let functions =
        in_a_function.map(|line| (format!("function void f() {{ {line} }}"), Code::S020));
    let components =
        in_a_component.map(|(line, code)| (format!("component C() {{\n  {line}\n}}"), code));
    let declarations = declarations.map(|text| (text.to_owned(), Code::S020));
    for (marked, code) in functions.into_iter().chain(components).chain(declarations) {
        let without = marked.replace("«,»", "");
        let [found, expected] = [(&marked, &[code][..]), (&without, &[])]
            .map(|(text, codes)| both_bodies(&declaration_of("lib/c.component.lr", text, codes)));
        assert_same_lines!(found, expected, "{marked}");
    }
}

/// What stands behind a bracket or a quote that's left open may have been more parts, so the body is that of
/// the same list with something lost at its end.
#[test]
fn a_list_with_no_closing_bracket_has_one_more_lost_part() {
    let function = |line: &str| format!("function void f() {{\n  {line}\n}}\n");
    let component = |line: &str| format!("component C() {{\n  {line}\n}}\n");
    let limited = |line: &str| format!("{line}\nfunction void f() {{ }}\n");
    let config = |line: &str| format!("config {{\n  {line}\n}}\n");
    for (path, cut, code, lost) in [
        (
            "lib/a.lr",
            function(r#"save(1, «"»abc, 2)"#),
            Code::S007,
            function(r#"save(1, "abc, 2)", «...»rest)"#),
        ),
        (
            "lib/a.lr",
            function(r#"save«(»1, save("a", 2, 3)"#),
            Code::S021,
            function(r#"save(1, save("a", 2, 3), «...»rest)"#),
        ),
        (
            "lib/a.lr",
            function(r#"Todo { title: «"»abc, count: 2 }"#),
            Code::S007,
            function(r#"Todo { title: "abc, count: 2 }", «...»rest }"#),
        ),
        (
            "lib/a.lr",
            function(r#"x = [1, «"»abc, 2]"#),
            Code::S007,
            function(r#"x = [1, "abc, 2]", «...»rest]"#),
        ),
        (
            "lib/a.lr",
            function(r#"x = { "a": 1, "b": «"»abc, c: 2 }"#),
            Code::S007,
            function(r#"x = { "a": 1, "b": "abc, c: 2 }", «...»rest }"#),
        ),
        (
            "lib/a.component.lr",
            component(r#"<Row a="1" b=«"»2 c=3 />"#),
            Code::S021,
            component(r#"<Row a="1" b="2 c=3 />" «{...rest}» />"#),
        ),
        (
            "lib/a.lr",
            limited(r#"@limit(5, per: «"»1m)"#),
            Code::S007,
            limited(r#"@limit(5, per: "1m)", «...»rest)"#),
        ),
        (
            "app.config.lr",
            config(r#"storage: Memory(limit: «"»128MB)"#),
            Code::S007,
            config(r#"storage: Memory(limit: "128MB)", «...»rest)"#),
        ),
    ] {
        let [found, expected] = [(&cut, code), (&lost, Code::S159)]
            .map(|(text, code)| both_bodies(&declaration_of(path, text, &[code])));
        assert_same_lines!(found, expected, "{cut}");
    }
}
