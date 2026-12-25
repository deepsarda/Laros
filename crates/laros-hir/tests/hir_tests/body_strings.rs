//! Exhaustive tests for string & markup lowering in `Body`: multi-line `"""` dedent (`S030`),
//! escapes, blank lines, trailing spaces, CRLF, interpolation, `BAD_STRING` text preservation
//! (`S006`), markup `\@` escaping, and `<pre>` whitespace preservation.

use laros_base::Name;
use laros_diagnostics::{Anchor, Arg, Code, NoteId};
use laros_hir::{
    Attr, AttrPrefix, AttrValue, BodyOwner, Expr, Literal, MarkupChild, Stmt, StrPart, lower_body,
    lower_item_tree,
};
use laros_syntax::parse_file;

use crate::{fp, render_diag_fix, render_diag_message, syntax_range};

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
    let p = parse_file(&fp("lib/ml.lr"), valid_src);
    assert_eq!(p.errors(), &[]);
    let (tree, smap) = lower_item_tree(&fp("lib/ml.lr"), &p.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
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
    assert_eq!(
        body.exprs[eid],
        Expr::Path(laros_hir::Path::single(Name::new("name")))
    );
    assert_eq!(parts[2], StrPart::Text(String::from("!")));

    // CRLF multi-line string produces the exact same decoded LF string.
    let crlf_src = valid_src.replace('\n', "\r\n");
    let p_crlf = parse_file(&fp("lib/ml.lr"), &crlf_src);
    assert_eq!(p_crlf.errors(), &[]);
    let (t_crlf, sm_crlf) = lower_item_tree(&fp("lib/ml.lr"), &p_crlf.syntax());
    let d_crlf = sm_crlf
        .item_ptr(&t_crlf.items[0].key)
        .unwrap()
        .to_node(&p_crlf.syntax());
    let (body_crlf, _) = lower_body(&BodyOwner::cast(d_crlf.clone()).expect("a declaration"));
    assert_eq!(body, body_crlf);

    // Error cases: text on the opening line (S030), text before the closing delimiter (S063), and
    // a string unclosed at the end of the file (no cascading S030 or S063).
    let open_err = "string a = \"\"\"hello\n  world\n  \"\"\"\n";
    let p_open = parse_file(&fp("lib/open.lr"), open_err);
    let (t_open, sm_open) = lower_item_tree(&fp("lib/open.lr"), &p_open.syntax());
    let (b_open, _) = lower_body(
        &BodyOwner::cast(
            sm_open
                .item_ptr(&t_open.items[0].key)
                .unwrap()
                .to_node(&p_open.syntax()),
        )
        .expect("a declaration"),
    );
    assert_eq!(b_open.diagnostics.len(), 1);
    assert_eq!(b_open.diagnostics[0].code, Code::S030);
    assert_eq!(
        render_diag_message(b_open.diagnostics[0].code, &b_open.diagnostics[0].args),
        "text follows the opening \"\"\" on its line, and a \"\"\" string starts on the next line"
    );
    assert_eq!(
        render_diag_fix(b_open.diagnostics[0].code, &b_open.diagnostics[0].args),
        "Move the text to the line below the \"\"\"."
    );

    let close_err = "string b = \"\"\"\n  hello\n  world\"\"\"\n";
    let p_close = parse_file(&fp("lib/close.lr"), close_err);
    let (t_close, sm_close) = lower_item_tree(&fp("lib/close.lr"), &p_close.syntax());
    let (b_close, _) = lower_body(
        &BodyOwner::cast(
            sm_close
                .item_ptr(&t_close.items[0].key)
                .unwrap()
                .to_node(&p_close.syntax()),
        )
        .expect("a declaration"),
    );
    assert_eq!(b_close.diagnostics.len(), 1);
    assert_eq!(b_close.diagnostics[0].code, Code::S063);
    assert_eq!(
        render_diag_message(b_close.diagnostics[0].code, &b_close.diagnostics[0].args),
        "text precedes the closing \"\"\" on its line, and a \"\"\" closing delimiter starts its line"
    );
    assert_eq!(
        render_diag_fix(b_close.diagnostics[0].code, &b_close.diagnostics[0].args),
        "Put the closing \"\"\" on its own line."
    );

    let unclosed_eof = "string c = \"\"\"\n  unterminated";
    let p_eof = parse_file(&fp("lib/eof.lr"), unclosed_eof);
    // The one error is the opening `"""`'s: it's never closed. The message quotes the
    // delimiter itself, the same three bytes it points at, and the fix closes it on a line of
    // its own.
    let opening = laros_base::TextRange::new(11.into(), 14.into());
    assert_eq!(&unclosed_eof[opening], "\"\"\"");
    let eof_errors: Vec<_> = p_eof
        .errors()
        .iter()
        .map(|e| (e.code, syntax_range(e), e.args.to_vec()))
        .collect();
    assert_eq!(
        eof_errors,
        vec![(
            Code::S021,
            opening,
            vec![
                Arg::Quote(Anchor::Syntax {
                    file: fp("lib/eof.lr"),
                    range: opening,
                }),
                Arg::Note(NoteId::CloseMultilineString, Box::new([])),
            ],
        )]
    );
    assert_eq!(
        render_diag_fix(p_eof.errors()[0].code, &p_eof.errors()[0].args),
        "Close it with `\"\"\"` on its own line."
    );
    let (t_eof, sm_eof) = lower_item_tree(&fp("lib/eof.lr"), &p_eof.syntax());
    let (b_eof, _) = lower_body(
        &BodyOwner::cast(
            sm_eof
                .item_ptr(&t_eof.items[0].key)
                .unwrap()
                .to_node(&p_eof.syntax()),
        )
        .expect("a declaration"),
    );
    assert_eq!(
        b_eof.diagnostics,
        vec![],
        "unclosed triple-quoted string at EOF must not cascade S030 or S063"
    );
}

#[test]
fn an_escaped_at_sign_in_markup_and_the_whitespace_of_code_in_a_nested_pre() {
    let src = concat!(
        "component Snippet() {\n",
        "  <div>\n",
        "    <p title=\"\\@{x}\">\\@if</p>\n",
        "    <pre><code>\n",
        "  indented\n",
        "</code></pre>\n",
        "  </div>\n",
        "}\n",
    );
    let p = parse_file(&fp("components/snippet.component.lr"), src);
    assert_eq!(p.errors(), &[]);
    let (tree, smap) = lower_item_tree(&fp("components/snippet.component.lr"), &p.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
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

#[test]
fn bad_single_and_backtick_strings_preserve_decoded_text_with_s006() {
    let src = "function void badStrs() {\n  string a = 'hello'\n  string b = `world`\n}\n";
    let p = parse_file(&fp("lib/bad-str.lr"), src);
    assert_eq!(
        p.errors().iter().map(|e| e.code).collect::<Vec<_>>(),
        vec![Code::S006, Code::S006]
    );
    let (tree, smap) = lower_item_tree(&fp("lib/bad-str.lr"), &p.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&p.syntax());
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    assert_eq!(body.diagnostics, vec![]);
    assert_eq!(
        body.exprs.iter().map(|(_, e)| e).collect::<Vec<_>>(),
        vec![
            &Expr::Lit(Literal::String(String::from("hello"))),
            &Expr::Lit(Literal::String(String::from("world"))),
        ]
    );
}
