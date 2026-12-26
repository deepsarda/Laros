//! Exhaustive tests for `Body` lowering: literals, percent decoding, negative patterns,
//! invalid binary/unary operators, string-keyed config entries, and markup whitespace helpers.

use laros_base::Name;
use laros_diagnostics::{Code, words::Place};
use laros_hir::{
    BodyOwner, ElseBranch, Expr, Literal, MarkupChild, NumberBits, Pat, Path, Stmt,
    decode_percent_token, lower_body, lower_item_tree, normalize_markup_text,
};
use laros_syntax::parse_file;

use crate::{fp, of_word, says, shown_errors, syntax_range};

/// A syntax error: its code, the bytes it points at, its message and its help.
type Shown = (Code, std::ops::Range<usize>, String, String);

/// Every syntax error of `parsed`.
fn errors_at(parsed: &laros_syntax::Parse) -> Vec<Shown> {
    shown_errors(parsed)
        .iter()
        .map(|e| {
            let range = syntax_range(e);
            let (code, message, help) = says(&e.message);
            let range = range.start().into()..range.end().into();
            (code, range, message, help)
        })
        .collect()
}

/// The error at the one `sign` of `src`, which Laros doesn't have at `place`.
fn no_sign(src: &str, sign: &str, place: Place) -> Shown {
    let (code, message, help) = of_word(sign, place);
    (code, at(src, sign), message, help)
}

/// The bytes of the one `needle` in `src`.
fn at(src: &str, needle: &str) -> std::ops::Range<usize> {
    let mut found = src.match_indices(needle);
    let (start, _) = found
        .next()
        .unwrap_or_else(|| panic!("`{needle}` not in input"));
    assert!(found.next().is_none(), "`{needle}` is in the input twice");
    start..start + needle.len()
}

#[test]
fn multiline_string_dedent_markup_whitespace_and_broken_match_pat() {
    let src = concat!(
        "string list = \"\"\"\n",
        "    - milk\n",
        "    - eggs\n",
        "  \"\"\"\n",
        "string bad = \"\"\"\n",
        "  line1\n",
        "\tline2\n",
        "  \"\"\"\n",
        "function void f(number x) {\n",
        "  match (x) {\n",
        "    Failed( => raise\n",
        "  }\n",
        "}\n",
    );
    let p = parse_file(&fp("lib/strings.lr"), src);
    let (tree, smap) = lower_item_tree(&fp("lib/strings.lr"), &p.syntax());

    // `list` dedents to `"  - milk\n  - eggs"` with 0 diagnostics.
    let list_decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (list_body, _) = lower_body(&BodyOwner::cast(list_decl.clone()).expect("a declaration"));
    assert_eq!(list_body.diagnostics, vec![]);
    assert_eq!(
        list_body.exprs.iter().map(|(_, e)| e).collect::<Vec<_>>(),
        vec![&Expr::Lit(Literal::String(String::from(
            "  - milk\n  - eggs"
        )))]
    );

    // `bad` indents one line with spaces and the next with a tab. That's the syntax's error (`S064`), and
    // lowering has none.
    let bad_decl = smap
        .item_ptr(&tree.items[1].key)
        .unwrap()
        .to_node(&p.syntax());
    let (bad_body, _) = lower_body(&BodyOwner::cast(bad_decl.clone()).expect("a declaration"));
    assert_eq!(bad_body.diagnostics, vec![]);
    assert_eq!(
        bad_body.exprs.iter().map(|(_, e)| e).collect::<Vec<_>>(),
        vec![&Expr::Lit(Literal::String(String::from(
            "  line1\n\tline2"
        )))]
    );

    // `Failed( => raise` -> `Pat::Case { path: Failed, args: [Pat::Missing] }`.
    let fn_decl = smap
        .item_ptr(&tree.items[2].key)
        .unwrap()
        .to_node(&p.syntax());
    let (fn_body, _) = lower_body(&BodyOwner::cast(fn_decl.clone()).expect("a declaration"));
    let pats: Vec<&Pat> = fn_body.pats.iter().map(|(_, pat)| pat).collect();
    assert_eq!(
        pats,
        vec![
            &Pat::Missing,
            &Pat::Case {
                path: Path::single(Name::new("Failed")),
                args: vec![fn_body.pats.iter().next().unwrap().0],
            },
        ]
    );

    // Markup → Text → Whitespace in text, its table, and `<pre>`'s text kept as written.
    assert_eq!(
        normalize_markup_text("Total: ", true, true, false).as_deref(),
        Some("Total: ")
    );
    assert_eq!(
        normalize_markup_text("\n  One\n", true, true, false).as_deref(),
        Some("One")
    );
    assert_eq!(
        normalize_markup_text("\n  ", false, false, false).as_deref(),
        Some(" ")
    );
    assert_eq!(
        normalize_markup_text(" ", true, true, false).as_deref(),
        Some(" ")
    );
    assert_eq!(
        normalize_markup_text("Total:\n", true, true, false).as_deref(),
        Some("Total:")
    );
    assert_eq!(
        normalize_markup_text("\n  code()\n  line2\n", true, true, true).as_deref(),
        Some("  code()\n  line2\n")
    );
}

#[test]
fn percent_literals_decode_to_exact_numeric_values() {
    assert_eq!(decode_percent_token("40pct"), NumberBits::from_f64(40.0));
    assert_eq!(decode_percent_token("12.5pct"), NumberBits::from_f64(12.5));
    assert_eq!(
        decode_percent_token("1_000.25pct"),
        NumberBits::from_f64(1000.25)
    );

    let src = concat!(
        "function void pcts() {\n",
        "  Percent a = 40pct\n",
        "  Percent b = 12.5pct\n",
        "}\n",
    );
    let p = parse_file(&fp("lib/pct.lr"), src);
    assert_eq!(p.errors(), &[]);
    let (tree, smap) = lower_item_tree(&fp("lib/pct.lr"), &p.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    assert_eq!(body.diagnostics, vec![]);
    assert_eq!(
        body.exprs.iter().map(|(_, e)| e).collect::<Vec<_>>(),
        vec![
            &Expr::Lit(Literal::Percent(NumberBits::from_f64(40.0))),
            &Expr::Lit(Literal::Percent(NumberBits::from_f64(12.5))),
        ]
    );
}

#[test]
fn negative_literal_pattern_invalid_binary_op_and_string_keyed_config() {
    // 1. Negative literal pattern `-5` -> `Pat::Lit(Literal::Number(-5.0))`.
    // 2. Refused shift operator `a << b` -> `BinaryOp::Invalid`.
    let fn_src = concat!(
        "function number check(number a, number b) {\n",
        "  number shifted = a << b\n",
        "  return match (a) {\n",
        "    -5 => 0\n",
        "    _  => shifted\n",
        "  }\n",
        "}\n",
    );
    let p = parse_file(&fp("lib/ops.lr"), fn_src);
    // `<<` is JavaScript's shift operator, which Laros doesn't have.
    assert_eq!(errors_at(&p), [no_sign(fn_src, "<<", Place::Between)]);
    let (tree, smap) = lower_item_tree(&fp("lib/ops.lr"), &p.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    assert_eq!(body.diagnostics, vec![]);
    assert_eq!(
        body.dump(),
        concat!(
            "root: b0\n",
            "params:\n",
            "  l0 (a)\n",
            "  l1 (b)\n",
            "locals:\n",
            "  l0: Local { name: Name(\"a\"), origin: Param }\n",
            "  l1: Local { name: Name(\"b\"), origin: Param }\n",
            "  l2: Local { name: Name(\"shifted\"), origin: Value(Const) }\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0), Idx(1)], role: Value }\n",
            "stmts:\n",
            "  s0: Value { attr_args: [], kind: Const, ty: Idx(0), local: Idx(2), init: Some(Idx(2)) }\n",
            "  s1: Return(Some(Idx(6)))\n",
            "exprs:\n",
            "  e0: Path(Path { segments: [Name(\"a\")] })\n",
            "  e1: Path(Path { segments: [Name(\"b\")] })\n",
            "  e2: Binary { op: Invalid, lhs: Idx(0), rhs: Idx(1) }\n",
            "  e3: Path(Path { segments: [Name(\"a\")] })\n",
            "  e4: Lit(Number(0))\n",
            "  e5: Path(Path { segments: [Name(\"shifted\")] })\n",
            "  e6: Match { value: Idx(3), arms: [MatchArm { pat: Idx(0), body: Expr(Idx(4)) }, MatchArm { pat: Idx(1), body: Expr(Idx(5)) }], role: Value }\n",
            "pats:\n",
            "  p0: Lit(Number(-5))\n",
            "  p1: Wildcard\n",
            // `shifted`'s type. The parameters' are the signature body's.
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"number\")] }, args: [] }\n",
        )
    );

    // 3. String-keyed config entries: `"app-name": myConst`.
    let cfg_src = concat!("config {\n", "  \"app-name\": myConst\n", "}\n",);
    let pc = parse_file(&fp("app.config.lr"), cfg_src);
    assert_eq!(pc.errors(), &[]);
    let (ct, csmap) = lower_item_tree(&fp("app.config.lr"), &pc.syntax());
    let cfg_decl = csmap
        .item_ptr(&ct.items[0].key)
        .unwrap()
        .to_node(&pc.syntax());
    let (cfg_body, _) = lower_body(&BodyOwner::cast(cfg_decl.clone()).expect("a declaration"));
    assert_eq!(cfg_body.diagnostics, vec![]);
    assert_eq!(
        cfg_body.dump(),
        concat!(
            "root: b0\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0)], role: Unused }\n",
            "stmts:\n",
            "  s0: Setting { key: Text(\"app-name\"), value: Some(Idx(0)), nested: [] }\n",
            "exprs:\n",
            "  e0: Path(Path { segments: [Name(\"myConst\")] })\n",
        )
    );
}

#[test]
fn refused_unary_operators_lower_to_unary_op_invalid() {
    let src = concat!(
        "function number badUnary(number x) {\n",
        "  number a = ~x\n",
        "  number b = ++x\n",
        "  return a + b\n",
        "}\n",
    );
    let p = parse_file(&fp("lib/bad-unary.lr"), src);
    // `~` is JavaScript's bitwise NOT, and a prefix `++` its increment.
    assert_eq!(
        errors_at(&p),
        [
            no_sign(src, "~", Place::Before),
            no_sign(src, "++", Place::Behind)
        ]
    );
    let (tree, smap) = lower_item_tree(&fp("lib/bad-unary.lr"), &p.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    assert_eq!(body.diagnostics, vec![]);
    assert_eq!(
        body.dump(),
        concat!(
            "root: b0\n",
            "params:\n",
            "  l0 (x)\n",
            "locals:\n",
            "  l0: Local { name: Name(\"x\"), origin: Param }\n",
            "  l1: Local { name: Name(\"a\"), origin: Value(Const) }\n",
            "  l2: Local { name: Name(\"b\"), origin: Value(Const) }\n",
            "blocks:\n",
            "  b0: Block { stmts: [Idx(0), Idx(1), Idx(2)], role: Value }\n",
            "stmts:\n",
            "  s0: Value { attr_args: [], kind: Const, ty: Idx(0), local: Idx(1), init: Some(Idx(1)) }\n",
            "  s1: Value { attr_args: [], kind: Const, ty: Idx(1), local: Idx(2), init: Some(Idx(3)) }\n",
            "  s2: Return(Some(Idx(6)))\n",
            "exprs:\n",
            "  e0: Path(Path { segments: [Name(\"x\")] })\n",
            "  e1: Unary { op: Invalid, operand: Idx(0) }\n",
            "  e2: Path(Path { segments: [Name(\"x\")] })\n",
            "  e3: Unary { op: Invalid, operand: Idx(2) }\n",
            "  e4: Path(Path { segments: [Name(\"a\")] })\n",
            "  e5: Path(Path { segments: [Name(\"b\")] })\n",
            "  e6: Binary { op: Add, lhs: Idx(4), rhs: Idx(5) }\n",
            // `a`'s type and `b`'s. The parameter's is the signature body's.
            "types:\n",
            "  t0: Named { path: Path { segments: [Name(\"number\")] }, args: [] }\n",
            "  t1: Named { path: Path { segments: [Name(\"number\")] }, args: [] }\n",
        )
    );
}

#[test]
fn markup_else_if_blocks_pair_into_one_if_chain() {
    let path = fp("components/c.component.lr");
    let src = concat!(
        "component C(boolean a, boolean b) {\n",
        "  <div>@if (a) { <b>1</b> } else if (b) { <i>2</i> } else { <u>3</u> }</div>\n",
        "}\n",
    );
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let item = &tree.items[0];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    assert_eq!(body.diagnostics, vec![]);

    // The tag a markup block shows, by its block.
    let shows = |block: laros_hir::BlockId| -> Vec<&str> {
        body.blocks[block]
            .stmts
            .iter()
            .map(|&s| {
                let Stmt::Markup(el) = body.stmts[s] else {
                    panic!("a block that shows no tag");
                };
                body.elements[el].tag.as_str()
            })
            .collect()
    };
    let path = |e: laros_hir::ExprId| body.exprs[e].clone();
    let div = body
        .elements
        .iter()
        .find(|(_, el)| el.tag == Name::new("div"))
        .map(|(_, el)| el)
        .unwrap();
    let [MarkupChild::Stmt(outer)] = div.children[..] else {
        panic!("the div holds one `@if`: {:?}", div.children);
    };
    let Stmt::If {
        cond,
        then_block,
        else_branch: Some(ElseBranch::ElseIf(inner)),
    } = body.stmts[outer]
    else {
        panic!(
            "`@if (a)` continues with `else if`: {:?}",
            body.stmts[outer]
        );
    };
    assert_eq!(path(cond), Expr::Path(Path::single(Name::new("a"))));
    assert_eq!(shows(then_block), ["b"]);
    let Stmt::If {
        cond,
        then_block,
        else_branch: Some(ElseBranch::Block(last)),
    } = body.stmts[inner]
    else {
        panic!("`else if (b)` ends with `else`: {:?}", body.stmts[inner]);
    };
    assert_eq!(path(cond), Expr::Path(Path::single(Name::new("b"))));
    assert_eq!(shows(then_block), ["i"]);
    assert_eq!(shows(last), ["u"]);
    // Nothing else stands in the body: the chain is one statement, inside the div.
    assert_eq!(body.stmts.len(), 6);
    assert_eq!(body.elements.len(), 4);
}
