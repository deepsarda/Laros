//! What the body holds for code the parser recovered with a fix of its own: a JavaScript
//! operator reads as the Laros one its fix names where there is one (Compiler → 10. The front
//! end → The lexers → Errors the lexer finds, "A failing line, end to end"),
//! a JSX attribute value is a missing value, and a tagged string that broke off at its line is
//! the name alone (The lexers → How one mode is built, "A failing case of the mode switch"). None of them adds a body diagnostic: the
//! syntax error is the one.

use std::ops::Range;

use laros_base::{Idx, Name};
use laros_diagnostics::Code;
use laros_hir::{
    Attr, AttrPart, AttrPrefix, AttrValue, BinaryOp, Body, BodyOwner, Element, Expr, Item,
    MarkupChild, Path, Stmt, UnaryOp, lower_body, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::{fp, shown_errors, syntax_range};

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
    let (body, _) = lower_body(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    (item, body, errors)
}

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

fn stmts(body: &Body) -> Vec<Stmt> {
    body.stmts.iter().map(|(_, st)| st.clone()).collect()
}

fn path(name: &str) -> Expr {
    Expr::Path(Path::single(Name::new(name)))
}

fn e(raw: u32) -> Idx<Expr> {
    Idx::from_raw(raw)
}

#[test]
fn triple_equals_and_a_postfix_increment_read_as_equals_and_a_sum_missing_its_right_side() {
    let src =
        "function void f(number a, number b, number x) {\n  if (a === b) {\n    x++\n  }\n}\n";
    let (_, body, errors) = lower_first("lib/a.lr", src);
    assert_eq!(
        errors,
        [
            (Code::S014, at(src, "===", 0)),
            (Code::S055, at(src, "++", 0))
        ]
    );
    assert_eq!(
        exprs(&body),
        [
            path("a"),
            path("b"),
            Expr::Binary {
                op: BinaryOp::Eq,
                lhs: e(0),
                rhs: e(1),
            },
            path("x"),
            Expr::Missing,
            Expr::Binary {
                op: BinaryOp::Add,
                lhs: e(3),
                rhs: e(4),
            },
        ]
    );
    assert_eq!(body.diagnostics, []);
}

#[test]
fn not_double_equals_reads_as_not_equals() {
    let src = "function boolean f(number a, number b) {\n  return a !== b\n}\n";
    let (_, body, errors) = lower_first("lib/a.lr", src);
    assert_eq!(errors, [(Code::S014, at(src, "!==", 0))]);
    assert_eq!(
        exprs(&body),
        [
            path("a"),
            path("b"),
            Expr::Binary {
                op: BinaryOp::Ne,
                lhs: e(0),
                rhs: e(1),
            },
        ]
    );
    assert_eq!(body.diagnostics, []);
}

/// `**`, `&`, `^`, `~` and a prefix `++` or `--` have no Laros counterpart: each is an
/// operator that is invalid, with its operands kept.
#[test]
fn operators_with_no_laros_counterpart_lower_as_invalid_operators() {
    let src = concat!(
        "function void f(number a, number b) {\n",
        "  number p = a ** b\n",
        "  number q = a & b\n",
        "  number r = a ^ b\n",
        "  number s = ~a\n",
        "  number t = ++a\n",
        "  number u = --b\n",
        "}\n",
    );
    let (_, body, errors) = lower_first("lib/a.lr", src);
    assert_eq!(
        errors,
        [
            (Code::S056, at(src, "**", 0)),
            (Code::S058, at(src, "&", 0)),
            (Code::S057, at(src, "^", 0)),
            (Code::S057, at(src, "~", 0)),
            (Code::S055, at(src, "++", 0)),
            (Code::S055, at(src, "--", 0)),
        ]
    );
    let invalid_binary = |lhs, rhs| Expr::Binary {
        op: BinaryOp::Invalid,
        lhs: e(lhs),
        rhs: e(rhs),
    };
    let invalid_unary = |operand| Expr::Unary {
        op: UnaryOp::Invalid,
        operand: e(operand),
    };
    assert_eq!(
        exprs(&body),
        [
            path("a"),
            path("b"),
            invalid_binary(0, 1),
            path("a"),
            path("b"),
            invalid_binary(3, 4),
            path("a"),
            path("b"),
            invalid_binary(6, 7),
            path("a"),
            invalid_unary(9),
            path("a"),
            invalid_unary(11),
            path("b"),
            invalid_unary(13),
        ]
    );
    assert_eq!(body.diagnostics, []);
}

fn only_element(body: &Body) -> Element {
    let elements: Vec<Element> = body.elements.iter().map(|(_, el)| el.clone()).collect();
    assert_eq!(elements.len(), 1, "{elements:?}");
    elements[0].clone()
}

#[test]
fn a_value_in_bare_braces_is_a_missing_value() {
    let src = "component C(string x) {\n  <a href={x}>hi</a>\n}\n";
    let (_, body, errors) = lower_first("components/c.component.lr", src);
    // "A value written any other way is one error, over the whole value".
    assert_eq!(errors, [(Code::S120, at(src, "{x}", 0))]);
    let element = only_element(&body);
    assert_eq!(
        element.attrs,
        [Attr {
            prefix: AttrPrefix::Plain,
            name: Name::new("href"),
            value: AttrValue::Missing,
        }]
    );
    // The value adds no expression, and `x` isn't read.
    assert_eq!(exprs(&body), []);
    assert_eq!(stmts(&body), [Stmt::Markup(Idx::from_raw(0))]);
    assert_eq!(body.diagnostics, []);
}

/// In a page's text there's no quote around the hole, so the `"` behind `b` opens a tagged string, which
/// its line ends: "a name and a quote that never closes is almost always a hole missing its `}`, so the
/// hole holds `b`, and gets no "not a package function" error" (Compiler → 10. The front end → The
/// lexers → How one mode is built, "A failing case of the mode switch"). The string swallowed the
/// `</p>`, so the `<p>` ends with it and has no error of its own.
#[test]
fn a_tagged_string_broken_off_at_its_line_is_the_name_alone() {
    let src = "component C(string b) {\n  <p>@{b\">Hi</p>\n}\n";
    let (_, body, errors) = lower_first("components/c.component.lr", src);
    let quote = at(src, "\">Hi", 0).start;
    assert_eq!(errors, [(Code::S007, quote..quote + 1)]);
    assert_eq!(
        only_element(&body),
        Element {
            tag: Name::new("p"),
            is_component: false,
            self_closing: false,
            attrs: vec![],
            children: vec![MarkupChild::Insertion(e(0))],
        }
    );
    assert_eq!(exprs(&body), [path("b")]);
    assert_eq!(stmts(&body), [Stmt::Markup(Idx::from_raw(0))]);
    assert_eq!(body.diagnostics, []);
}

/// The worked case itself: in an attribute's value "the hole ends before the quote and holds `b`", and
/// "`Hi` is text".
#[test]
fn a_hole_left_open_in_a_quoted_value_holds_its_code_and_the_text_goes_on() {
    let src = "component C(string b) {\n  <p class=\"a @{b\">Hi</p>\n}\n";
    let (_, body, errors) = lower_first("components/c.component.lr", src);
    assert_eq!(errors, [(Code::S021, at(src, "@{", 0))]);
    assert_eq!(
        only_element(&body),
        Element {
            tag: Name::new("p"),
            is_component: false,
            self_closing: false,
            attrs: vec![Attr {
                prefix: AttrPrefix::Plain,
                name: Name::new("class"),
                value: AttrValue::TextWithHoles(vec![
                    AttrPart::Text("a ".into()),
                    AttrPart::Hole(e(0)),
                ]),
            }],
            children: vec![MarkupChild::Text("Hi".into())],
        }
    );
    assert_eq!(exprs(&body), [path("b")]);
    assert_eq!(stmts(&body), [Stmt::Markup(Idx::from_raw(0))]);
    assert_eq!(body.diagnostics, []);
}

/// After an `@if`'s block an `@else` "is read as `else`, so nothing after it breaks" (Language
/// specification → Markup → Modes → Back to code with @, rule 2): its one error is at the `@`,
/// and the body is the very one the plain `else` gives.
#[test]
fn an_at_else_after_an_ifs_block_lowers_as_the_else_it_stands_for() {
    let written = concat!(
        "component C(boolean a, boolean b) {\n",
        "  <div>@if (a) { <b>1</b> } @else if (b) { <i>2</i> }\n",
        "  @else { <u>3</u> }</div>\n",
        "}\n",
    );
    let (_, body, errors) = lower_first("components/c.component.lr", written);
    let at_signs = [at(written, "@else", 0), at(written, "@else", 1)];
    assert_eq!(
        errors,
        at_signs.map(|at_else| (Code::S034, at_else.start..at_else.start + 1))
    );

    let meant = written.replace("@else", "else");
    let (_, plain, errors) = lower_first("components/c.component.lr", &meant);
    assert_eq!(errors, []);
    assert_eq!(body, plain);
    let branches = stmts(&plain)
        .iter()
        .filter(|stmt| {
            matches!(
                stmt,
                Stmt::If {
                    else_branch: Some(_),
                    ..
                }
            )
        })
        .count();
    assert_eq!(branches, 2);
}
