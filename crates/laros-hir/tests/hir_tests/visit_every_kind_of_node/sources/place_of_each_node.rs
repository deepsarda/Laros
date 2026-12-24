//! "`body_source_map(item)` maps each expression, pattern and element to its node and back"
//! (Compiler → 10. The front end → Bodies). So each node visited in a source is listed with the kind
//! of its syntax node and the text there, and so is each name a body declares. Only what's missing, or
//! lost to an error, has no place: an error at a node that lost its own couldn't be shown.

use std::fmt::Write;

use laros_base::TextRange;
use laros_diagnostics::BodyNode;
use laros_hir::{Expr, LocalOrigin, Pat, TypeRef};
use laros_syntax::{SyntaxNode, SyntaxNodePtr};

use super::{
    Mapped, Source, broken, declarations, markup_and_tests, patterns, statements, types, values,
};
use crate::visit::{Node, visited};

/// The nodes of a body in the order they're visited, then the names it declares, a line for each.
#[track_caller]
fn list(root: &SyntaxNode, mapped: &Mapped) -> String {
    let (body, map) = mapped;
    let mut lines = String::new();
    for (node, label) in visited(body) {
        let (ptr, asked, may_lack_one) = match node {
            Node::Expr(id) => (
                map.expr_map.get(&id),
                Some(BodyNode::Expr(id.into_raw())),
                body.exprs[id] == Expr::Missing,
            ),
            Node::Pat(id) => (
                map.pat_map.get(&id),
                Some(BodyNode::Pat(id.into_raw())),
                body.pats[id] == Pat::Missing,
            ),
            Node::Type(id) => (
                map.type_map.get(&id),
                Some(BodyNode::Type(id.into_raw())),
                body.types[id] == TypeRef::Missing,
            ),
            Node::Element(id) => (
                map.element_map.get(&id),
                Some(BodyNode::Element(id.into_raw())),
                false,
            ),
            Node::Stmt(id) => (
                map.stmt_map.get(&id),
                Some(BodyNode::Stmt(id.into_raw())),
                false,
            ),
            Node::Inner(id) => (map.inner_map.get(&id), None, false),
            // One that the source writes no braces for, like a signature body's, is no node.
            Node::Block(id) => (map.block_map.get(&id), None, true),
        };
        let range = match asked {
            Some(asked) => map.node_range(root, asked),
            None => ptr.map(SyntaxNodePtr::text_range),
        };
        assert!(may_lack_one || ptr.is_some(), "{label} has no place");
        write_line(&mut lines, root, &label, ptr, range);
    }
    for (id, local) in body.locals.iter() {
        let ptr = map.local_map.get(&id);
        // "A parameter lost to an error keeps its place in every list […]. It has no name".
        let is_lost = matches!(local.origin, LocalOrigin::LostParam { .. });
        assert_eq!(ptr.is_none(), is_lost, "{local:?}");
        let range = map.node_range(root, BodyNode::Local(id.into_raw()));
        write_line(
            &mut lines,
            root,
            &format!("local {}", local.name.as_str()),
            ptr,
            range,
        );
    }
    lines
}

fn write_line(
    lines: &mut String,
    root: &SyntaxNode,
    label: &str,
    ptr: Option<&SyntaxNodePtr>,
    range: Option<TextRange>,
) {
    let (Some(ptr), Some(range)) = (ptr, range) else {
        assert_eq!((ptr, range), (None, None), "{label}");
        writeln!(lines, "  {label:<20} has no place").expect("a line");
        return;
    };
    let node = ptr.to_node(root);
    let text = root.text().to_string();
    let written = &text[usize::from(range.start())..usize::from(range.end())];
    writeln!(
        lines,
        "  {label:<20} {:<20} {:<9} {written:?}",
        format!("{:?}", node.kind()),
        format!("{range:?}")
    )
    .expect("a line");
}

/// Asserts that each expression and each element of a body is found from its node: that one, or for
/// expressions that share a node, one of them.
#[track_caller]
fn assert_found_from_their_nodes((body, map): &Mapped) {
    assert_eq!(map.element_map.len(), body.elements.len());
    for (&id, &ptr) in &map.element_map {
        assert_eq!(map.element_for_ptr(ptr), Some(id));
    }
    for (&id, &ptr) in &map.expr_map {
        let found = map.expr_for_ptr(ptr).expect("an expression at its node");
        assert_eq!(map.expr_map.get(&found), Some(&ptr), "{id:?}");
        let shared = map.expr_map.values().filter(|&&other| other == ptr).count();
        assert!(found == id || shared > 1, "{id:?}, and not {found:?}");
    }
}

/// The signature body of `function void f()`, which most of the sources stand in.
const OF_F: &str = concat!(
    "  type void            NAME_TYPE            9..13     \"void\"\n",
    "  {                    has no place\n",
);

/// Each of `sources` with its nodes: its block body's, then its signature body's, but for that of
/// [`f`](OF_F).
#[track_caller]
fn places_in(sources: &[Source]) -> String {
    let mut all = String::new();
    for source in sources {
        println!("{}", source.src);
        let (root, block, signature) = source.lower_with_maps();
        assert_found_from_their_nodes(&block);
        assert_found_from_their_nodes(&signature);
        let block = list(&root, &block);
        let signature = list(&root, &signature);
        writeln!(all, "{}{block}", source.src).expect("a source");
        if signature != OF_F {
            writeln!(all, "  signature:\n{signature}").expect("a signature");
        }
    }
    all
}

macro_rules! assert_places {
    ($name:literal, $sources:expr) => {
        let places = places_in(&$sources);
        insta::with_settings!({ snapshot_path => "../../../snapshots" }, {
            insta::assert_snapshot!($name, places);
        });
    };
}

#[test]
fn each_node_of_each_kind_of_statement_has_its_place() {
    assert_places!("places_in_statements", statements());
}

#[test]
fn each_node_of_each_kind_of_value_has_its_place() {
    assert_places!("places_in_values", values());
}

#[test]
fn each_node_of_each_kind_of_pattern_and_type_has_its_place() {
    assert_places!("places_in_patterns", patterns());
    assert_places!("places_in_types", types());
}

#[test]
fn each_node_of_markup_and_of_a_test_has_its_place() {
    assert_places!("places_in_markup_and_tests", markup_and_tests());
}

#[test]
fn each_node_of_each_kind_of_declaration_has_its_place() {
    assert_places!("places_in_declarations", declarations());
}

#[test]
fn each_node_beside_an_error_has_its_place() {
    assert_places!("places_beside_errors", broken());
}
