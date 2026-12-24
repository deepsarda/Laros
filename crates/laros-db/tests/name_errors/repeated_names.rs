//! "A list of names is a scope of its own, so each name stands once in it: type parameters, a
//! record's or a case's fields, a union's cases, a `config`'s settings and `env` entries, a token
//! group. A record literal sets each field once, and a `config` each setting" (Language
//! specification → Declarations → Scope, rule 3). Each later one is an error at its name that
//! says where the first is.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error};

fn declared(name: &str, first: &str) -> Expected {
    error(
        Code::F005,
        &format!("`{name}` is already declared: it's {first}"),
        "Give this one another name.",
    )
}

/// "`title` is already set, at todo.lr:3".
fn set(name: &str, at: &str) -> Expected {
    error(
        Code::F048,
        &format!("`{name}` is already set, at {at}"),
        "Keep one of them.",
    )
}

#[test]
fn a_type_parameter_stands_once_in_its_declarations_list() {
    assert_errors(
        &[(
            "lib/a.component.lr",
            concat!(
                "function T first<T, «T»>(T x) { return x }\n",
                "component Row<T, U, «T», «U»>(T x, U y) { <p>a</p> }\n",
                "record Pair<T, «T»> { T x }\n",
                "union Either<T, «T»> = Left(T x) | Right\n",
                "record Todo { string id }\n",
                "impl Todo { function void each<T, «T»>(T x) { } }\n",
                "function void f() {\n",
                "  function T inner<T, «T»>(T x) { return x }\n",
                "}\n",
            ),
        )],
        &[
            declared("T", "a type parameter of `first`"),
            declared("T", "a type parameter of `Row`"),
            declared("U", "a type parameter of `Row`"),
            declared("T", "a type parameter of `Pair`"),
            declared("T", "a type parameter of `Either`"),
            declared("T", "a type parameter of `each`"),
            declared("T", "a type parameter of `inner`"),
        ],
    );
}

#[test]
fn a_case_stands_once_in_its_union_and_a_field_once_in_its_case() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "union Shape = Circle(number r, string «r») | Square | «Circle» | ",
                "«Square»(number a, number «a»)\n",
            ),
        )],
        &[
            declared("r", "a field of Circle"),
            declared("Circle", "a case of Shape"),
            declared("Square", "a case of Shape"),
            declared("a", "a field of Square"),
        ],
    );
    // "Two unions can each have a case `Missing`", and two cases a field of one name.
    assert_no_errors(&[(
        "lib/a.lr",
        "union A = Missing(string id) | Found(string id)\nunion B = Missing | Taken\n",
    )]);
}

#[test]
fn a_field_stands_once_in_its_record_and_in_its_collection() {
    assert_errors(
        &[
            (
                "lib/a.lr",
                "record Todo { string id; number «id» = 1; boolean done; string «id» }\n",
            ),
            (
                "lib/blog.content.lr",
                "collection Post from \"posts/*.md\" { string title; number «title» }\n",
            ),
        ],
        &[
            declared("id", "a field of Todo"),
            declared("id", "a field of Todo"),
            declared("title", "a field of Post"),
        ],
    );
}

#[test]
fn an_env_entry_stands_once_in_the_config() {
    assert_errors(
        &[(
            "app.config.lr",
            concat!(
                "config {\n",
                "  env {\n",
                "    string key\n",
                "    public string site = \"a\"\n",
                "    number? «key»\n",
                "  }\n",
                "}\n",
            ),
        )],
        &[declared("key", "an env entry declared at app.config.lr:3")],
    );
}

/// A block's settings are a list of their own, and so are the names of your own in one, where a name
/// and the string that spells it are the one name.
#[test]
fn a_setting_is_set_once_in_its_block() {
    assert_errors(
        &[(
            "app.config.lr",
            concat!(
                "config {\n",
                "  publicUrl: \"https://a.dev\"\n",
                "  «publicUrl»: \"https://b.dev\"\n",
                "  db { packages: [\"pg\"]; «packages»: [] }\n",
                "  «db» { packages: [] }\n",
                "  packagePlaces { \"a-b\": [Server]; «\"a-b\"»: []; c: [Server]; «\"c\"»: [] }\n",
                "}\n",
            ),
        )],
        &[
            set("publicUrl", "app.config.lr:2"),
            set("packages", "app.config.lr:4"),
            set("db", "app.config.lr:4"),
            set("a-b", "app.config.lr:6"),
            set("c", "app.config.lr:6"),
        ],
    );
}

#[test]
fn a_token_stands_once_in_its_group_and_a_group_once_in_its_block() {
    assert_errors(
        &[(
            "tokens.lr",
            concat!(
                "tokens {\n",
                "  color { text: \"#fff\"; «text»: \"#000\" }\n",
                "  space { text: 4px }\n",
                "  «color» { bg: \"#fff\" }\n",
                "}\n",
                "theme Dark { color { text: \"#000\"; «text»: \"#111\" } }\n",
            ),
        )],
        &[
            declared("text", "a token entry declared at tokens.lr:2"),
            declared("color", "a token group declared at tokens.lr:2"),
            declared("text", "a token entry declared at tokens.lr:6"),
        ],
    );
}

#[test]
fn a_record_literal_sets_each_field_once() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "record Todo { string id; number n }\n",
                "function void f(Todo t = Todo { id: \"1\", «id»: \"2\", n: 1 }) {\n",
                "  Todo a = Todo {\n",
                "    id: \"1\",\n",
                "    «id»: \"2\",\n",
                "    n: 1,\n",
                "    «id»: \"3\",\n",
                "  }\n",
                "  log.info(() => Todo { id: \"1\", n: 1, «n»: 2 }, a)\n",
                "}\n",
            ),
        )],
        // Each is told where the first one is, the third as the second.
        &[
            set("id", "lib/a.lr:2"),
            set("id", "lib/a.lr:4"),
            set("id", "lib/a.lr:4"),
            set("n", "lib/a.lr:9"),
        ],
    );
}

/// `content.Recipe` means one collection of the whole project, so a collection's name is one the
/// other content files can't have: the first by path keeps it.
#[test]
fn a_collections_name_stands_once_in_the_project() {
    assert_errors(
        &[
            (
                "a.content.lr",
                concat!(
                    "collection Recipe from \"r/*.md\" { string title }\n",
                    "collection Post from \"p/*.md\" { string title }\n",
                ),
            ),
            (
                "b/z.content.lr",
                concat!(
                    "collection «Recipe» from \"r/*.md\" { string title }\n",
                    "collection «Recipe» from \"r/*.md\" { string other }\n",
                ),
            ),
            (
                "c.content.lr",
                concat!(
                    "collection «Post» from \"p/*.md\" { string title }\n",
                    "collection Only from \"o/*.md\" { string title }\n",
                ),
            ),
            (
                "d.lr",
                "function void f() { log.info(content.Recipe.all(), content.Only.all()) }\n",
            ),
        ],
        &[
            declared("Recipe", "a collection declared at a.content.lr:1"),
            declared("Recipe", "a collection declared at b/z.content.lr:1"),
            declared("Post", "a collection declared at a.content.lr:2"),
        ],
    );
}
