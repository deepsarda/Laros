//! Lowering a recovered tree adds nothing the user didn't write (Compiler → 10. The front end →
//! Bodies, its table and "A failing case"; Compiler → 12. Diagnostics → What stops a flood of
//! follow-on errors): an error node gives no field, entry or arm of its own, and a broken pattern is
//! `Pat::Missing` where it stands. The syntax errors' full text is asserted by the parser's
//! tests of the same inputs; here they're asserted by code and range, so the lowering is
//! checked against exactly one error.

use std::ops::Range;

use laros_base::{Idx, Name};
use laros_diagnostics::Code;
use laros_hir::{
    Body, BodyOwner, CallArg, EnvEntry, Expr, HeadEntry, Item, Literal, MatchArm, MatchArmBody,
    NumberBits, Pat, Path, Stmt, lower_body, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::{fp, syntax_range};

/// The first item of `src` and its body, with the syntax errors by code and range.
fn lower_first(path: &str, src: &str) -> (Item, Body, Vec<(Code, Range<usize>)>) {
    let parsed = parse_file(&fp(path), src);
    let errors = parsed
        .errors()
        .iter()
        .map(|e| {
            (
                e.code,
                syntax_range(e).start().into()..syntax_range(e).end().into(),
            )
        })
        .collect();
    let (tree, smap) = lower_item_tree(&fp(path), &parsed.syntax());
    let item = tree.items[0].clone();
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    (item, body, errors)
}

/// The range of the `nth` occurrence of `needle` in `src`.
fn at(src: &str, needle: &str, nth: usize) -> Range<usize> {
    let start = src
        .match_indices(needle)
        .nth(nth)
        .unwrap_or_else(|| panic!("`{needle}` #{nth} not in input"))
        .0;
    start..start + needle.len()
}

fn exprs(body: &Body) -> Vec<Expr> {
    body.exprs.iter().map(|(_, e)| e.clone()).collect()
}

#[test]
fn a_stray_token_in_a_record_literal_gives_no_field() {
    let src = "function void f() {\n  User u = User { + }\n}\n";
    let (_, body, errors) = lower_first("lib/a.lr", src);
    assert_eq!(errors, [(Code::S020, at(src, "+", 0))]);
    // `User u` is t0 and the literal's `User` is t1.
    assert_eq!(
        exprs(&body),
        [Expr::Record {
            ty: Idx::from_raw(1),
            fields: vec![],
        }]
    );
}

#[test]
fn a_stray_token_after_a_record_literal_field_keeps_only_that_field() {
    let src = "function void f() {\n  User u = User { name: \"a\", + }\n}\n";
    let (_, body, errors) = lower_first("lib/a.lr", src);
    assert_eq!(errors, [(Code::S020, at(src, "+", 0))]);
    assert_eq!(
        exprs(&body),
        [
            Expr::Lit(Literal::String("a".into())),
            Expr::Record {
                ty: Idx::from_raw(1),
                fields: vec![(Name::new("name"), Idx::from_raw(0))],
            },
        ]
    );
}

#[test]
fn a_stray_token_in_a_head_block_gives_no_entry() {
    let src = "page P() {\n  head { + }\n  <p>x</p>\n}\n";
    let (_, body, errors) = lower_first("pages/page.lr", src);
    assert_eq!(errors, [(Code::S020, at(src, "+", 0))]);
    let heads: Vec<&Vec<HeadEntry>> = body
        .stmts
        .iter()
        .filter_map(|(_, s)| {
            if let Stmt::Head(entries) = s {
                Some(entries)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(heads, [&Vec::<HeadEntry>::new()]);
}

/// `HeadEntry = FieldInit | identifier Call`: a value that is neither, a bare `title`, a
/// number or a member's call, is one error and no entry, so a line holds only a name's call,
/// and nothing of the values that are no entry reaches the body.
#[test]
fn a_heads_lines_hold_only_a_names_call() {
    let src = concat!(
        "page P() {\n",
        "  head {\n",
        "    title: \"a\"\n",
        "    title\n",
        "    page.meta(name: \"b\")\n",
        "    3, meta(name: \"c\")\n",
        "  }\n",
        "  <p>x</p>\n",
        "}\n",
    );
    let (_, body, errors) = lower_first("routes/page.lr", src);
    assert_eq!(
        errors,
        [
            (Code::S097, at(src, "title", 1)),
            (Code::S097, at(src, "page.meta(name: \"b\")", 0)),
            (Code::S097, at(src, "3", 0)),
        ]
    );
    let heads: Vec<&Vec<HeadEntry>> = body
        .stmts
        .iter()
        .filter_map(|(_, s)| {
            if let Stmt::Head(entries) = s {
                Some(entries)
            } else {
                None
            }
        })
        .collect();
    assert_eq!(
        heads,
        [&vec![
            HeadEntry::Field {
                key: Name::new("title"),
                value: Idx::from_raw(0),
            },
            HeadEntry::Line(Idx::from_raw(3)),
        ]]
    );
    assert_eq!(
        exprs(&body),
        [
            Expr::Lit(Literal::String(String::from("a"))),
            Expr::Path(Path::single(Name::new("meta"))),
            Expr::Lit(Literal::String(String::from("c"))),
            Expr::Call {
                callee: Idx::from_raw(1),
                type_args: vec![],
                args: vec![CallArg {
                    name: Some(Name::new("name")),
                    value: Idx::from_raw(2),
                }],
            },
        ]
    );
}

#[test]
fn a_stray_token_in_an_env_block_declares_no_variable() {
    let broken = "config { env { + } }\n";
    let (item, _, errors) = lower_first("app.config.lr", broken);
    assert_eq!(errors, [(Code::S020, at(broken, "+", 0))]);
    let (clean, _, clean_errors) = lower_first("app.config.lr", "config { env {   } }\n");
    assert_eq!(clean_errors, []);
    assert_eq!(item.signature.env_entries(), Vec::<&EnvEntry>::new());
    assert_eq!(item.signature, clean.signature);
}

#[test]
fn a_token_that_cant_start_a_pattern_is_one_error_and_its_arm_keeps_its_value() {
    let src = concat!(
        "function number f(number x) {\n",
        "  return match (x) {\n",
        "    + => 1\n",
        "    _ => 0\n",
        "  }\n",
        "}\n",
    );
    let (_, body, errors) = lower_first("lib/c.lr", src);
    assert_eq!(errors, [(Code::S020, at(src, "+", 0))]);
    let Some(Expr::Match { arms, .. }) = body
        .exprs
        .iter()
        .map(|(_, e)| e)
        .find(|e| matches!(e, Expr::Match { .. }))
    else {
        panic!("no match");
    };
    let shapes: Vec<(Pat, Expr)> = arms
        .iter()
        .map(
            |MatchArm {
                 pat,
                 body: arm_body,
             }| {
                let MatchArmBody::Expr(value) = arm_body else {
                    panic!("an arm with a block");
                };
                (body.pats[*pat].clone(), body.exprs[*value].clone())
            },
        )
        .collect();
    assert_eq!(
        shapes,
        [
            (
                Pat::Missing,
                Expr::Lit(Literal::Number(NumberBits::from_f64(1.0)))
            ),
            (
                Pat::Wildcard,
                Expr::Lit(Literal::Number(NumberBits::from_f64(0.0)))
            ),
        ]
    );
}

/// The failing case of Compiler → 10. The front end → Bodies, as the spec gives it: an arm
/// whose pattern broke off, as you type.
#[test]
fn an_unclosed_case_pattern_is_one_error_at_its_paren_and_lowers_with_a_missing_argument() {
    let src = concat!(
        "function void f(number status) {\n",
        "  match (status) {\n",
        "    Pending =>  nothing\n",
        "    Failed(   =>  raise\n",
        "  }\n",
        "}\n",
    );
    let (_, body, errors) = lower_first("lib/c.lr", src);
    let pats: Vec<Pat> = body.pats.iter().map(|(_, p)| p.clone()).collect();
    assert_eq!(
        pats,
        [
            Pat::Case {
                path: Path::single(Name::new("Pending")),
                args: vec![],
            },
            Pat::Missing,
            Pat::Case {
                path: Path::single(Name::new("Failed")),
                args: vec![Idx::from_raw(1)],
            },
        ]
    );
    assert_eq!(errors, [(Code::S081, at(src, "(", 2))]);
}
