//! Whole-file snapshots of realistic inputs: the design document's own examples, and one
//! file per area mixing every construct of it.

use laros_diagnostics::{
    NoteId,
    messages::{S014, S017, S018, S021, S022, S027, S028, S031, S055, S061, S065, S083},
};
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
            S017 {
                fix: NoteId::PutMinusAboveOrInParentheses.with(["discount"]),
            },
            at(input, "-", 0),
            "-",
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
            S018 {
                sign: "||",
                code: "a ?? b || c",
                left: "a ?? (b || c)",
                right: "(a ?? b) || c",
            },
            at(input, "||", 0),
            "||",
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
                S022 {
                    close: ")",
                    open: "(",
                },
                at(input, ")", 2),
                ")",
            ),
            diag(
                S014 {
                    sign: "===",
                    ours: "==",
                    fix: "a == b",
                },
                at(input, "===", 0),
                "===",
            )
            .safe("=="),
            diag(
                S055 {
                    sign: "++",
                    what: NoteId::Increment,
                    fix: NoteId::WriteTheCode.with(["x += 1"]),
                },
                at(input, "++", 0),
                "++",
            ),
            diag(
                S065 {
                    sign: "=",
                    what: NoteId::MissingValue,
                },
                at(input, "type=", 0).end..at(input, "type=", 0).end,
                "",
            ),
            // Language specification → Markup → Tags, rule 5: the message names the tag that closed the element's parent.
            diag(
                S083 {
                    name: "b",
                    outer: "li",
                    before: "<li><b>x",
                },
                at(input, "<b", 0),
                "<b",
            ),
            diag(S061 { name: "ul" }, at(input, "</ul>", 0), "</ul>"),
            diag(
                S021 {
                    open: "{",
                    close: NoteId::CloseBlock,
                },
                at(input, "{", 4),
                "{",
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
            diag(S028 {}, at(input, "style", 0), "style"),
            diag(S027 {}, at(input, "head", 0), "head"),
            diag(
                S031 {
                    found: "count += 1",
                },
                at(input, "count += 1", 0),
                "count += 1",
            ),
        ],
    );
}
