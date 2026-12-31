//! What must stay valid. Every whole file that `docs/design.md` prints is checked by the `doc_examples`
//! test; here is each kind of file with everything it may hold at once, with tests, and as an app has them.

use laros_base::ItemKind;
use laros_diagnostics::messages::F014;

use super::{DECLARATIONS, Declaration, FILES, File, TYPES_FILE};
use crate::{assert_errors_and_misnamed, assert_no_errors, error};

/// Its imports, then one of each declaration it takes, in the table's order or the other way round. An
/// `impl` has its type behind the imports.
#[test]
fn every_kind_of_file_takes_one_of_each_declaration_of_its_row_together() {
    for kind_of_file in FILES {
        let file = File::of(kind_of_file);
        let mut taken: Vec<Declaration> = DECLARATIONS
            .into_iter()
            .filter(|&kind| file.takes(kind))
            .map(|kind| Declaration::in_file(kind, kind_of_file))
            .collect();
        for _ in 0..2 {
            let (imports, types): (Vec<&str>, Vec<&str>) = taken
                .iter()
                .map(|declaration| declaration.above)
                .partition(|above| above.starts_with("import "));
            let above = [imports, types].concat().concat();
            let rest: String = taken
                .iter()
                .map(|declaration| declaration.written)
                .collect();
            let text = format!("{above}{rest}");
            println!("{}:\n{text}", file.path);
            assert_no_errors(&[TYPES_FILE, (file.path, &text)]);
            taken.reverse();
        }
    }
}

/// "A `test` block may stand in any file": beside what the file holds, and several of them.
#[test]
fn tests_may_stand_in_every_kind_of_file() {
    for file in FILES.map(File::of) {
        let test = Declaration::of(ItemKind::Test).written;
        let text = format!(
            "{test}{}{}",
            file.whole(),
            test.replace("adds", "adds again")
        );
        assert_no_errors(&[(file.path, &text)]);
    }
}

/// A search page with its union, and a layout with a component of its own, as the guide writes them.
#[test]
fn types_functions_constants_and_components_may_stand_beside_a_page_and_a_layout() {
    assert_no_errors(&[
        (
            "routes/search/page.lr",
            concat!(
                "union Sort = Newest | Price\n",
                "record Filter { string text; Sort sort }\n",
                "number pageSize = 20\n",
                "function string label(Sort sort) {\n",
                "  return match (sort) { Newest => \"Newest\"; Price => \"Price\" }\n",
                "}\n",
                "component SortLabel(Sort sort) { <b>@{label(sort)}</b> }\n",
                "page Search() {\n",
                "  <SortLabel sort=@{Newest} />\n",
                "  <p>@{pageSize} per page</p>\n",
                "}\n",
                "test \"labels a sort\" { assert label(Price) == \"Price\" }\n",
            ),
        ),
        (
            "routes/layout.lr",
            concat!(
                "component Badge(number count) { <span>@{count}</span> }\n",
                "layout Shell(Markup children) {\n",
                "  <header><Badge count=@{3} /></header>\n",
                "  <main>@{children}</main>\n",
                "}\n",
            ),
        ),
    ]);
}

/// In the wrong folder it's a page's file all the same, and holds one.
#[test]
fn a_page_in_a_page_file_outside_routes_has_the_error_of_the_folder_alone() {
    let folder = error(F014::Page { file: "page.lr" });
    assert_errors_and_misnamed(
        &[("lib/page.lr", "page Home() { <h1>Home</h1> }\n")],
        ("lib/page.lr", &folder),
        &[],
    );
}

/// The two files at the project's root, as the guide writes them: the tokens and a theme (Design tokens → Themes),
/// and the config of an app that calls another service (Loading data) or runs on a host with two stores
/// (Deploying).
#[test]
fn the_config_and_the_tokens_as_the_spec_shows_them_have_no_error() {
    let tokens = concat!(
        "<!-- tokens.lr -->\n",
        "tokens {\n",
        "  color { text: \"#1a1a1a\", background: \"#ffffff\", accent: \"#3b5bdb\" }\n",
        "  space { sm: 4px, md: 8px, lg: 16px }\n",
        "  radius { md: 6px }\n",
        "}\n",
    );
    let theme = concat!(
        "theme Dark {\n",
        "  color { text: \"#f1f1f1\", background: \"#121212\" }\n",
        "}\n",
    );
    for text in [
        String::from(tokens),
        String::from(theme),
        [tokens, theme].concat(),
        [theme, tokens].concat(),
    ] {
        println!("{text}");
        assert_no_errors(&[("tokens.lr", &text)]);
    }
    for config in [
        concat!(
            "<!-- app.config.lr -->\n",
            "config {\n",
            "  target: Node(proxies: 1)        <!-- by: Ip needs it: see Deploying, under Hosts -->\n",
            "\n",
            "  env {\n",
            "    @masked string weatherKey\n",
            "  }\n",
            "\n",
            "  destinations {\n",
            "    weather: Destination { url: \"https://api.weather.example\", credentials: Bearer(env.weatherKey) }\n",
            "  }\n",
            "}\n",
        ),
        concat!(
            "<!-- app.config.lr -->\n",
            "config {\n",
            "  target: Vercel(plan: Pro)\n",
            "  publicUrl: \"https://todos.example\"\n",
            "  storage: Redis(env.cacheRedisUrl)\n",
            "  coordination: Redis(env.coordinationRedisUrl)\n",
            "\n",
            "  env {\n",
            "    @masked string cacheRedisUrl\n",
            "    @masked string coordinationRedisUrl\n",
            "  }\n",
            "}\n",
        ),
        "config {\n  redirects {\n    \"/old-blog/[slug]\": \"/blog/[slug]\"\n  }\n}\n",
    ] {
        println!("{config}");
        assert_no_errors(&[("app.config.lr", config)]);
    }
}

/// What people keep in one file of a kind, each used from the next: two components, a few tables with their
/// functions, and server functions that are private, exported and exposed.
#[test]
fn several_components_tables_and_server_functions_may_stand_in_their_file() {
    let tables = concat!(
        "tag Lists\n",
        "tag Todos\n",
        "newtype TodoId(string)\n",
        "record TodoList { string id; string name }\n",
        "record Todo { TodoId id; string listId; string title; boolean done = false }\n",
        "impl Todo { function string label() { return self.title } }\n",
        "number most = 50\n",
        "@reads(Lists)\n",
        "function List<TodoList> lists() { return [] }\n",
        "@reads(Todos)\n",
        "function List<Todo> ofList(string listId) { return firstOf([])? }\n",
        "@writes(Todos)\n",
        "function void add(string listId, string title) { }\n",
        "@reads()\n",
        "function List<Todo> firstOf(List<Todo> todos) { return todos.take(most) }\n",
    );
    let server = concat!(
        "import { Todo } from \"~/db/todos\"\n",
        "@public\n",
        "expose function List<Todo> listTodos(string listId) { return db.todos.ofList(listId)? }\n",
        "export function number countFor(string listId) { return size(listId)? }\n",
        "function number size(string listId) { return db.todos.ofList(listId).length? }\n",
    );
    let components = concat!(
        "import { Todo } from \"~/db/todos\"\n",
        "component TodoItem(Todo todo) { <li>@{todo.title}</li> }\n",
        "\n",
        "component TodoItems(List<Todo> todos) {\n",
        "  <ul>\n",
        "    @for (Todo todo of todos; key todo.id) { <TodoItem todo=@{todo} /> }\n",
        "  </ul>\n",
        "}\n",
    );
    let page = concat!(
        "import { Todo } from \"~/db/todos\"\n",
        "import { listTodos } from \"~/lib/todos.server\"\n",
        "import { TodoItems } from \"~/ui/todos.component\"\n",
        "page Todos(string list) {\n",
        "  derived List<Todo> todos = await listTodos(list)\n",
        "  <TodoItems todos=@{todos} />\n",
        "}\n",
    );
    assert_no_errors(&[
        ("db/todos.lr", tables),
        ("lib/todos.server.lr", server),
        ("ui/todos.component.lr", components),
        ("routes/[list]/page.lr", page),
    ]);
}
