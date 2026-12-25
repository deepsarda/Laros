//! Whole-file snapshots of realistic inputs: the design document's own examples, and one
//! file per area mixing every construct of it.

use laros_diagnostics::Code;
use laros_syntax::{ast, ast::AstNode};

use crate::{Entry, assert_parse, at, diag};

#[test]
fn design_doc_shop_page_parses_cleanly() {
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
    let checked = assert_parse("shop_page", Entry::File, input, &[]);
    let file = ast::SourceFile::cast(checked.root()).expect("root is a SourceFile");
    assert_eq!(file.import_decls().count(), 1);
    assert_eq!(file.items().count(), 1);
}

#[test]
fn design_doc_todo_item_component_parses_cleanly() {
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
    assert_parse("todo_item_component", Entry::File, input, &[]);
}

#[test]
fn records_unions_newtypes_tokens_config_and_a_test_parse_cleanly() {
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
    assert_parse("declarations_showcase", Entry::File, input, &[]);
}

#[test]
fn generics_lambdas_maps_and_timers_are_told_apart() {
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
    assert_parse("disambiguations", Entry::Body, input, &[]);
}

#[test]
fn a_leading_operator_continues_the_line_above_except_minus() {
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
    assert_parse(
        "line_breaks_and_minus",
        Entry::Body,
        input,
        &[diag(
            Code::S017,
            at(input, "-", 0),
            "-",
            "this line starts with `-`, which could subtract from the line above or start a new value",
            "Put the `-` at the end of the line above, or write `(-discount)`.",
        )],
    );
}

#[test]
fn operator_precedence_and_an_unparenthesised_nullish_mix() {
    let input = concat!(
        "boolean ok = a + b * c == d && e\n",
        "boolean mix = a ?? b || c\n",
        "number ge = x >= 10\n",
        "boolean check = v is List<Task>\n",
    );
    assert_parse(
        "precedence_and_nullish",
        Entry::Body,
        input,
        &[diag(
            Code::S018,
            at(input, "||", 0),
            "||",
            "`??` and `||` can't be mixed without parentheses: a ?? b || c could mean two things",
            "Write a ?? (b || c), or (a ?? b) || c.",
        )],
    );
}

#[test]
fn stray_brackets_refused_operators_bad_tags_and_an_indentation_suspect() {
    let input = concat!(
        "function void f() {\n",
        "  save()) ; log.info(\"x\")\n",
        "  if (a === b) {\n    x++ }\n",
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
    assert_parse(
        "recovery_and_indent",
        Entry::File,
        input,
        &[
            diag(
                Code::S022,
                at(input, ")", 2),
                ")",
                "this `)` closes nothing: no `(` is open here",
                "Remove it, or add the `(` it was meant to close.",
            ),
            diag(
                Code::S014,
                at(input, "===", 0),
                "===",
                "`===` is JavaScript's. Laros's `==` always compares values",
                "Write a == b.",
            )
            .safe("=="),
            diag(
                Code::S055,
                at(input, "++", 0),
                "++",
                "`++` is JavaScript's, and Laros has no increment",
                "Write x += 1.",
            ),
            diag(
                Code::S065,
                at(input, "type=", 0).end..at(input, "type=", 0).end,
                "",
                "a value is missing after `=`",
                "Write the value, or remove the `=`.",
            ),
            // Language specification → Markup → Tags, rule 5: the message names the tag that closed the element's parent.
            diag(
                Code::S083,
                at(input, "<b", 0),
                "<b",
                "<b> is never closed: </li> closes the <li> around it first",
                "Close it before the </li>: <li><b>x</b></li>.",
            ),
            diag(
                Code::S061,
                at(input, "</ul>", 0),
                "</ul>",
                "</ul> closes nothing: no <ul> is open here",
                "Remove it, or add the <ul> it was meant to close.",
            ),
            diag(
                Code::S021,
                at(input, "{", 4),
                "{",
                "this `{` is never closed",
                "Close it with `}` where its block ends.",
            ),
        ],
    );
}

#[test]
fn a_misplaced_style_and_head_and_a_mutating_insertion() {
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
    assert_parse(
        "validate_head_style_insertion",
        Entry::File,
        input,
        &[
            diag(
                Code::S028,
                at(input, "style", 0),
                "style",
                "style must come last in a body, and here something stands below it",
                "Move style { … } to the end of the body, and keep one style block per body.",
            ),
            diag(
                Code::S027,
                at(input, "head", 0),
                "head",
                "head must come first in a page's or a layout's body, and here something stands above it",
                "Move head { … } to the top of the body.",
            ),
            diag(
                Code::S031,
                at(input, "count += 1", 0),
                "count += 1",
                "a @{ } block holds constants and then its value, so `count += 1` can't stand here. Code inside markup can't change variables",
                "Compute what you need above the markup, or change it in a handler, like on:click=@{() => count += 1}.",
            ),
        ],
    );
}
