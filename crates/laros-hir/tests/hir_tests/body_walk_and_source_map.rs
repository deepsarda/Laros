//! The order a body's code is walked in, and how a body's source map finds an expression or an
//! element from its node (Compiler → 10. The front end → Bodies).

use std::collections::BTreeMap;

use laros_base::{Idx, Name};
use laros_hir::visit::{BodyVisitor, walk_expr, walk_signature_entries};
use laros_hir::{
    Body, BodyOwner, CallArg, Expr, ExprId, Literal, MemberAttrArgs, Path, SignatureEntries,
    lower_item_tree,
};
use laros_syntax::{SyntaxNodePtr, parse_file};

use crate::alone::lower_body_alone;
use crate::body_owners_and_signatures::{lit_number, signature_body};
use crate::fp;

/// Every expression the walk visits, in order.
struct Visited(Vec<ExprId>);

impl BodyVisitor for Visited {
    fn visit_expr(&mut self, body: &Body, expr_id: ExprId) {
        self.0.push(expr_id);
        walk_expr(self, body, expr_id);
    }
}

fn walked(body: &Body) -> Vec<Expr> {
    let mut visited = Visited(Vec::new());
    walk_signature_entries(&mut visited, body);
    visited.0.iter().map(|&id| body.exprs[id].clone()).collect()
}

/// The walk is written order: the declaration's attribute arguments, then member by member,
/// each one's attribute arguments before its default. Here a field's default comes before the
/// next field's check, though `SignatureEntries` keeps defaults and checks apart.
#[test]
fn the_signature_walk_visits_each_members_code_in_written_order() {
    let function = signature_body(
        "lib/a.lr",
        "@reads(Todos(owner: owner))\nfunction void f(number a = 1, number b = 2, string owner) {}\n",
    );
    assert_eq!(
        walked(&function),
        [
            Expr::Call {
                callee: Idx::from_raw(0),
                type_args: vec![],
                args: vec![CallArg {
                    name: Some(Name::new("owner")),
                    value: Idx::from_raw(1),
                }],
            },
            Expr::Path(Path::single(Name::new("Todos"))),
            Expr::Path(Path::single(Name::new("owner"))),
            lit_number(1.0),
            lit_number(2.0),
        ]
    );

    let tag = signature_body(
        "db/carts.lr",
        "@check(1)\ntag Carts(@check(min(2)) number a, string owner, @check(3) number b)\n",
    );
    assert_eq!(
        walked(&tag),
        [
            lit_number(1.0),
            Expr::Call {
                callee: Idx::from_raw(1),
                type_args: vec![],
                args: vec![CallArg {
                    name: None,
                    value: Idx::from_raw(2),
                }],
            },
            Expr::Path(Path::single(Name::new("min"))),
            lit_number(2.0),
            lit_number(3.0),
        ]
    );

    let record = signature_body(
        "lib/a.lr",
        "record R { string id = \"a\"; @min(0) number qty }\n",
    );
    assert_eq!(
        walked(&record),
        [
            Expr::Lit(Literal::String(String::from("a"))),
            lit_number(0.0)
        ]
    );
    // The same code, kept by kind: the check is listed apart from the default before it.
    assert_eq!(
        record.signature_entries,
        SignatureEntries {
            attr_args: vec![],
            param_attr_args: vec![],
            field_attr_args: vec![MemberAttrArgs {
                member: Idx::from_raw(1),
                attr: Name::new("min"),
                args: Some(vec![CallArg {
                    name: None,
                    value: Idx::from_raw(1),
                }]),
            }],
            union_attr_args: vec![],
            env_attr_args: vec![],
            param_defaults: vec![],
            field_defaults: vec![(Idx::from_raw(0), Idx::from_raw(0))],
        }
    );
}

/// A block body's source map read backwards: every node of the declaration finds the
/// expression and the element lowered from it (the first, where several share one), and
/// every other node finds none. A parenthesized value lowers to what's inside, so the
/// parentheses' node finds nothing and the inner one finds it.
#[test]
fn each_expression_and_element_is_found_from_its_node() {
    let src = concat!(
        "component C(number n) {\n",
        "  mut number count = 0\n",
        "  string s = \"a @{n} b\"\n",
        "  <button on:click=@{() => count += 1}>@{(n)}</button>\n",
        "  <p>x</p>\n",
        "}\n",
    );
    let path = fp("components/c.component.lr");
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&path, &parsed.syntax());
    let decl = smap
        .item_ptr(&tree.items[0].key)
        .unwrap()
        .to_node(&parsed.syntax());
    let (body, map) = lower_body_alone(&BodyOwner::cast(decl.clone()).expect("a declaration"));
    assert_eq!(map.expr_map.len(), body.exprs.len());
    assert_eq!(map.element_map.len(), body.elements.len());

    let mut first_expr: BTreeMap<SyntaxNodePtr, ExprId> = BTreeMap::new();
    for (&id, &ptr) in &map.expr_map {
        first_expr.entry(ptr).or_insert(id);
    }
    let element_at: BTreeMap<_, _> = map.element_map.iter().map(|(&id, &p)| (p, id)).collect();
    assert_eq!(
        element_at.len(),
        map.element_map.len(),
        "one element per node"
    );
    for node in decl.descendants() {
        let ptr = SyntaxNodePtr::new(&node);
        assert_eq!(
            map.expr_for_ptr(ptr),
            first_expr.get(&ptr).copied(),
            "{node:?}"
        );
        assert_eq!(
            map.element_for_ptr(ptr),
            element_at.get(&ptr).copied(),
            "{node:?}"
        );
    }

    let paren = decl
        .descendants()
        .find(|n| n.kind() == laros_syntax::SyntaxKind::PAREN_EXPR)
        .expect("the parenthesized n");
    assert_eq!(map.expr_for_ptr(SyntaxNodePtr::new(&paren)), None);
    let inner = paren.first_child().expect("n");
    let n = map
        .expr_for_ptr(SyntaxNodePtr::new(&inner))
        .expect("the inner n is an expression");
    assert_eq!(body.exprs[n], Expr::Path(Path::single(Name::new("n"))));
}
