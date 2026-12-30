//! Lowering a recovered tree adds nothing the user didn't write (Compiler → 10. The front end →
//! Bodies, its table and "A failing case"; Compiler → 12. Diagnostics → What stops a flood of
//! follow-on errors): an error node in a `head`, an `env` or a `match` gives no entry or arm of its own,
//! one in a record gives a field with no name and no value, and a broken pattern is `Pat::Missing` where
//! it stands. The syntax errors' full text is asserted by the parser's tests of the same inputs; here
//! they're asserted by code and range, so the lowering is checked against exactly one error.

use std::ops::Range;

use laros_base::{Idx, Name};
use laros_diagnostics::Code;
use laros_hir::{
    BlockRole, Body, BodyOwner, CallArg, EnvEntry, Expr, HeadEntry, Item, Literal, MatchArm,
    MatchArmBody, NumberBits, Pat, Path, Signature, Stmt, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, lower_signature_alone};
use crate::{fp, shown_codes, shown_errors, syntax_range};

/// The first item of `src` and its body, with the syntax errors by code and range.
fn lower_first(path: &str, src: &str) -> (Item, Body, Vec<(Code, Range<usize>)>) {
    let parsed = parse_file(&fp(path), src);
    let errors = shown_errors(&parsed)
        .iter()
        .map(|e| {
            (
                e.code(),
                syntax_range(e).start().into()..syntax_range(e).end().into(),
            )
        })
        .collect();
    let (tree, smap) = lower_item_tree(&fp(path), &parsed.syntax());
    let item = tree.items[0].clone();
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let (body, _) = lower_body_alone(&BodyOwner::cast(decl.clone()).expect("a declaration"));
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
fn a_stray_token_in_a_record_literal_is_a_field_with_no_name() {
    let src = "function void f() {\n  User u = User { + }\n}\n";
    let (_, body, errors) = lower_first("lib/a.lr", src);
    assert_eq!(errors, [(Code::S020, at(src, "+", 0))]);
    // `User u` is t0 and the literal's `User` is t1.
    assert_eq!(
        exprs(&body),
        [
            Expr::Missing,
            Expr::Record {
                ty: Idx::from_raw(1),
                fields: vec![(Name::missing(), Idx::from_raw(0))],
            },
        ]
    );
}

#[test]
fn a_stray_token_after_a_record_literal_field_is_a_second_one_with_no_name() {
    let src = "function void f() {\n  User u = User { name: \"a\", + }\n}\n";
    let (_, body, errors) = lower_first("lib/a.lr", src);
    assert_eq!(errors, [(Code::S020, at(src, "+", 0))]);
    assert_eq!(
        exprs(&body),
        [
            Expr::Lit(Literal::String("a".into())),
            Expr::Missing,
            Expr::Record {
                ty: Idx::from_raw(1),
                fields: vec![
                    (Name::new("name"), Idx::from_raw(0)),
                    (Name::missing(), Idx::from_raw(1)),
                ],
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
                args: None,
            },
            Pat::Missing,
            Pat::Case {
                path: Path::single(Name::new("Failed")),
                args: Some(vec![Idx::from_raw(1)]),
            },
        ]
    );
    assert_eq!(errors, [(Code::S021, at(src, "(", 2))]);
}

/// A block's value is its last statement, and what an error leaves behind that is none.
#[test]
fn a_statement_above_a_stray_bracket_is_still_the_value_of_its_block() {
    let src = "function number f(boolean a) {\n  if (a) { 1 } else { 2 }\n  )\n}\n";
    let (_, body, errors) = lower_first("lib/a.lr", src);
    assert_eq!(errors, [(Code::S022, at(src, ")", 2))]);
    let roles: Vec<BlockRole> = body.blocks.iter().map(|(_, block)| block.role).collect();
    assert_eq!(roles, [BlockRole::Value; 3]);
}

/// A value lost after its `=` is `Missing` at its place, and a declaration with no `=` has none, so
/// the two are told apart without the source. The parser has the error of either.
#[test]
fn a_value_lost_after_its_equals_is_missing_and_a_declaration_with_no_equals_has_none() {
    let src = concat!(
        "component C() {\n",
        "  number a =\n",
        "  mut number b =\n",
        "  derived number c =\n",
        "  url mut number d =\n",
        "  local mut number e =\n",
        "  number f\n",
        "  mut number g\n",
        "  derived number h\n",
        "  url mut number i\n",
        "  local mut number j\n",
        "  url mut number? k\n",
        "  number l = 1\n",
        "}\n",
    );
    let (_, body, errors) = lower_first("components/c.component.lr", src);
    let codes: Vec<Code> = errors.iter().map(|(code, _)| *code).collect();
    assert_eq!(codes, [[Code::S065; 5], [Code::S085; 5]].concat());
    let values: Vec<(&str, Option<Expr>)> = body
        .stmts
        .iter()
        .map(|(_, stmt)| {
            let Stmt::Value { local, init, .. } = stmt else {
                panic!("a value, not {stmt:?}");
            };
            let name = body.locals[*local].name.as_str();
            (name, init.map(|init| body.exprs[init].clone()))
        })
        .collect();
    let lost = || Some(Expr::Missing);
    let one = Expr::Lit(Literal::Number(NumberBits::from_f64(1.0)));
    assert_eq!(
        values,
        [
            ("a", lost()),
            ("b", lost()),
            ("c", lost()),
            ("d", lost()),
            ("e", lost()),
            ("f", None),
            ("g", None),
            ("h", None),
            ("i", None),
            ("j", None),
            ("k", None),
            ("l", Some(one)),
        ]
    );
    assert_eq!(body.exprs.len(), 6);
}

/// The same for a default, by the parameter or the field it's of: the item tree says that one is
/// written, and the body that holds it says it's lost.
#[test]
fn a_default_lost_after_its_equals_is_missing_and_is_still_its_parameters_or_fields() {
    let list = "(number a = , number b, number c = 1,\n  number d =)";
    let in_a_body = format!("function void f() {{ function void g{list} {{ }} }}\n");
    let (_, body, errors) = lower_first("lib/a.lr", &in_a_body);
    let codes: Vec<Code> = errors.iter().map(|(code, _)| *code).collect();
    assert_eq!(codes, [Code::S065; 2]);
    let (_, inner) = body.inner.iter().next().expect("the function `g`");
    let defaults: Vec<(&str, Expr)> = inner
        .param_defaults
        .iter()
        .map(|&(local, default)| {
            let name = body.locals[local].name.as_str();
            (name, body.exprs[default].clone())
        })
        .collect();
    let one = Expr::Lit(Literal::Number(NumberBits::from_f64(1.0)));
    let expected = [("a", Expr::Missing), ("c", one), ("d", Expr::Missing)];
    assert_eq!(defaults, expected);

    let record = "record R { number a =\n number b\n number c = 1\n number d =\n }\n";
    for src in [format!("function void f{list} {{ }}\n"), record.to_owned()] {
        let parsed = parse_file(&fp("lib/a.lr"), &src);
        let codes = shown_codes(&parsed);
        assert_eq!(codes, [Code::S065; 2], "{src}");
        let (tree, map) = lower_item_tree(&fp("lib/a.lr"), &parsed.syntax());
        let decl = map.item_ptr(&tree.items[0].key).expect("a declaration");
        let owner = BodyOwner::cast(decl.to_node(&parsed.syntax())).expect("a declaration");
        let signature = &tree.items[0].signature;
        let written: Vec<bool> = if let Signature::Function(function) = signature {
            function.params.iter().map(|p| p.has_default).collect()
        } else if let Signature::Record(record) = signature {
            record.fields.iter().map(|f| f.has_default).collect()
        } else {
            panic!("neither a function nor a record: {signature:?}")
        };
        assert_eq!(written, [true, false, true, true], "{src}");
        let (signature, _) = lower_signature_alone(&owner);
        let entries = &signature.signature_entries;
        let defaults: Vec<(&str, Expr)> = entries
            .param_defaults
            .iter()
            .chain(&entries.field_defaults)
            .map(|&(local, default)| {
                let name = signature.locals[local].name.as_str();
                (name, signature.exprs[default].clone())
            })
            .collect();
        assert_eq!(defaults, expected, "{src}");
    }
}
