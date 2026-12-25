//! `db`, `env` and `content` are made of the project's own files, and "a name that isn't there at
//! all is an error at the name" (Language specification → Modules → Imports → Where a file is
//! found), wherever it's written: in a body, a default, a type, or the target of a `mock`.

use laros_diagnostics::Code;

use crate::{Expected, assert_errors, assert_no_errors, error, expected_found};

/// The project the names are looked up in: two database files, one with no function, a
/// collection, and two `env` entries.
const PROJECT: [(&str, &str); 4] = [
    (
        "db/todos.lr",
        concat!(
            "record Todo { string id }\n",
            "tag Todos\n",
            "number conn = 1\n",
            "@reads\n",
            "function number all() { return conn }\n",
            "@reads\n",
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

fn no_file(name: &str, fix: &str) -> Expected {
    error(
        Code::F043,
        &format!("db/ has no file {name}.lr, so there's no db.{name}"),
        fix,
    )
}

fn declares_no(file: &str, name: &str, fix: &str) -> Expected {
    error(Code::F044, &format!("{file} declares no {name}"), fix)
}

fn other_case(written: &str) -> Expected {
    error(
        Code::F042,
        &format!("db.{written} names the database file db/todos.lr in another letter case"),
        "Write db.todos. laros fix writes it.",
    )
    .rewritten_as("todos")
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
            "@reads\nfunction number all() { return 1 }\n",
        ),
        (
            "lib/use.server.lr",
            concat!(
                "import { Todo, Todos } from \"~/db/todos\"\n",
                "function List<Todo> f(string key = env.databaseUrl, number n = db.todos.all()) {\n",
                "  log.info(db.index.all(), db.todos.count(1), env.siteUrl)\n",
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

#[test]
fn a_name_no_file_of_db_has_offers_the_nearest_file_or_to_add_one() {
    assert_errors_at(
        "db.«nope».all()",
        &[no_file("nope", "Check the spelling, or add db/nope.lr.")],
    );
    assert_errors_at("db.«todo».all()", &[no_file("todo", "Did you mean todos?")]);
    // One error, at the file: what a missing file declares is no question.
    assert_errors_at(
        "db.«nope».all.x",
        &[no_file("nope", "Check the spelling, or add db/nope.lr.")],
    );
}

/// "error: db.Todos names the database file db/todos.lr in another letter case. … laros fix
/// writes it." The name is known all the same, so the one after it is looked up in that file.
#[test]
fn a_name_of_a_file_of_db_in_another_letter_case_is_rewritten() {
    assert_errors_at("db.«Todos».all()", &[other_case("Todos")]);
    assert_errors_at("db.«TODOS».count(1)", &[other_case("TODOS")]);
    assert_errors_at(
        "db.«Todos».«al»()",
        &[
            other_case("Todos"),
            declares_no("db/todos.lr", "al", "Did you mean all?"),
        ],
    );
}

#[test]
fn a_function_a_database_file_doesnt_declare_offers_the_nearest_or_lists_what_it_has() {
    assert_errors_at(
        "db.todos.«al»()",
        &[declares_no("db/todos.lr", "al", "Did you mean all?")],
    );
    assert_errors_at(
        "db.todos.«somethingElse»()",
        &[declares_no(
            "db/todos.lr",
            "somethingElse",
            "Its functions are all and count.",
        )],
    );
    assert_errors_at(
        "db.shapes.«area»()",
        &[declares_no("db/shapes.lr", "area", "It has no functions.")],
    );
    // Without a call, it's as unknown.
    assert_errors_at(
        "db.todos.«al»",
        &[declares_no("db/todos.lr", "al", "Did you mean all?")],
    );
}

#[test]
fn a_database_file_with_one_function_says_so() {
    let index = (
        "db/index.lr",
        "@reads\nfunction number all() { return 1 }\n",
    );
    assert_errors(
        &[
            index,
            (
                "lib/use.server.lr",
                "function void f() { log.info(db.index.«somethingElse»()) }\n",
            ),
        ],
        &[declares_no(
            "db/index.lr",
            "somethingElse",
            "Its only function is all.",
        )],
    );
}

/// "Its functions are reached only from server code, as `db.<file>.<function>`", and "its types
/// and tags, from anywhere", by an import (What a module shares).
#[test]
fn a_name_a_database_file_declares_that_is_no_function_says_what_it_is() {
    let is_a = |name: &str, what: &str, fix: &str| {
        error(
            Code::F045,
            &format!("db.todos reaches only the functions of db/todos.lr, and {name} is {what}"),
            fix,
        )
    };
    let import = |name: &str| format!("Import it: import {{ {name} }} from \"~/db/todos\".");
    assert_errors_at(
        "db.todos.«Todo»",
        &[is_a("Todo", "a record", &import("Todo"))],
    );
    assert_errors_at(
        "db.todos.«Todos»",
        &[is_a("Todos", "a tag", &import("Todos"))],
    );
    assert_errors_at(
        "db.todos.«conn»",
        &[is_a(
            "conn",
            "a constant",
            "Move it to a file that shares it.",
        )],
    );
}

#[test]
fn a_variable_env_doesnt_declare_offers_the_nearest_or_to_declare_it() {
    let env_has_no = |name: &str, fix: &str| error(Code::F046, &format!("env has no {name}"), fix);
    assert_errors_at(
        "env.«databaseUlr»",
        &[env_has_no("databaseUlr", "Did you mean databaseUrl?")],
    );
    assert_errors_at(
        "env.«port»",
        &[env_has_no(
            "port",
            "Check the spelling, or declare it in the env block of app.config.lr.",
        )],
    );
}

#[test]
fn a_collection_no_content_file_declares_offers_the_nearest_or_to_declare_it() {
    let content_has_no = |name: &str, fix: &str| {
        error(
            Code::F047,
            &format!(
                "content has no {name}: no .content.lr file declares a collection of that name"
            ),
            fix,
        )
    };
    assert_errors_at(
        "content.«Recip».all()",
        &[content_has_no("Recip", "Did you mean Recipe?")],
    );
    let declare = "Check the spelling, or declare it in a .content.lr file.";
    assert_errors_at("content.«Post».all()", &[content_has_no("Post", declare)]);
    // As a type, too.
    assert_errors_in(
        "lib/use.lr",
        "function string f(content.Recipe r, List<content.«Post»> posts) { return r.title }\n",
        &[content_has_no("Post", declare)],
    );
}

/// The same error at the same name in each other place an expression or a target goes: a
/// parameter's default, a record field's, a constant, an attribute's argument, a lambda, markup
/// and the target of a `mock`.
#[test]
fn a_missing_member_is_an_error_wherever_it_is_written() {
    let no_al = declares_no("db/todos.lr", "al", "Did you mean all?");
    for marked in [
        "function void f(number n = db.todos.«al»()) { }\n",
        "record R { number n = db.todos.«al»() }\n",
        "number n = db.todos.«al»()\n",
        "@check(db.todos.«al»()) function void f() { }\n",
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
        &[
            other_case("Todos"),
            no_file("nope", "Check the spelling, or add db/nope.lr."),
        ],
    );
}

/// The syntax's error is the one: nothing is looked up for a name that isn't written.
#[test]
fn a_member_name_not_written_yet_is_one_syntax_error() {
    for marked in ["db.", "db.todos.", "env.", "content."] {
        assert_errors_in(
            "lib/use.server.lr",
            &format!("function void f() {{\n  log.info({marked}«»)\n}}\n"),
            &[expected_found("a member name", ")")],
        );
    }
}
