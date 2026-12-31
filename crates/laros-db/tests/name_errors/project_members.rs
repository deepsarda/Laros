//! `db`, `env` and `content` are made of the project's own files, and "a name that isn't there at
//! all is an error at the name" (Language specification → Modules → Imports → Where a file is
//! found), wherever it's written: in a body, a default, a type, or the target of a `mock`.

use laros_diagnostics::{
    NoteId,
    messages::{F003, F028, F043, F045, F046, F047, S020},
};

use crate::{Expected, assert_errors, assert_no_errors, error, near_in_file, not_in_file};

/// The project the names are looked up in: two database files, one with no function, a
/// collection, and two `env` entries.
const PROJECT: [(&str, &str); 4] = [
    (
        "db/todos.lr",
        concat!(
            "record Todo { string id }\n",
            "tag Todos\n",
            "number conn = 1\n",
            "@reads()\n",
            "function number all() { return conn }\n",
            "@reads()\n",
            "function number count(number least) { return least }\n",
        ),
    ),
    ("db/shapes.lr", "record Shape { string id }\n"),
    (
        "recipes.content.lr",
        "collection Recipe from \"recipes/*.md\" { string title }\n",
    ),
    (
        "app.config.lr",
        "config { env { string databaseUrl; public string siteUrl = \"x\" } }\n",
    ),
];

/// Asserts that the file `path` has the errors `expected` beside [`PROJECT`], which has none.
#[track_caller]
fn assert_errors_in(path: &str, marked: &str, expected: &[Expected]) {
    let [todos, shapes, recipes, config] = PROJECT;
    assert_errors(&[todos, shapes, recipes, config, (path, marked)], expected);
}

/// [`assert_errors_in`], for the one statement `marked` in a server file's function.
#[track_caller]
fn assert_errors_at(marked: &str, expected: &[Expected]) {
    let src = format!("function void f() {{\n  log.info({marked})\n}}\n");
    assert_errors_in("lib/use.server.lr", &src, expected);
}

/// `F003`, for `Todos` or `TODOS`.
fn other_case() -> Expected {
    error(F003::Database { right: "db.todos" }).rewritten_as("todos")
}

#[test]
fn a_project_whose_names_are_all_there_has_no_error() {
    let [todos, shapes, recipes, config] = PROJECT;
    assert_no_errors(&[
        todos,
        shapes,
        recipes,
        config,
        (
            "db/index.lr",
            "@reads()\nfunction number all() { return 1 }\n",
        ),
        (
            "lib/use.server.lr",
            concat!(
                "import { Todo, Todos } from \"~/db/todos\"\n",
                "function List<Todo> f(string key = env.databaseUrl, number n = db.todos.all()?) {\n",
                "  number both = db.index.all()? + db.todos.count(1)?\n",
                "  log.info(env.siteUrl, both: both)\n",
                "  List<content.Recipe> recipes = content.Recipe.all()\n",
                "  return []\n",
                "}\n",
                "test \"counts\" {\n",
                "  mock db.todos.count => 1\n",
                "}\n",
            ),
        ),
    ]);
}

/// `F043`, for `db.nope`.
fn no_nope() -> Expected {
    let names = NoteId::Names.with(["shapes", "todos"]);
    error(F043::OtherNames {
        name: "nope",
        names,
    })
}

#[test]
fn a_name_no_file_of_db_has_offers_the_nearest_file_or_lists_them() {
    assert_errors_at("db.«nope».all()", &[no_nope()]);
    assert_errors_at(
        "db.«todo».all()",
        &[error(F043::Near {
            name: "todo",
            near: "todos",
        })
        .rewritten_to_do("todos")],
    );
    // One error, at the file: what a missing file declares is no question.
    assert_errors_at("db.«nope».all.x", &[no_nope()]);
    let use_it = "function void f() { log.info(db.«nope».all()) }\n";
    let no_files = error(F043::NoFiles { name: "nope" });
    assert_errors(&[("lib/use.server.lr", use_it)], &[no_files]);
}

/// The name is known all the same, so the one after it is looked up in that file.
#[test]
fn a_name_of_a_file_of_db_in_another_letter_case_is_rewritten() {
    let no_al = near_in_file("db/todos.lr", "al", "all");
    for (marked, expected) in [
        ("db.«Todos».all()?", vec![other_case()]),
        ("db.«TODOS».count(1)?", vec![other_case()]),
        ("db.«Todos».«al»()?", vec![other_case(), no_al]),
    ] {
        let src = format!("function number f() {{ return {marked} }}\n");
        assert_errors_in("lib/use.server.lr", &src, &expected);
    }
}

#[test]
fn a_function_a_database_file_doesnt_declare_offers_the_nearest_or_lists_what_it_has() {
    assert_errors_at(
        "db.todos.«al»()",
        &[near_in_file("db/todos.lr", "al", "all")],
    );
    assert_errors_at(
        "db.todos.«somethingElse»()",
        &[not_in_file(
            "db/todos.lr",
            "somethingElse",
            &["all", "count"],
        )],
    );
    assert_errors_at(
        "db.shapes.«area»()",
        &[error(F028::EmptyFile {
            file: "db/shapes.lr",
            name: "area",
        })],
    );
    // Without a call, it's as unknown.
    assert_errors_at("db.todos.«al»", &[near_in_file("db/todos.lr", "al", "all")]);
}

#[test]
fn a_database_file_with_one_function_says_so() {
    let index = (
        "db/index.lr",
        "@reads()\nfunction number all() { return 1 }\n",
    );
    assert_errors(
        &[
            index,
            (
                "lib/use.server.lr",
                "function void f() { log.info(db.index.«somethingElse»()) }\n",
            ),
        ],
        &[not_in_file("db/index.lr", "somethingElse", &["all"])],
    );
}

/// "Its functions are reached only from server code, as `db.<file>.<function>`", and "its types
/// and tags, from anywhere", by an import (What a module shares).
#[test]
fn a_name_a_database_file_declares_that_is_no_function_says_what_it_is() {
    let import_it = || {
        error(F045::Type {
            file: "db/todos.lr",
        })
    };
    assert_errors_at("db.todos.«Todo»", &[import_it()]);
    assert_errors_at("db.todos.«Todos»", &[import_it()]);
    assert_errors_at(
        "db.todos.«conn»",
        &[error(F045::ValueOfTheDatabase { name: "conn" })],
    );
}

#[test]
fn a_variable_env_doesnt_declare_offers_the_nearest_or_to_declare_it() {
    assert_errors_at(
        "env.«databaseUlr»",
        &[error(F046::Near {
            name: "databaseUlr",
            near: "databaseUrl",
        })
        .rewritten_to_do("databaseUrl")],
    );
    let unknown = |name: &str, line: &str| error(F046::Unknown { name, line });
    assert_errors_at("env.«port»", &[unknown("port", "string port")]);
    // One like a key's name is kept out of logs, whatever file reads it, and the browser's code only
    // reads a public one.
    assert_errors_at(
        "env.«mapsKey»",
        &[unknown("mapsKey", "@masked string mapsKey")],
    );
    for (name, line) in [
        ("port", "public string port"),
        ("mapsKey", "@masked string mapsKey"),
    ] {
        let page = format!("page Home() {{ <p>@{{env.«{name}»}}</p> }}\n");
        assert_errors_in("routes/page.lr", &page, &[unknown(name, line)]);
    }
}

/// The mistake is one error, and the variable is there for who reads it.
#[test]
fn a_variable_of_env_with_a_mut_before_it_is_declared() {
    let left_over = || {
        let found = NoteId::Quoted.with(["mut"]);
        error(S020::Leftover { found })
    };
    let config = "config {\n  env {\n    «mut» string host\n    public «mut» string site\n  }\n}\n";
    let used = "string host = env.host\nstring site = env.site\n";
    assert_errors(
        &[("app.config.lr", config), ("lib/use.server.lr", used)],
        &[left_over(), left_over()],
    );
}

#[test]
fn a_collection_no_content_file_declares_offers_the_nearest_or_to_declare_it() {
    assert_errors_at(
        "content.«Recip».all()",
        &[error(F047::Near {
            name: "Recip",
            near: "Recipe",
        })
        .rewritten_to_do("Recipe")],
    );
    assert_errors_at(
        "content.«Post».all()",
        &[error(F047::Unknown { name: "Post" })],
    );
    // As a type, too.
    assert_errors_in(
        "lib/use.lr",
        "function string f(content.Recipe r, List<content.«Post»> posts) { return r.title }\n",
        &[error(F047::Unknown { name: "Post" })],
    );
}

/// The same error at the same name in each other place an expression or a target goes: a
/// parameter's default, a record field's, a constant, an attribute's argument, a lambda, markup
/// and the target of a `mock`.
#[test]
fn a_missing_member_is_an_error_wherever_it_is_written() {
    let no_al = near_in_file("db/todos.lr", "al", "all");
    for marked in [
        "function void f(number n = db.todos.«al»()) { }\n",
        "record R { number n = db.todos.«al»() }\n",
        "number n = db.todos.«al»()\n",
        "@public @deadline(db.todos.«al»()) expose function void f() { }\n",
        "function void f() { log.info(() => db.todos.«al»()) }\n",
        "function Markup f() { return <p title=@{db.todos.«al»()}>a</p> }\n",
        "test \"t\" {\n  mock db.todos.«al» => 1\n}\n",
    ] {
        assert_errors_in("lib/use.server.lr", marked, std::slice::from_ref(&no_al));
    }
    assert_errors_in(
        "lib/use.server.lr",
        concat!(
            "test \"t\" {\n",
            "  mock db.«Todos».all => 1\n",
            "  mock db.«nope».all => 1\n",
            "}\n",
        ),
        &[other_case(), no_nope()],
    );
}

/// The syntax's error is the one: nothing is looked up for a name that isn't written.
#[test]
fn a_member_name_not_written_yet_is_one_syntax_error() {
    for (marked, before) in [
        ("db.", "db"),
        ("db.todos.", "todos"),
        ("env.", "env"),
        ("content.", "content"),
    ] {
        let before = NoteId::Quoted.with([before]);
        assert_errors_in(
            "lib/use.server.lr",
            &format!("function void f() {{\n  log.info({marked}«»)\n}}\n"),
            &[error(S020::AfterADot { before })],
        );
    }
}
