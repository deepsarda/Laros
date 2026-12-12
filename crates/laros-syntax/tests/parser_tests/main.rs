//! Full-tree CST parser tests enforcing Laros's strict testing standards:
//! - Every test asserts the COMPLETE lossless CST (every node, token, trivia,
//!   error node, and exact byte range) and COMPLETE diagnostic list.
//! - Every test verifies `root.text() == input` (lossless round-trip), valid
//!   UTF-8 diagnostic spans, and the trivia-hoisting invariant (no non-root
//!   node starts or ends with trivia).

mod edge_cases;
mod expressions;
mod recovery;

use laros_base::TextRange;
use laros_diagnostics::{Code, render_text};
use laros_syntax::{
    Parse, SyntaxError, SyntaxNode, ast, ast::AstNode, parse_body_snippet, parse_file, validate,
};
use laros_test_support::{
    assert_lossless_round_trip, assert_span_in_bounds, format_compiler_snapshot,
};

/// Parses `input`, checks every structural invariant (lossless round-trip,
/// valid UTF-8 diagnostic spans, non-root trivia hoisting), and returns all
/// parser + validation diagnostics with rendered messages.
pub(crate) fn check_snippet_parse(parse: Parse, input: &str) -> Vec<(Code, TextRange, String)> {
    let root = parse.syntax();
    assert_lossless_round_trip(input, &root.text().to_string());
    assert_no_inner_edge_trivia(&root);

    let mut all_errors: Vec<SyntaxError> = parse.errors().to_vec();
    all_errors.extend(validate(&root));
    all_errors
        .iter()
        .map(|e| {
            let start = usize::from(e.range.start());
            let end = usize::from(e.range.end());
            assert_span_in_bounds(input, start, end);
            let msg = render_text(e.code.row().text, &e.args);
            let _ = render_text(e.code.row().fix, &e.args);
            (e.code, e.range, msg)
        })
        .collect()
}

pub(crate) fn check_file_parse(input: &str) -> (Parse, String) {
    let parse = parse_file(input);
    let root = parse.syntax();
    let reconstructed = root.text().to_string();
    assert_lossless_round_trip(input, &reconstructed);
    assert_no_inner_edge_trivia(&root);

    let mut all_errors: Vec<SyntaxError> = parse.errors().to_vec();
    all_errors.extend(validate(&root));

    let diags = format_errors(input, &all_errors);
    let snap = format_compiler_snapshot(input, &parse.dump_tree(), &diags);
    (parse, snap)
}

pub(crate) fn check_body_parse(input: &str) -> (Parse, String) {
    let parse = parse_body_snippet(input);
    let root = parse.syntax();
    assert_lossless_round_trip(input, &root.text().to_string());
    assert_no_inner_edge_trivia(&root);

    let mut all_errors: Vec<SyntaxError> = parse.errors().to_vec();
    all_errors.extend(validate(&root));

    let diags = format_errors(input, &all_errors);
    let snap = format_compiler_snapshot(input, &parse.dump_tree(), &diags);
    (parse, snap)
}

fn format_errors(input: &str, errors: &[SyntaxError]) -> Vec<String> {
    errors
        .iter()
        .map(|e| {
            let start = usize::from(e.range.start());
            let end = usize::from(e.range.end());
            assert_span_in_bounds(input, start, end);
            let msg = render_text(e.code.row().text, &e.args);
            format!("{}@{}..{}: {msg}", e.code.as_str(), start, end)
        })
        .collect()
}

/// Asserts `docs/design.md:28387`: no non-root CST node starts or ends with trivia.
pub(crate) fn assert_no_inner_edge_trivia(node: &SyntaxNode) {
    for child in node.children() {
        if let Some(first) = child.first_token() {
            assert!(
                !first.kind().is_trivia(),
                "inner CST node {:?}@{:?} starts with trivia token {:?} {:?}",
                child.kind(),
                child.text_range(),
                first.kind(),
                first.text()
            );
        }
        if let Some(last) = child.last_token() {
            assert!(
                !last.kind().is_trivia(),
                "inner CST node {:?}@{:?} ends with trivia token {:?} {:?}",
                child.kind(),
                child.text_range(),
                last.kind(),
                last.text()
            );
        }
        assert_no_inner_edge_trivia(&child);
    }
}

fn assert_parser_snapshot(name: &str, snap: String) {
    insta::with_settings!({ snapshot_path => "../snapshots" }, {
        insta::assert_snapshot!(name, snap);
    });
}

#[test]
fn snapshot_design_doc_shop_page() {
    let input = concat!(
        "<!-- routes/shop/page.lr -->\n",
        "import { listProducts, Product } from \"./products.server\"\n\n",
        "page Shop() {\n",
        "  Async<List<Product>> products = listProducts()\n",
        "  <h1>Shop</h1>\n",
        "  match (products) {\n",
        "    Pending    => <p>Loading products…</p>\n",
        "    Failed(e)  => raise e\n",
        "    Done(list) => <ul>\n",
        "      @for (Product p of list; key p.id) {\n",
        "        <li>@{p.name}</li>\n",
        "      }\n",
        "    </ul>\n",
        "  }\n",
        "}\n",
    );
    let (parse, snap) = check_file_parse(input);
    assert_eq!(parse.errors(), &[]);
    // Also verify typed AST view over the lossless CST.
    let file = ast::SourceFile::cast(parse.syntax()).expect("root is SourceFile");
    assert_eq!(file.import_decls().count(), 1);
    assert_eq!(file.items().count(), 1);
    assert_parser_snapshot("shop_page", snap);
}

#[test]
fn snapshot_design_doc_todo_item_component() {
    let input = concat!(
        "import { Todo } from \"~/db/todos\"\n\n",
        "component TodoItem(Todo todo, Async<void>? status, void mark(boolean done), void retry()) {\n",
        "  <li class:done=@{todo.done}>\n",
        "    <label>\n",
        "      <input type=\"checkbox\" checked=@{todo.done} on:change=@{() => mark(!todo.done)} /> @{todo.title}\n",
        "    </label>\n",
        "    @match (status) {\n",
        "      null | Pending | Done => nothing\n",
        "      Failed(GaveUp(_))     => <button class=\"note\" on:click=@{() => retry()}>Not saved. Try again</button>\n",
        "      Failed                => raise\n",
        "    }\n",
        "  </li>\n",
        "}\n",
    );
    let (parse, snap) = check_file_parse(input);
    assert_eq!(parse.errors(), &[]);
    assert_parser_snapshot("todo_item_component", snap);
}

#[test]
fn snapshot_precedence_and_nullish_guard() {
    let input = concat!(
        "boolean ok = a + b * c == d && e\n",
        "boolean mix = a ?? b || c\n",
        "number ge = x >= 10\n",
        "boolean check = v is List<Task>\n",
    );
    let (_parse, snap) = check_body_parse(input);
    assert_parser_snapshot("precedence_and_nullish", snap);
}

#[test]
fn snapshot_line_breaks_and_leading_minus() {
    let input = concat!(
        "total = price\n",
        "  * count\n",
        "List<Todo> open = todos.filter(keep)\n",
        "(a)\n",
        "if (ready)\n",
        "{ save() }\n",
        "number change = paid\n",
        "  - discount\n",
    );
    let (_parse, snap) = check_body_parse(input);
    assert_parser_snapshot("line_breaks_and_minus", snap);
}

#[test]
fn snapshot_disambiguations_generics_lambdas_maps_timers() {
    let input = concat!(
        "Markup m = <p>Hi</p>\n",
        "Rate r = http.get<Rate>(url)\n",
        "boolean lt = a < b\n",
        "((number) => void)? cb = null\n",
        "fn1 = () => save()\n",
        "fn2 = (Task t) => { \"id\": t.id }\n",
        "fn3 = () => {}\n",
        "after(5s) { shown = false }\n",
        "after(5s)\n",
    );
    let (_parse, snap) = check_body_parse(input);
    assert_parser_snapshot("disambiguations", snap);
}

#[test]
fn snapshot_recovery_brackets_tags_and_indentation_second_pass() {
    let input = concat!(
        "function void f() {\n",
        "  save()) ; log.info(\"x\")\n",
        "  if (a === b) { x++ }\n",
        "}\n\n",
        "component Broken() {\n",
        "  <input type= />\n",
        "  <li><b>x</li>\n",
        "  <li>x</ul></li>\n",
        "}\n\n",
        "component Price(Product p) {\n",
        "  if (open) {\n",
        "    <p>@{p.price}</p>\n",
        "  <button>Buy</button>\n",
        "}\n",
    );
    let (_parse, snap) = check_file_parse(input);
    assert_parser_snapshot("recovery_and_indent", snap);
}

#[test]
fn snapshot_validate_head_style_and_insertion_rules() {
    let input = concat!(
        "page About() {\n",
        "  style {\n",
        "    <!-- keep comment for fmt -->\n",
        "    h1 { margin: 0 }\n",
        "  }\n",
        "  head { title: \"About\" }\n",
        "  <h1>About @{count += 1}</h1>\n",
        "}\n",
    );
    let (_parse, snap) = check_file_parse(input);
    assert_parser_snapshot("validate_head_style_insertion", snap);
}

#[test]
fn snapshot_declarations_records_unions_tokens_config_tests() {
    let input = concat!(
        "record Product {\n",
        "  string id\n",
        "  string name = \"Unnamed\"\n",
        "}\n\n",
        "union Shape =\n",
        "  | Circle(number radius)\n",
        "  | Rect(number w, number h)\n\n",
        "newtype UserId(string)\n\n",
        "tokens {\n",
        "  space {\n",
        "    sm: 4px\n",
        "    md: 8px\n",
        "  }\n",
        "}\n\n",
        "config {\n",
        "  target: Node()\n",
        "  env {\n",
        "    public string appUrl = \"http://localhost:3000\"\n",
        "  }\n",
        "}\n\n",
        "test \"adds todo\" {\n",
        "  mock db.todos.list => []\n",
        "  provide viewer\n",
        "  assert 1 + 1 == 2\n",
        "}\n",
    );
    let (parse, snap) = check_file_parse(input);
    assert_eq!(parse.errors(), &[]);
    assert_parser_snapshot("declarations_showcase", snap);
}
