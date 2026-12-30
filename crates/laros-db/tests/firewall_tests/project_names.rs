//! What runs `project_modules` again, the query behind `db.…`, `content.…` and `env.…`. It comes
//! out equal unless a `db/` function, a collection or an `env` entry came or went (Compiler → 9.
//! Incremental builds and the 50 ms target, the table of queries). It reads the config file
//! through `env_names`, each entry's name and whether it's `public`, and the file list through
//! `files_in` and `content_files`, so an entry's default and a file of another folder stop there.

use laros_db::{ItemId, LarosDb, body_resolution, file_items, project_modules};

use crate::{
    CONFIG, DB_TODOS_SRC, Keys, REPARSE, executed_queries, forget_executed_queries, fp, queries,
};

const DB: &str = "db/todos.lr";
const CONTENT: &str = "content/blog.content.lr";
const USER: &str = "lib/site.server.lr";

/// `site` reads an `env` entry, and `plain` names none of the project's modules.
const USER_SRC: &str = concat!(
    "function string site() { return env.appUrl }\n",
    "function number plain() { return 1 }\n",
);

const APP_URL: &str = "public string appUrl = \"a\"";
const DB_URL: &str = "string dbUrl";

/// The config file whose `env` block holds `entries`, one on each line.
fn config(entries: &[&str]) -> String {
    let lines: String = entries.iter().map(|e| format!("    {e}\n")).collect();
    format!("config {{\n  env {{\n{lines}  }}\n}}\n")
}

/// The names the project's modules hold: `db`'s files, `content`'s collections, and `env`'s
/// entries, a `public` one marked. Reading them also resolves each body of `USER`.
fn names(db: &LarosDb) -> [Vec<String>; 3] {
    let user = db.laros_file(&fp(USER)).expect("a Laros file");
    for item in &file_items(db, user).items {
        let id = ItemId::new(db, item.key.clone());
        assert_eq!(body_resolution(db, id).diagnostics, vec![]);
    }
    let modules = project_modules(db);
    [
        modules.db_files.keys().map(ToString::to_string).collect(),
        modules
            .collections
            .keys()
            .map(ToString::to_string)
            .collect(),
        modules
            .env_vars
            .iter()
            .map(|(name, var)| match var.is_public {
                true => format!("public {name}"),
                false => name.to_string(),
            })
            .collect(),
    ]
}

/// What [`names`] gives for the project [`read_once`] makes.
fn as_read() -> [Vec<&'static str>; 3] {
    [vec!["todos"], vec!["Post"], vec!["public appUrl", "dbUrl"]]
}

/// A project with a database file, a content file, a config file with two `env` entries and
/// `USER`, everything read once.
fn read_once() -> LarosDb {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(DB), DB_TODOS_SRC);
    db.set_file(
        fp(CONTENT),
        "collection Post from \"content/posts/*.md\" { string title }\n",
    );
    db.set_file(fp(CONFIG), config(&[APP_URL, DB_URL]));
    db.set_file(fp(USER), USER_SRC);
    assert_eq!(names(&db), as_read());
    forget_executed_queries(&db);
    db
}

/// What the queries of these tests run for: the project's four files, `path`, and `db/`.
fn keys(db: &LarosDb, path: &str) -> Keys {
    let files = [DB, CONTENT, CONFIG, USER].into_iter();
    let files: Vec<&str> = files.filter(|&file| file != path).chain([path]).collect();
    Keys::files(db, &files).items(db, USER).folder(db, "db")
}

/// Four edits change the config file's items and come out equal in `env_names`, which holds only
/// each entry's name and whether it's `public`: no name and no body is resolved again. A default
/// written differently doesn't even change the items.
#[test]
fn an_edit_of_the_config_that_moves_no_env_name_never_runs_the_projects_modules() {
    type ConfigEdit<'a> = (&'a str, [&'a str; 2], &'a [&'a str], &'a [&'a str]);
    let edits: [ConfigEdit<'_>; 5] = [
        (
            "a default added",
            [APP_URL, "string dbUrl = \"b\""],
            REPARSE,
            &["env_names"],
        ),
        (
            "a default removed",
            ["public string appUrl", DB_URL],
            REPARSE,
            &["env_names"],
        ),
        (
            "a default changed",
            ["public string appUrl = \"about\"", DB_URL],
            REPARSE,
            &[],
        ),
        // Same byte length and `ItemTree` has no written types, so `file_items_with_map` backdates.
        (
            "an entry's type",
            [APP_URL, "number dbUrl"],
            &["parse", "validate", "file_items_with_map"],
            &[],
        ),
        (
            "the entries in another order",
            [DB_URL, APP_URL],
            REPARSE,
            &["env_names"],
        ),
    ];
    for (what, entries, config_ran, ran) in edits {
        let mut db = read_once();
        db.set_file(fp(CONFIG), config(&entries));
        assert_eq!(names(&db), as_read(), "{what}");
        assert_eq!(
            executed_queries(&db, &keys(&db, CONFIG)),
            queries(&[(CONFIG, config_ran), ("", ran)]),
            "{what}"
        );
    }
}

/// A setting beside the `env` block, whose own value reads `env`, as `publicUrl` does.
#[test]
fn a_config_setting_added_never_runs_the_projects_modules() {
    let mut db = read_once();
    let entries = config(&[APP_URL, DB_URL]);
    let setting = entries.replace("config {\n", "config {\n  publicUrl: env.appUrl\n");
    assert_ne!(setting, entries);
    db.set_file(fp(CONFIG), setting);
    assert_eq!(names(&db), as_read());
    assert_eq!(
        executed_queries(&db, &keys(&db, CONFIG)),
        queries(&[(CONFIG, REPARSE), ("", &["env_names"])])
    );
}

/// "An entry of `env { }` added, removed or made `public`" runs `project_modules` again, and "so
/// the resolution of each body that names `env`": `site`'s, never `plain`'s.
#[test]
fn an_env_entry_added_removed_or_made_public_runs_the_projects_modules_again() {
    let edits: [(&str, &[&str], &[&str]); 4] = [
        (
            "an entry added",
            &[APP_URL, DB_URL, "string key"],
            &["public appUrl", "dbUrl", "key"],
        ),
        ("an entry removed", &[APP_URL], &["public appUrl"]),
        (
            "an entry made public",
            &[APP_URL, "public string dbUrl"],
            &["public appUrl", "public dbUrl"],
        ),
        (
            "an entry made private",
            &["string appUrl = \"a\"", DB_URL],
            &["appUrl", "dbUrl"],
        ),
    ];
    for (what, entries, env) in edits {
        let mut db = read_once();
        db.set_file(fp(CONFIG), config(entries));
        assert_eq!(
            names(&db),
            [vec!["todos"], vec!["Post"], env.to_vec()],
            "{what}"
        );
        assert_eq!(
            executed_queries(&db, &keys(&db, CONFIG)),
            queries(&[
                (CONFIG, REPARSE),
                ("", &["env_names", "project_modules"]),
                ("site", &["body_resolution"]),
            ]),
            "{what}"
        );
    }
}

/// The queries every change of the file list runs in this project: each file already looked up,
/// again, the files of `db/`, and the content files.
const LIST_READERS: [(&str, &[&str]); 6] = [
    (DB, &["file_at"]),
    (CONTENT, &["file_at"]),
    (CONFIG, &["file_at"]),
    (USER, &["file_at"]),
    ("db/", &["files_in"]),
    ("", &["content_files"]),
];

/// Adds the file `path` to the project, then removes it. The names the modules hold are `with`
/// while it's there, and what runs, beside [`LIST_READERS`], is `on_add` and then `on_remove`.
fn add_then_remove(
    path: &str,
    text: &str,
    with: [Vec<&str>; 3],
    on_add: &[(&str, &[&str])],
    on_remove: &[(&str, &[&str])],
) {
    let ran = |more: &[(&str, &[&str])]| queries(&[&LIST_READERS[..], more].concat());
    let mut db = read_once();
    db.set_file(fp(path), text);
    assert_eq!(names(&db), with, "{path} added");
    assert_eq!(
        executed_queries(&db, &keys(&db, path)),
        ran(on_add),
        "{path} added"
    );
    assert!(db.remove_file(&fp(path)));
    assert_eq!(names(&db), as_read(), "{path} removed");
    assert_eq!(
        executed_queries(&db, &keys(&db, path)),
        ran(on_remove),
        "{path} removed"
    );
}

/// A stylesheet, a component, a route, any other file, one whose name starts like the folder's, and a
/// collection's own Markdown.
#[test]
fn a_file_outside_db_that_declares_no_collection_never_runs_the_projects_modules() {
    for (path, text) in [
        ("styles/site.css", "body { color: red; }\n"),
        ("lib/sum.lr", "function number sum() { return 2 }\n"),
        ("db-sum.lr", "function number sum() { return 2 }\n"),
        (
            "components/card.component.lr",
            "component Card() { <p>a</p> }\n",
        ),
        ("routes/page.lr", "page Home() { <p>Hi</p> }\n"),
        ("content/posts/first.md", "---\ntitle: First\n---\n"),
    ] {
        add_then_remove(path, text, as_read(), &[], &[]);
    }
}

#[test]
fn a_database_file_added_or_removed_runs_the_projects_modules_again() {
    let path = "db/orders.lr";
    let again: [(&str, &[&str]); 2] = [("", &["project_modules"]), ("site", &["body_resolution"])];
    add_then_remove(
        path,
        "@reads()\nfunction number count() { return 0 }\n",
        [
            vec!["orders", "todos"],
            vec!["Post"],
            vec!["public appUrl", "dbUrl"],
        ],
        &[&again[..], &[(path, REPARSE), (path, &["file_at"])]].concat(),
        &again,
    );
}

/// The files of `db/` changed, so the modules are read again, but a file that isn't Laros adds
/// no name to them: they come out equal, and no body that names one is resolved again.
#[test]
fn a_file_of_db_that_is_no_laros_file_runs_the_projects_modules_and_nothing_past_them() {
    add_then_remove(
        "db/notes.md",
        "Ask first.\n",
        as_read(),
        &[("", &["project_modules"])],
        &[("", &["project_modules"])],
    );
}

/// A collection may be declared in any folder.
#[test]
fn a_content_file_added_or_removed_runs_the_projects_modules_again() {
    let path = "lib/notes.content.lr";
    let again: [(&str, &[&str]); 2] = [("", &["project_modules"]), ("site", &["body_resolution"])];
    add_then_remove(
        path,
        "collection Note from \"lib/notes/*.md\" { string title }\n",
        [
            vec!["todos"],
            vec!["Note", "Post"],
            vec!["public appUrl", "dbUrl"],
        ],
        &[&again[..], &[(path, REPARSE), (path, &["file_at"])]].concat(),
        &again,
    );
}

/// "Until the rename, the compiler checks the file as what its name was meant to say", so
/// `App.Config.lr` is the project's config file while no file is named `app.config.lr`, whose
/// entries win as soon as one is. With neither, `env` holds nothing.
#[test]
fn the_config_file_in_another_letter_case_is_read_only_while_none_has_the_exact_name() {
    let mut db = read_once();
    let env = |db: &LarosDb| {
        project_modules(db)
            .env_vars
            .keys()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    };
    db.set_file(fp("App.Config.lr"), config(&["string other"]));
    assert_eq!(env(&db), ["appUrl", "dbUrl"]);
    assert!(db.remove_file(&fp(CONFIG)));
    assert_eq!(env(&db), ["other"]);
    db.set_file(fp("App.Config.lr"), config(&["string another"]));
    assert_eq!(env(&db), ["another"]);
    assert!(db.remove_file(&fp("App.Config.lr")));
    assert_eq!(env(&db), Vec::<String>::new());
    db.set_file(fp(CONFIG), config(&["string last"]));
    assert_eq!(env(&db), ["last"]);
}
