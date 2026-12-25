//! "A list of names is a scope of its own, so each name stands once in it: type parameters, a
//! record's or a case's fields, a union's cases, a `config`'s settings and `env` entries, a token
//! group. A record literal sets each field once, and a `config` each setting" (Language
//! specification → Declarations → Scope, rule 3). Each later one is an error at its name that
//! says where the first is.

use laros_diagnostics::{
    Arg, NoteId,
    messages::{F005, F048},
};

use crate::{Expected, assert_errors, assert_no_errors, error};

fn declared(name: &str, first: impl Into<Arg>) -> Expected {
    error(F005 { name, first })
}

/// "`title` is already set, at todo.lr:3".
fn set(name: &str, at: &str) -> Expected {
    error(F048 { name, line: at })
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
            declared("T", NoteId::TypeParameterOf.with(["first"])),
            declared("T", NoteId::TypeParameterOf.with(["Row"])),
            declared("U", NoteId::TypeParameterOf.with(["Row"])),
            declared("T", NoteId::TypeParameterOf.with(["Pair"])),
            declared("T", NoteId::TypeParameterOf.with(["Either"])),
            declared("T", NoteId::TypeParameterOf.with(["each"])),
            declared("T", NoteId::TypeParameterOf.with(["inner"])),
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
            declared("r", NoteId::FieldOf.with(["Circle"])),
            declared("Circle", NoteId::CaseOf.with(["Shape"])),
            declared("Square", NoteId::CaseOf.with(["Shape"])),
            declared("a", NoteId::FieldOf.with(["Square"])),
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
            declared("id", NoteId::FieldOf.with(["Todo"])),
            declared("id", NoteId::FieldOf.with(["Todo"])),
            declared("title", NoteId::FieldOf.with(["Post"])),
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
        &[declared(
            "key",
            NoteId::DeclaredAt.with([Arg::from(NoteId::AnEnvEntry), Arg::from("app.config.lr:3")]),
        )],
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
            declared(
                "text",
                NoteId::DeclaredAt.with([Arg::from(NoteId::ATokenEntry), Arg::from("tokens.lr:2")]),
            ),
            declared(
                "color",
                NoteId::DeclaredAt.with([Arg::from(NoteId::ATokenGroup), Arg::from("tokens.lr:2")]),
            ),
            declared(
                "text",
                NoteId::DeclaredAt.with([Arg::from(NoteId::ATokenEntry), Arg::from("tokens.lr:6")]),
            ),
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
            declared(
                "Recipe",
                NoteId::DeclaredAt
                    .with([Arg::from(NoteId::ACollection), Arg::from("a.content.lr:1")]),
            ),
            declared(
                "Recipe",
                NoteId::DeclaredAt.with([
                    Arg::from(NoteId::ACollection),
                    Arg::from("b/z.content.lr:1"),
                ]),
            ),
            declared(
                "Post",
                NoteId::DeclaredAt
                    .with([Arg::from(NoteId::ACollection), Arg::from("a.content.lr:2")]),
            ),
        ],
    );
}
