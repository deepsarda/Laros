//! The body visitor reaches every node a body holds exactly once, in written order
//! (`laros_hir::visit`): in a block body, each statement, expression, element, pattern, type
//! reference and inner body as it's written; in a signature body, the types it writes, then its
//! code. A hook that's overridden can still resume the default walk.

use laros_base::Name;
use laros_hir::visit::{BodyVisitor, walk_block, walk_body, walk_expr, walk_stmt};
use laros_hir::{
    BlockId, Body, BodyOwner, ElementId, Expr, ExprId, InnerBodyId, InnerBodyOrigin, Pat, PatId,
    StmtId, TypeRef, TypeRefId, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::{lower_body_alone, lower_signature_alone};
use crate::fp;

/// The block body and the signature body of the first declaration of `src`.
fn lower_both(path: &str, src: &str) -> (Body, Body) {
    let parsed = parse_file(&fp(path), src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, smap) = lower_item_tree(&fp(path), &parsed.syntax());
    let item = &tree.items[0];
    let decl = smap.item_ptr(&item.key).unwrap().to_node(&parsed.syntax());
    let owner = BodyOwner::cast(decl).expect("a declaration");
    let (block, signature) = (lower_body_alone(&owner).0, lower_signature_alone(&owner).0);
    assert_eq!(block.diagnostics, vec![]);
    assert_eq!(signature.diagnostics, vec![]);
    (block, signature)
}

fn lower_first(path: &str, src: &str) -> Body {
    lower_both(path, src).0
}

/// One visit, by arena and id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Node {
    Block(BlockId),
    Stmt(StmtId),
    Expr(ExprId),
    Element(ElementId),
    Pat(PatId),
    Type(TypeRefId),
    Inner(InnerBodyId),
}

/// Records every visit, with a label for the node, and keeps the default walk.
#[derive(Default)]
struct Recorder {
    nodes: Vec<Node>,
    labels: Vec<String>,
}

/// The node's variant, from its debug form: `Binary { .. }` is `Binary`.
fn variant(debug: String) -> String {
    debug
        .chars()
        .take_while(char::is_ascii_alphanumeric)
        .collect()
}

fn path_text(segments: &[Name]) -> String {
    segments
        .iter()
        .map(Name::as_str)
        .collect::<Vec<_>>()
        .join(".")
}

impl Recorder {
    fn push(&mut self, node: Node, label: String) {
        self.nodes.push(node);
        self.labels.push(label);
    }
}

impl BodyVisitor for Recorder {
    fn visit_block(&mut self, body: &Body, id: BlockId) {
        self.push(Node::Block(id), String::from("{"));
        walk_block(self, body, id);
    }

    fn visit_stmt(&mut self, body: &Body, id: StmtId) {
        self.push(
            Node::Stmt(id),
            format!("stmt {}", variant(format!("{:?}", body.stmts[id]))),
        );
        walk_stmt(self, body, id);
    }

    fn visit_expr(&mut self, body: &Body, id: ExprId) {
        let expr = &body.exprs[id];
        let label = if let Expr::Path(path) = expr {
            path_text(&path.segments)
        } else if let Expr::Lit(lit) = expr {
            format!("{lit:?}")
        } else if let Expr::Field { name, .. } = expr {
            format!(".{}", name.as_str())
        } else {
            variant(format!("{expr:?}"))
        };
        self.push(Node::Expr(id), label);
        walk_expr(self, body, id);
    }

    fn visit_element(&mut self, body: &Body, id: ElementId) {
        self.push(
            Node::Element(id),
            format!("<{}>", body.elements[id].tag.as_str()),
        );
        laros_hir::visit::walk_element(self, body, id);
    }

    fn visit_pat(&mut self, body: &Body, id: PatId) {
        let pat = &body.pats[id];
        let label = if let Pat::Case { path, .. } = pat {
            format!("pat {}", path_text(&path.segments))
        } else if let Pat::Bind(local) | Pat::Typed { local, .. } = pat {
            format!("pat {}", body.locals[*local].name.as_str())
        } else {
            format!("pat {}", variant(format!("{pat:?}")))
        };
        self.push(Node::Pat(id), label);
        laros_hir::visit::walk_pat(self, body, id);
    }

    fn visit_type_ref(&mut self, body: &Body, id: TypeRefId) {
        let ty = &body.types[id];
        let label = if let TypeRef::Named { path, .. } = ty {
            format!("type {}", path_text(&path.segments))
        } else {
            format!("type {}", variant(format!("{ty:?}")))
        };
        self.push(Node::Type(id), label);
        laros_hir::visit::walk_type_ref(self, body, id);
    }

    fn visit_inner_body(&mut self, body: &Body, id: InnerBodyId) {
        let label = match body.inner[id].origin {
            InnerBodyOrigin::NestedFunction { .. } => "function",
            InnerBodyOrigin::Lambda => "lambda",
            InnerBodyOrigin::EventHandlerLambda => "handler",
        };
        self.push(Node::Inner(id), String::from(label));
        laros_hir::visit::walk_inner_body(self, body, id);
    }
}

fn record(body: &Body) -> Recorder {
    let mut recorder = Recorder::default();
    walk_body(&mut recorder, body);
    recorder
}

/// Every node of every arena, each once.
fn every_node(body: &Body) -> Vec<Node> {
    let mut all: Vec<Node> = Vec::new();
    all.extend(body.blocks.iter().map(|(id, _)| Node::Block(id)));
    all.extend(body.stmts.iter().map(|(id, _)| Node::Stmt(id)));
    all.extend(body.exprs.iter().map(|(id, _)| Node::Expr(id)));
    all.extend(body.elements.iter().map(|(id, _)| Node::Element(id)));
    all.extend(body.pats.iter().map(|(id, _)| Node::Pat(id)));
    all.extend(body.types.iter().map(|(id, _)| Node::Type(id)));
    all.extend(body.inner.iter().map(|(id, _)| Node::Inner(id)));
    all.sort();
    all
}

/// The labels of what's [visited](visited) in `body`.
pub(super) fn visit_labels(body: &Body) -> Vec<String> {
    visited(body).into_iter().map(|(_, label)| label).collect()
}

/// Walks `body` and asserts it met every node exactly once, then gives them in visit order, each with
/// its label.
pub(super) fn visited(body: &Body) -> Vec<(Node, String)> {
    let recorder = record(body);
    let mut seen = recorder.nodes.clone();
    seen.sort();
    assert_eq!(seen, every_node(body), "every node, each once");
    recorder.nodes.into_iter().zip(recorder.labels).collect()
}

const COMPONENT: &str = concat!(
    "component V(List<number> items, string? title) {\n",
    "  mut number total = items.length + 1\n",
    "  effect {\n",
    "    total = 2\n",
    "  } cleanup {\n",
    "    total = 0\n",
    "  }\n",
    "  function number twice(number x) { return x * 2 }\n",
    "  string label = match (title) {\n",
    "    null => \"none\"\n",
    "    string t => \"T: @{t}\"\n",
    "  }\n",
    "  Map<string, number> m = { \"a\": twice(1) }\n",
    "  <ul class=\"list @{label}\" on:click=@{() => total += 1}>\n",
    "    @for (number item of items; key item) {\n",
    "      <li>@{item}</li>\n",
    "    }\n",
    "    @if (total > 1) { <b>big</b> } else { <i>small</i> }\n",
    "  </ul>\n",
    "}\n",
);

#[test]
fn a_component_body_is_visited_whole_in_written_order() {
    let body = lower_first("components/v.component.lr", COMPONENT);
    assert_eq!(
        visit_labels(&body),
        [
            // The parameters' types aren't here: they're the signature body's.
            "{",
            "stmt Value",
            "type number",
            "Binary",
            ".length",
            "items",
            "Number(1)",
            // The effect's block, then its cleanup's.
            "stmt Effect",
            "{",
            "stmt Assign",
            "total",
            "Number(2)",
            "{",
            "stmt Assign",
            "total",
            "Number(0)",
            // A nested function: its return type, its parameter types, its block.
            "stmt Function",
            "function",
            "type number",
            "type number",
            "{",
            "stmt Return",
            "Binary",
            "x",
            "Number(2)",
            // A match: its value, then each arm's pattern and value.
            "stmt Value",
            "type string",
            "Match",
            "title",
            "pat Null",
            "String(\"none\")",
            "pat t",
            "type string",
            "Str",
            "t",
            "stmt Value",
            "type Map",
            "type string",
            "type number",
            "Map",
            "String(\"a\")",
            "Call",
            "twice",
            "Number(1)",
            // An element: its attributes' holes and handlers, then its children.
            "stmt Markup",
            "<ul>",
            "label",
            "Lambda",
            "handler",
            "{",
            "stmt Assign",
            "total",
            "Number(1)",
            "stmt For",
            "type number",
            "items",
            "item",
            "{",
            "stmt Markup",
            "<li>",
            "item",
            "stmt If",
            "Binary",
            "total",
            "Number(1)",
            "{",
            "stmt Markup",
            "<b>",
            "{",
            "stmt Markup",
            "<i>",
        ]
    );
}

#[test]
fn a_function_body_is_visited_whole_in_written_order() {
    let body = lower_first(
        "lib/f.lr",
        concat!(
            "function number f(List<number> xs, (number) => boolean keep) {\n",
            "  number n = 0\n",
            "  while (n < 3) { n = n + 1 }\n",
            "  for (number x of xs; key x) { if (x is number) { continue } }\n",
            "  if (keep(n)) { return 1 } else if (n > 2) { return xs[0] } else { return -n }\n",
            "  List<number> ys = xs.map<number>((number v) => { return v * 2 })\n",
            "  return Pair { a: ys, b: !keep(1) }.a[0]\n",
            "}\n",
        ),
    );
    assert_eq!(
        visit_labels(&body),
        [
            "{",
            "stmt Value",
            "type number",
            "Number(0)",
            "stmt While",
            "Binary",
            "n",
            "Number(3)",
            "{",
            "stmt Assign",
            "n",
            "Binary",
            "n",
            "Number(1)",
            "stmt For",
            "type number",
            "xs",
            "x",
            "{",
            "stmt If",
            "Is",
            "x",
            "type number",
            "{",
            "stmt Continue",
            // `else if` is the `if` statement its `else` holds.
            "stmt If",
            "Call",
            "keep",
            "n",
            "{",
            "stmt Return",
            "Number(1)",
            "stmt If",
            "Binary",
            "n",
            "Number(2)",
            "{",
            "stmt Return",
            "Index",
            "xs",
            "Number(0)",
            "{",
            "stmt Return",
            "Unary",
            "n",
            // A call: its callee, its type arguments, its arguments.
            "stmt Value",
            "type List",
            "type number",
            "Call",
            ".map",
            "xs",
            "type number",
            "Lambda",
            "lambda",
            "type number",
            "{",
            "stmt Return",
            "Binary",
            "v",
            "Number(2)",
            "stmt Return",
            "Index",
            ".a",
            "Record",
            "type Pair",
            "ys",
            "Unary",
            "Call",
            "keep",
            "Number(1)",
            "Number(0)",
        ]
    );
}

/// A signature body: every type its signature writes, each before its own arguments, then its
/// code, member by member (an attribute's arguments before that member's default), then its
/// empty root block.
#[test]
fn a_signature_body_is_visited_whole_its_types_then_its_code() {
    let (_, function) = lower_both(
        "lib/f.lr",
        concat!(
            "@reads(Todos(owner: owner))\n",
            "function List<T> f<T>(number? count = 3, string owner = \"a\") ",
            "where T is Comparable requires Viewer { return [] }\n",
        ),
    );
    assert_eq!(
        visit_labels(&function),
        [
            // The return type, the parameters' types, the clauses' types.
            "type List",
            "type T",
            "type Nullable",
            "type number",
            "type string",
            "type T",
            "type Comparable",
            "type Viewer",
            // `@reads(…)`, then `count`'s default, then `owner`'s.
            "Call",
            "Todos",
            "owner",
            "Number(3)",
            "String(\"a\")",
            "{",
        ]
    );

    let (_, tag) = lower_both(
        "db/t.lr",
        "@check(1) tag T(@check(min(2)) List<number> ids, string owner)\n",
    );
    assert_eq!(
        visit_labels(&tag),
        [
            "type List",
            "type number",
            "type string",
            "Number(1)",
            "Call",
            "min",
            "Number(2)",
            "{",
        ]
    );

    let (_, record) = lower_both(
        "lib/r.lr",
        "record R { @length(1) Map<string, number> m; number n = 4 }\n",
    );
    assert_eq!(
        visit_labels(&record),
        [
            "type Map",
            "type string",
            "type number",
            "type number",
            "Number(1)",
            "Number(4)",
            "{",
        ]
    );

    let (_, union) = lower_both(
        "lib/u.lr",
        "union U = Circle(number r) | type List<string> | Empty\n",
    );
    assert_eq!(
        visit_labels(&union),
        ["type number", "type List", "type string", "{"]
    );

    let (_, newtype) = lower_both("lib/n.lr", "newtype Id(string)\n");
    assert_eq!(visit_labels(&newtype), ["type string", "{"]);
}

/// Counts expressions, and walks into an inner body only when told to.
struct Pruner {
    enter_inner: bool,
    exprs: usize,
}

impl BodyVisitor for Pruner {
    fn visit_expr(&mut self, body: &Body, id: ExprId) {
        self.exprs += 1;
        walk_expr(self, body, id);
    }

    fn visit_inner_body(&mut self, body: &Body, id: InnerBodyId) {
        if self.enter_inner {
            laros_hir::visit::walk_inner_body(self, body, id);
        }
    }
}

#[test]
fn a_hook_that_skips_the_walk_prunes_its_subtree_and_one_that_walks_resumes_it() {
    let body = lower_first("components/v.component.lr", COMPONENT);
    let count = |enter_inner| {
        let mut pruner = Pruner {
            enter_inner,
            exprs: 0,
        };
        walk_body(&mut pruner, &body);
        pruner.exprs
    };
    assert_eq!(count(true), body.exprs.len());
    // `x * 2` in `twice`, and `total += 1` in the handler: five expressions.
    assert_eq!(count(false), body.exprs.len() - 5);
}
