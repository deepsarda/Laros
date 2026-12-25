//! Salsa firewall tests for the order of what a file shares. An import's error lists the shared
//! names in the order the file writes them (Language specification → Modules → What a module
//! shares: "It shares Todo and NewTodo. Did you mean Todo?"), so `file_exports` holds them in
//! written order: reordering two shared declarations changes it and re-runs every importer's
//! `file_scope`, while a comment, a body edit, or a move that keeps the shared names' order
//! still backdates at `file_items` or `file_exports`.

use laros_db::{LarosDb, file_exports};
use laros_diagnostics::{Arg, NoteId, messages::F028};
use laros_hir::ExportEntry;

use crate::{
    Keys, REPARSE, SCOPE, Shown, executed_queries, forget_executed_queries, fp, nth_range, queries,
    scope_errors, shown,
};

const DB: &str = "db/todos.lr";
const PAGE: &str = "routes/todos/page.lr";

const DB_SRC: &str = concat!(
    "record Todo { string id; string title }\n",
    "record NewTodo { string title }\n",
    "@reads\n",
    "function List<Todo> list() {\n",
    "  return []\n",
    "}\n",
);

const IMPORTER_SRC: &str = concat!(
    "import { Tod } from \"~/db/todos\"\n\n",
    "page Todos() {\n",
    "  <h1>Todos</h1>\n",
    "}\n",
);

/// The importer's one error: the name it imports isn't declared, and the fix lists what the
/// file shares, in the order given.
fn declares_no_tod(shares: impl Into<Arg>) -> Vec<Shown> {
    vec![Shown {
        at: (String::from(PAGE), Some(nth_range(IMPORTER_SRC, "Tod", 0))),
        text: Some(String::from("Tod")),
        edit: None,
        ..Shown::saying(F028::Near {
            name: "Tod",
            file: "db/todos.lr",
            names: shares,
            near: "Todo",
        })
    }]
}

fn entry_names(entries: &[ExportEntry]) -> Vec<String> {
    entries.iter().map(|e| e.name.to_string()).collect()
}

#[test]
fn reordering_shared_declarations_reruns_importers_while_comments_and_bodies_backdate() {
    let mut db = LarosDb::with_event_logging();
    let db_path = fp(DB);
    let db_sf = db.set_file(db_path.clone(), DB_SRC);
    let page_sf = db.set_file(fp(PAGE), IMPORTER_SRC);

    assert_eq!(
        entry_names(&file_exports(&db, db_sf.laros(&db).expect("a Laros file")).entries),
        ["Todo", "NewTodo"]
    );
    assert_eq!(
        shown(
            &db,
            &scope_errors(&db, page_sf.laros(&db).expect("a Laros file"))
        ),
        declares_no_tod(NoteId::BareNames.with(["Todo", "NewTodo"]))
    );
    let keys = Keys::files(&db, &[DB, PAGE]);
    forget_executed_queries(&db);

    // A comment inside a body: the item tree is unchanged, so `file_items` backdates and
    // neither `file_exports` nor the importer's `file_scope` runs.
    let with_comment = DB_SRC.replace("  return []", "  <!-- none yet -->\n\n  return []");
    db.set_file(db_path.clone(), with_comment);
    let _ = file_exports(&db, db_sf.laros(&db).expect("a Laros file"));
    let _ = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    assert_eq!(executed_queries(&db, &keys), queries(&[(DB, REPARSE)]));

    // A body edit: the same.
    let body_edit = DB_SRC.replace("return []", "return [Todo { id: \"1\", title: \"Milk\" }]");
    db.set_file(db_path.clone(), body_edit);
    let _ = file_exports(&db, db_sf.laros(&db).expect("a Laros file"));
    let _ = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    assert_eq!(executed_queries(&db, &keys), queries(&[(DB, REPARSE)]));

    // Moving the private function above the records changes the item tree's order, so
    // `file_exports` runs; the shared names keep their order, so it comes out equal and the
    // importer's `file_scope` doesn't run.
    let private_first = concat!(
        "@reads\n",
        "function List<Todo> list() {\n",
        "  return []\n",
        "}\n",
        "record Todo { string id; string title }\n",
        "record NewTodo { string title }\n",
    );
    db.set_file(db_path.clone(), private_first);
    assert_eq!(
        entry_names(&file_exports(&db, db_sf.laros(&db).expect("a Laros file")).entries),
        ["Todo", "NewTodo"]
    );
    let _ = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[(DB, REPARSE), (DB, &["file_exports"])])
    );

    // Swapping the two records changes what the file shares, in order: `file_exports` changes,
    // and the importer's `file_scope` runs again and lists them the new way.
    let swapped = concat!(
        "@reads\n",
        "function List<Todo> list() {\n",
        "  return []\n",
        "}\n",
        "record NewTodo { string title }\n",
        "record Todo { string id; string title }\n",
    );
    db.set_file(db_path, swapped);
    assert_eq!(
        entry_names(&file_exports(&db, db_sf.laros(&db).expect("a Laros file")).entries),
        ["NewTodo", "Todo"]
    );
    let after = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[(DB, REPARSE), (DB, &["file_exports"]), (PAGE, SCOPE),])
    );
    assert_eq!(
        shown(&db, &after),
        declares_no_tod(NoteId::BareNames.with(["NewTodo", "Todo"]))
    );
}
