//! Exhaustive tests for `Body` lowering: literals, percent decoding, negative patterns,
//! invalid binary operators, string-keyed config entries, multi-line `"""` dedent (`S030`),
//! markup escaping (`@@`), and `<pre>` whitespace preservation.

use laros_base::Name;
use laros_diagnostics::Code;
use laros_hir::{
    Attr, AttrPrefix, AttrValue, BinaryOp, Expr, ItemKind, Literal, MarkupChild, NumberBits, Pat,
    Path, Stmt, StrPart, decode_percent_token, lower_body, lower_item_tree, normalize_markup_text,
};
use laros_syntax::parse_file;

use crate::{fp, render_diag_message};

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
    let p = parse_file(src);
    let (tree, smap) = lower_item_tree(&fp("lib/strings.lr"), &p.syntax());

    // `list` dedents to `"  - milk\n  - eggs"` with 0 diagnostics.
    let list_decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (list_body, _) = lower_body(ItemKind::Constant, &list_decl, false);
    assert_eq!(list_body.diagnostics, vec![]);
    assert_eq!(
        list_body.exprs.iter().map(|(_, e)| e).collect::<Vec<_>>(),
        vec![&Expr::Lit(Literal::String(String::from(
            "  - milk\n  - eggs"
        )))]
    );

    // `bad` mixes spaces and tab -> emits exact S030.
    let bad_decl = smap
        .item_ptr(&tree.items[1].key)
        .unwrap()
        .to_node(&p.syntax());
    let (bad_body, _) = lower_body(ItemKind::Constant, &bad_decl, false);
    assert_eq!(bad_body.diagnostics.len(), 1);
    assert_eq!(bad_body.diagnostics[0].code, Code::S030);
    assert_eq!(
        render_diag_message(bad_body.diagnostics[0].code, &bad_body.diagnostics[0].args),
        "line 3 of this string is indented with a tab, and line 2 with spaces, so they share no indentation"
    );

    // `Failed( => raise` -> `Pat::Case { path: Failed, args: [Pat::Missing] }`.
    let fn_decl = smap
        .item_ptr(&tree.items[2].key)
        .unwrap()
        .to_node(&p.syntax());
    let (fn_body, _) = lower_body(ItemKind::Function, &fn_decl, true);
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

    // Markup whitespace table (`docs/design.md:10968-10975`) + `<pre>` verbatim rule.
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
    let p = parse_file(src);
    assert_eq!(p.errors(), &[]);
    let (tree, smap) = lower_item_tree(&fp("lib/pct.lr"), &p.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (body, _) = lower_body(ItemKind::Function, &decl, false);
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
    let p = parse_file(fn_src);
    let (tree, smap) = lower_item_tree(&fp("lib/ops.lr"), &p.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (body, _) = lower_body(ItemKind::Function, &decl, !p.errors().is_empty());

    let bin_ops: Vec<BinaryOp> = body
        .exprs
        .iter()
        .filter_map(|(_, e)| {
            if let Expr::Binary { op, .. } = e {
                Some(*op)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(bin_ops, vec![BinaryOp::Invalid]);

    let pats: Vec<&Pat> = body.pats.iter().map(|(_, pat)| pat).collect();
    assert_eq!(
        pats,
        vec![
            &Pat::Lit(Literal::Number(NumberBits::from_f64(-5.0))),
            &Pat::Wildcard,
        ]
    );

    // 3. String-keyed config entries: `"app-name": myConst`.
    let cfg_src = concat!(
        "string myConst = \"Laros\"\n",
        "config {\n",
        "  \"app-name\": myConst\n",
        "}\n",
    );
    let pc = parse_file(cfg_src);
    assert_eq!(pc.errors(), &[]);
    let (ct, csmap) = lower_item_tree(&fp("app.config.lr"), &pc.syntax());
    let cfg_decl = csmap
        .item_ptr(&ct.items[1].key)
        .unwrap()
        .to_node(&pc.syntax());
    let (cfg_body, _) = lower_body(ItemKind::Config, &cfg_decl, false);
    assert_eq!(cfg_body.diagnostics, vec![]);
    let root_stmts = &cfg_body.blocks[cfg_body.root].stmts;
    assert_eq!(root_stmts.len(), 1);
    let Stmt::Expr(eid) = &cfg_body.stmts[root_stmts[0]] else {
        panic!(
            "expected config entry expr stmt, got {:?}",
            cfg_body.stmts[root_stmts[0]]
        );
    };
    assert_eq!(
        cfg_body.exprs[*eid],
        Expr::Path(Path::single(Name::new("myConst")))
    );
}

#[test]
fn multiline_strings_escapes_blank_lines_trailing_spaces_crlf_interp_and_errors() {
    // Escapes (\n, \t, \r), whitespace-only blank line, trailing spaces preserved, CRLF, interpolation.
    let valid_src = concat!(
        "function void f(string name) {\n",
        "  string escapes = \"\"\"\n",
        "    a\\nb\\tc\\rd\n",
        "  \"\"\"\n",
        "  string blanks = \"\"\"\n",
        "    first  \n",
        "      \n",
        "    second\n",
        "  \"\"\"\n",
        "  string interp = \"\"\"\n",
        "    hello ${name}!\n",
        "  \"\"\"\n",
        "}\n",
    );
    let p = parse_file(valid_src);
    assert_eq!(p.errors(), &[]);
    let (tree, smap) = lower_item_tree(&fp("lib/ml.lr"), &p.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (body, _) = lower_body(ItemKind::Function, &decl, false);
    assert_eq!(body.diagnostics, vec![]);

    let stmts = &body.blocks[body.root].stmts;
    assert_eq!(stmts.len(), 3);
    let init_expr = |idx: usize| -> &Expr {
        let Stmt::Value {
            init: Some(eid), ..
        } = &body.stmts[stmts[idx]]
        else {
            panic!(
                "expected Value stmt at {idx}, got {:?}",
                body.stmts[stmts[idx]]
            );
        };
        &body.exprs[*eid]
    };
    assert_eq!(
        init_expr(0),
        &Expr::Lit(Literal::String(String::from("  a\nb\tc\rd")))
    );
    assert_eq!(
        init_expr(1),
        &Expr::Lit(Literal::String(String::from("  first  \n\n  second")))
    );
    let Expr::Str { parts, tag } = init_expr(2) else {
        panic!("expected Expr::Str, got {:?}", init_expr(2));
    };
    assert_eq!(tag, &None);
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[0], StrPart::Text(String::from("  hello ")));
    let StrPart::Interp(eid) = parts[1] else {
        panic!("expected Interp part, got {:?}", parts[1]);
    };
    assert_eq!(body.exprs[eid], Expr::Path(Path::single(Name::new("name"))));
    assert_eq!(parts[2], StrPart::Text(String::from("!")));

    // CRLF multi-line string produces the exact same decoded LF string.
    let crlf_src = valid_src.replace('\n', "\r\n");
    let p_crlf = parse_file(&crlf_src);
    assert_eq!(p_crlf.errors(), &[]);
    let (t_crlf, sm_crlf) = lower_item_tree(&fp("lib/ml.lr"), &p_crlf.syntax());
    let d_crlf = sm_crlf
        .item_ptr(&t_crlf.items[0].key)
        .unwrap()
        .to_node(&p_crlf.syntax());
    let (body_crlf, _) = lower_body(ItemKind::Function, &d_crlf, false);
    assert_eq!(body, body_crlf);

    // Error cases: text on opening line (S030), text on closing line (S030), unclosed at EOF (NO cascading S030).
    let open_err = "string a = \"\"\"hello\n  world\n  \"\"\"\n";
    let p_open = parse_file(open_err);
    let (t_open, sm_open) = lower_item_tree(&fp("lib/open.lr"), &p_open.syntax());
    let (b_open, _) = lower_body(
        ItemKind::Constant,
        &sm_open
            .item_ptr(&t_open.items[0].key)
            .unwrap()
            .to_node(&p_open.syntax()),
        false,
    );
    assert_eq!(b_open.diagnostics.len(), 1);
    assert_eq!(b_open.diagnostics[0].code, Code::S030);

    let close_err = "string b = \"\"\"\n  hello\n  world\"\"\"\n";
    let p_close = parse_file(close_err);
    let (t_close, sm_close) = lower_item_tree(&fp("lib/close.lr"), &p_close.syntax());
    let (b_close, _) = lower_body(
        ItemKind::Constant,
        &sm_close
            .item_ptr(&t_close.items[0].key)
            .unwrap()
            .to_node(&p_close.syntax()),
        false,
    );
    assert_eq!(b_close.diagnostics.len(), 1);
    assert_eq!(b_close.diagnostics[0].code, Code::S030);

    let unclosed_eof = "string c = \"\"\"\n  unterminated";
    let p_eof = parse_file(unclosed_eof);
    assert!(
        !p_eof.errors().is_empty(),
        "lexer should report unclosed string"
    );
    let (t_eof, sm_eof) = lower_item_tree(&fp("lib/eof.lr"), &p_eof.syntax());
    let (b_eof, _) = lower_body(
        ItemKind::Constant,
        &sm_eof
            .item_ptr(&t_eof.items[0].key)
            .unwrap()
            .to_node(&p_eof.syntax()),
        true,
    );
    assert_eq!(
        b_eof.diagnostics,
        vec![],
        "unclosed triple-quoted string at EOF must not cascade S030"
    );
}

#[test]
fn markup_double_at_unescaping_and_nested_pre_code_whitespace() {
    let src = concat!(
        "component Snippet() {\n",
        "  <div>\n",
        "    <p title=\"@@{x}\">@@if</p>\n",
        "    <pre><code>\n",
        "  indented\n",
        "</code></pre>\n",
        "  </div>\n",
        "}\n",
    );
    let p = parse_file(src);
    assert_eq!(p.errors(), &[]);
    let (tree, smap) = lower_item_tree(&fp("components/snippet.component.lr"), &p.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (body, _) = lower_body(ItemKind::Component, &decl, false);
    assert_eq!(body.diagnostics, vec![]);

    let p_el = body
        .elements
        .iter()
        .find(|(_, el)| el.tag == Name::new("p"))
        .map(|(_, el)| el)
        .expect("<p> element");
    assert_eq!(
        p_el.attrs,
        vec![Attr {
            prefix: AttrPrefix::Plain,
            name: Name::new("title"),
            value: AttrValue::Text(String::from("@{x}")),
        }]
    );
    assert_eq!(p_el.children, vec![MarkupChild::Text(String::from("@if"))]);

    let code_el = body
        .elements
        .iter()
        .find(|(_, el)| el.tag == Name::new("code"))
        .map(|(_, el)| el)
        .expect("<code> element");
    assert_eq!(
        code_el.children,
        vec![MarkupChild::Text(String::from("\n  indented\n"))]
    );
}
