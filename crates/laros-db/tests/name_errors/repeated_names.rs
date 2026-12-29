//! "A list of names is a scope of its own, so each name stands once in it: type parameters, a
//! record's or a case's fields, a union's cases, a `config`'s settings and `env` entries, a token
//! group. A record literal sets each field once, and a `config` each setting" (Language
//! specification → Declarations → Scope, rule 3). Each later one is an error at its name that
//! says where the first is.

use laros_diagnostics::{Arg, NoteId, messages::F048, words::Place};

use crate::{Expected, assert_errors, assert_no_errors, declared, error, of_word, on_line};

/// `F048`, where the first `name` is on the line `line`.
fn set(name: &str, line: &str) -> Expected {
    error(F048 { name, line })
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
            declared("T", NoteId::TheTypeParameterOf.with(["first"])),
            declared("T", NoteId::TheTypeParameterOf.with(["Row"])),
            declared("U", NoteId::TheTypeParameterOf.with(["Row"])),
            declared("T", NoteId::TheTypeParameterOf.with(["Pair"])),
            declared("T", NoteId::TheTypeParameterOf.with(["Either"])),
            declared("T", NoteId::TheTypeParameterOf.with(["each"])),
            declared("T", NoteId::TheTypeParameterOf.with(["inner"])),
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
            declared("r", on_line(NoteId::TheField, "1")),
            declared("Circle", on_line(NoteId::TheCase, "1")),
            declared("Square", on_line(NoteId::TheCase, "1")),
            declared("a", on_line(NoteId::TheField, "1")),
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
            declared("id", on_line(NoteId::TheField, "1")),
            declared("id", on_line(NoteId::TheField, "1")),
            declared("title", on_line(NoteId::TheField, "1")),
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
        &[declared("key", on_line(NoteId::TheVariable, "3"))],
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
            set("publicUrl", "2"),
            set("packages", "4"),
            set("db", "4"),
            set("a-b", "6"),
            set("c", "6"),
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
            declared("text", on_line(NoteId::TheToken, "2")),
            declared("color", on_line(NoteId::TheTokenGroup, "2")),
            declared("text", on_line(NoteId::TheToken, "6")),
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
            set("id", "2"),
            set("id", "4"),
            set("id", "4"),
            set("n", "9"),
        ],
    );
}

/// A field that an error lost is still one of the record's, so the names behind it stay at their own places.
#[test]
fn a_field_set_twice_behind_one_that_was_lost_is_marked_at_its_own_name() {
    assert_errors(
        &[(
            "lib/a.lr",
            concat!(
                "record Todo { string id; number n }\n",
                "function void f(Todo todo) {\n",
                "  Todo a = Todo {\n",
                "    «...»todo,\n",
                "    id: \"1\",\n",
                "    «id»: \"2\",\n",
                "    n: 1,\n",
                "  }\n",
                "}\n",
            ),
        )],
        &[of_word("...", Place::Record), set("id", "5")],
    );
}

/// `content.Recipe` means one collection of the whole project, so a collection's name is one the
/// other content files can't have: the first by path keeps it.
#[test]
fn a_collections_name_stands_once_in_the_project() {
    let first =
        || NoteId::InTheFile.with([Arg::from(NoteId::TheCollection), Arg::from("a.content.lr")]);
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
            declared("Recipe", first()),
            // Its own file's stands first, and the reader has that one in front of them.
            declared("Recipe", on_line(NoteId::TheCollection, "1")),
            declared("Post", first()),
        ],
    );
}
