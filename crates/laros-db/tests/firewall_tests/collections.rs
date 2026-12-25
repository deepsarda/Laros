//! What a content file's diagnostics run for. "A collection's name is unique in the app"
//! (API reference → 13.3 Files, folders and routes), so they read every collection of the project,
//! through `project_modules`. That query's answer changes when a `db/` function, a collection or
//! an `env` entry comes or goes (Compiler → 9. Incremental builds and the 50 ms target, the table
//! of queries), and each content file's diagnostics then run again. No other file's read it, and
//! an edit it backdates across reaches neither.

use laros_db::{LarosDb, front_end_diagnostics};
use laros_diagnostics::Code;

use crate::{
    CONFIG, Keys, REPARSE, executed_queries, forget_executed_queries, fp, nth_range, queries, shown,
};

const DB: &str = "db/todos.lr";
const BLOG: &str = "lib/blog.content.lr";
const NOTES: &str = "lib/notes.content.lr";
const PLAIN: &str = "lib/plain.lr";
const FILES: [&str; 4] = [DB, BLOG, NOTES, PLAIN];

const DB_SRC: &str = "@reads\nfunction number count() { return 1 }\n";
const NOTES_SRC: &str = "collection Note from \"notes/*.md\" { string title }\n";

/// A diagnostic of the project: its file, its bytes, its code and its message.
type Found = (String, Option<std::ops::Range<u32>>, Code, String);

/// The diagnostics of the project's four files, in the order of [`FILES`].
fn diagnostics(db: &LarosDb) -> Vec<Found> {
    let of = |path| {
        let file = db.laros_file(&fp(path)).expect("a Laros file");
        shown(db, &front_end_diagnostics(db, file))
    };
    FILES
        .into_iter()
        .flat_map(of)
        .map(|d| (d.at.0, d.at.1, d.code, d.message))
        .collect()
}

/// A project of a database file, two content files of a collection each and an ordinary file,
/// whose diagnostics were read once: there are none.
fn read_once() -> LarosDb {
    let mut db = LarosDb::with_event_logging();
    db.set_file(fp(DB), DB_SRC);
    db.set_file(
        fp(BLOG),
        "collection Post from \"posts/*.md\" { string title }\n",
    );
    db.set_file(fp(NOTES), NOTES_SRC);
    db.set_file(fp(PLAIN), "function number plain() { return 1 }\n");
    assert_eq!(diagnostics(&db), []);
    forget_executed_queries(&db);
    db
}

/// What ran since, by the project's files, `db/` and every declaration there is now.
fn ran(db: &LarosDb) -> Vec<(String, String)> {
    let keys = Keys::files(db, &FILES).path(db, CONFIG).folder(db, "db");
    executed_queries(
        db,
        &FILES.iter().fold(keys, |keys, path| keys.items(db, path)),
    )
}

/// The queries of a file's own that run when a declaration of it changed.
const ITEMS_CHANGED: &[&str] = &[
    "validate",
    "file_item_source_map",
    "file_scope_with_errors",
    "file_scope",
    "file_scope_errors",
    "front_end_diagnostics",
];

/// The queries that run once for a declaration that's new.
const NEW_ITEM: &[&str] = &[
    "lowered_body_pair",
    "body",
    "body_resolution",
    "lowered_signature_body_pair",
    "signature_body",
    "signature_resolution",
];

#[test]
fn a_database_function_added_runs_each_content_files_diagnostics_again_and_no_ordinary_files() {
    let mut db = read_once();
    db.set_file(
        fp(DB),
        format!("{DB_SRC}@reads\nfunction number total() {{ return 2 }}\n"),
    );
    assert_eq!(diagnostics(&db), []);
    assert_eq!(
        ran(&db),
        queries(&[
            (DB, REPARSE),
            (DB, ITEMS_CHANGED),
            ("total", NEW_ITEM),
            // The file's tree and its scope are new, so the declaration above is read and
            // resolved again, and comes out equal.
            ("count", &["lowered_body_pair", "body_resolution"]),
            (
                "count",
                &["lowered_signature_body_pair", "signature_resolution"],
            ),
            ("", &["project_modules"]),
            (BLOG, &["front_end_diagnostics"]),
            (NOTES, &["front_end_diagnostics"]),
        ])
    );
}

/// An edit that leaves the file's items as they were stops there: only that file's own
/// diagnostics run again, for the function's body.
#[test]
fn an_edit_inside_a_database_function_runs_no_content_files_diagnostics() {
    let mut db = read_once();
    db.set_file(fp(DB), DB_SRC.replace("return 1", "return 2"));
    assert_eq!(diagnostics(&db), []);
    assert_eq!(
        ran(&db),
        queries(&[
            (DB, &["parse", "file_items_with_map"]),
            (DB, &["validate", "front_end_diagnostics"]),
            ("count", &["lowered_body_pair", "body", "body_resolution"]),
            ("count", &["lowered_signature_body_pair"]),
        ])
    );
}

/// The first by path keeps the name, so an edit of `blog.content.lr` alone gives
/// `notes.content.lr` its error, and takes it away again.
#[test]
fn a_collection_given_a_name_another_has_is_that_files_error_until_its_renamed_back() {
    let mut db = read_once();
    let renamed = "collection Note from \"posts/*.md\" { string title }\n";
    let declared = |name| {
        vec![(
            NOTES.to_owned(),
            Some(nth_range(NOTES_SRC, name, 0)),
            Code::F005,
            format!(
                "`{name}` is already declared: it's a collection declared at lib/blog.content.lr:1"
            ),
        )]
    };
    for (source, name, expected) in [
        (renamed, "Note", declared("Note")),
        (
            "collection Post from \"posts/*.md\" { string title }\n",
            "Post",
            vec![],
        ),
    ] {
        db.set_file(fp(BLOG), source);
        assert_eq!(diagnostics(&db), expected, "{name}");
    }
}
