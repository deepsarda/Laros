//! Salsa firewall tests for comment, body, signature, export, file-list, and `remove_file` edits.

use laros_db::{
    ItemId, LarosDb, body_kinds, body_resolution, body_source_map, docs, file_exports, file_items,
    file_kind, file_scope, project_modules, signature_body, signature_resolution,
};
use laros_diagnostics::Code;

use crate::{
    CONFIG, DB_TODOS_SRC, Keys, PAGE_SRC, REPARSE, SCOPE, Shown, TODO_ITEM_SRC, executed_queries,
    forget_executed_queries, fp, nth_range, queries, scope_errors, shown,
};

const DB: &str = "db/todos.lr";
const COMPONENT: &str = "routes/todos/todo-item.component.lr";
const PAGE: &str = "routes/todos/page.lr";

#[test]
fn firewall_comment_body_signature_export_and_file_list_edits() {
    let mut db = LarosDb::with_event_logging();

    let db_path = fp(DB);
    let comp_path = fp(COMPONENT);
    let page_path = fp(PAGE);

    let _db_sf = db.set_file(db_path, DB_TODOS_SRC);
    let comp_sf = db.set_file(comp_path.clone(), TODO_ITEM_SRC);
    let page_sf = db.set_file(page_path, PAGE_SRC);

    // Prime all queries on initial state.
    let comp_items = file_items(&db, comp_sf.laros(&db).expect("a Laros file"));
    let todo_key = comp_items.items[0].key.clone();
    let todo_id = ItemId::new(&db, todo_key.clone());

    assert_eq!(
        scope_errors(&db, page_sf.laros(&db).expect("a Laros file")).as_ref(),
        &[]
    );
    assert_eq!(body_resolution(&db, todo_id).diagnostics, vec![]);
    let kinds_initial = body_kinds(&db, todo_id);
    let bmap_initial = body_source_map(&db, todo_id);
    let doc_initial = docs(&db, todo_id);
    assert_eq!(doc_initial.as_deref(), Some("Renders one todo row."));
    let _pm = project_modules(&db);
    let _fk = file_kind(&db, comp_sf);
    let _ex = file_exports(&db, comp_sf.laros(&db).expect("a Laros file"));

    // Priming runs each query once per file or item it's asked for: every file is parsed, and
    // has its items and kind read, once; the page's scope looks up the component's file
    // (`file_at`) and reads its exports, and the component's the database's; the project's
    // modules list the files of `db/` and the content files, and look for the config file's `env`
    // names; and the component's body is lowered, mapped and resolved once.
    let keys = Keys::files(&db, &[DB, COMPONENT, PAGE])
        .item(todo_id, "TodoItem")
        .path(&db, CONFIG)
        .folder(&db, "db");
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (DB, REPARSE),
            (DB, &["file_kind", "file_at", "file_exports"]),
            (COMPONENT, REPARSE),
            (
                COMPONENT,
                &[
                    "file_kind",
                    "file_at",
                    "file_exports",
                    "file_scope_with_errors",
                    "file_scope",
                    "file_item_source_map",
                ],
            ),
            (PAGE, REPARSE),
            (PAGE, &["file_kind"]),
            (PAGE, SCOPE),
            (CONFIG, &["file_at"]),
            ("db/", &["files_in"]),
            ("", &["project_modules", "content_files", "env_names"]),
            (
                "TodoItem",
                &[
                    "lowered_body_pair",
                    "body",
                    "body_source_map",
                    "body_resolution",
                    "body_kinds",
                    "docs",
                ],
            ),
        ])
    );

    // =========================================================================
    // FIREWALL 1: Insert a comment + blank line inside `TodoItem` body.
    // Expected: `parse`, `file_items_with_map`, `file_items`, `file_item_source_map`,
    // `lowered_body_pair`, `body`, `body_source_map` run;
    // `file_kind`, `file_exports`, `file_scope`, `body_resolution`, `body_kinds`
    // MUST NOT EXECUTE (backdated)!
    // =========================================================================
    let with_comment = TODO_ITEM_SRC.replace(
        "      Failed(GaveUp(_))",
        "      <!-- shown when the save failed -->\n\n      Failed(GaveUp(_))",
    );
    db.set_file(comp_path.clone(), with_comment);

    let todo_id_1 = ItemId::new(&db, todo_key.clone());
    let _ = file_exports(&db, comp_sf.laros(&db).expect("a Laros file"));
    let _ = file_scope(&db, comp_sf.laros(&db).expect("a Laros file"));
    let _ = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    let _ = body_resolution(&db, todo_id_1);
    let kinds_after_comment = body_kinds(&db, todo_id_1);
    let bmap_after_comment = body_source_map(&db, todo_id_1);

    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (COMPONENT, REPARSE),
            (COMPONENT, &["file_item_source_map"]),
            (
                "TodoItem",
                &["lowered_body_pair", "body", "body_source_map"],
            ),
        ])
    );
    assert_eq!(kinds_initial, kinds_after_comment);
    assert_ne!(bmap_initial, bmap_after_comment);

    // =========================================================================
    // FIREWALL 2: Reword markup text inside `TodoItem` body.
    // Expected: `body` changes -> `body_resolution` & `body_kinds` run and come out
    // EQUAL (backdating downstream queries), while `file_exports` and `file_scope`
    // (including `page.lr`!) MUST NOT EXECUTE!
    // =========================================================================
    let res_before_reword = body_resolution(&db, todo_id_1);
    forget_executed_queries(&db);
    let reworded = TODO_ITEM_SRC.replace("Not saved. Try again", "Save failed. Retry");
    db.set_file(comp_path.clone(), reworded);

    let todo_id_2 = ItemId::new(&db, todo_key.clone());
    let _ = file_exports(&db, comp_sf.laros(&db).expect("a Laros file"));
    let _ = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    let res_after_reword = body_resolution(&db, todo_id_2);
    let kinds_after_reword = body_kinds(&db, todo_id_2);

    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (COMPONENT, REPARSE),
            (COMPONENT, &["file_item_source_map"]),
            (
                "TodoItem",
                &["lowered_body_pair", "body", "body_resolution", "body_kinds",],
            ),
        ])
    );
    assert_eq!(res_before_reword, res_after_reword);
    assert_eq!(kinds_initial, kinds_after_reword);

    // =========================================================================
    // FIREWALL 3: Rename a parameter (`retry` -> `again`) in `TodoItem`.
    // Expected: `file_items` changes -> `file_exports` runs and backdates ->
    // importing `page.lr`'s `file_scope` MUST NOT EXECUTE!
    // =========================================================================
    let renamed_param = TODO_ITEM_SRC.replace("retry", "again");
    db.set_file(comp_path.clone(), renamed_param);

    let _ = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[(COMPONENT, REPARSE), (COMPONENT, &["file_exports"])])
    );

    // =========================================================================
    // FIREWALL 4: Add an unrelated file (`lib/unrelated.lr`) to `FileList`.
    // Expected: `file_at` runs for queried import path and backdates ->
    // `page.lr`'s `file_scope` MUST NOT EXECUTE!
    // =========================================================================
    db.set_file(
        fp("lib/unrelated.lr"),
        "function number one() { return 1 }\n",
    );
    let _ = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[(COMPONENT, &["file_at"])])
    );

    // =========================================================================
    // FIREWALL 5: Rename the exported component (`TodoItem` -> `TodoRow`).
    // Expected: `file_exports` changes -> importing `page.lr`'s `file_scope`
    // MUST re-run and report exact F004!
    // =========================================================================
    let renamed_export = TODO_ITEM_SRC.replace("component TodoItem", "component TodoRow");
    db.set_file(comp_path, renamed_export);

    let page_errors_after = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (COMPONENT, REPARSE),
            (COMPONENT, &["file_exports"]),
            (PAGE, SCOPE),
        ])
    );
    // What a module shares: the page's import names what the file no longer declares, at the
    // name, and what it shares instead. `TodoRow` is too far from `TodoItem` for a "Did you
    // mean" line.
    assert_eq!(
        shown(&db, &page_errors_after),
        [Shown {
            code: Code::F028,
            at: (
                String::from("routes/todos/page.lr"),
                Some(nth_range(PAGE_SRC, "TodoItem", 0)),
            ),
            text: Some(String::from("TodoItem")),
            message: String::from("routes/todos/todo-item.component.lr declares no TodoItem"),
            fix: String::from("It shares TodoRow."),
            edit: None,
        }]
    );
}

#[test]
fn firewall_remove_file_backdates_unrelated_and_reports_missing_import_on_imported() {
    let mut db = LarosDb::with_event_logging();

    let comp_path = fp(COMPONENT);
    let page_path = fp(PAGE);
    let unrelated_path = fp("lib/unrelated.lr");

    db.set_file(comp_path.clone(), "component TodoItem() { <li /> }\n");
    let page_sf = db.set_file(page_path, PAGE_SRC);
    db.set_file(
        unrelated_path.clone(),
        "function number helper() { return 1 }\n",
    );

    // Prime `page.lr`'s `file_scope`.
    assert_eq!(
        scope_errors(&db, page_sf.laros(&db).expect("a Laros file")).as_ref(),
        &[]
    );
    let keys = Keys::files(&db, &[COMPONENT, PAGE, "lib/unrelated.lr"]);
    forget_executed_queries(&db);

    // Removing a non-existent file returns `false` and does not disturb `FileList`.
    assert!(!db.remove_file(&fp("lib/never-existed.lr")));
    let _ = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    assert_eq!(executed_queries(&db, &keys), queries(&[]));

    // Removing an unrelated file updates `FileList`, so `file_at` re-checks and backdates;
    // `page.lr`'s `file_scope` MUST NOT re-execute!
    assert!(db.remove_file(&unrelated_path));
    assert_eq!(
        scope_errors(&db, page_sf.laros(&db).expect("a Laros file")).as_ref(),
        &[]
    );
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[(COMPONENT, &["file_at"])])
    );

    // Removing the imported component file invalidates `file_at` -> `page.lr`'s `file_scope`
    // MUST re-run and emit exact `F002`!
    assert!(db.remove_file(&comp_path));
    let errors_after = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[(COMPONENT, &["file_at"]), (PAGE, SCOPE)])
    );
    // Imports: "./todo-itme.component names no file: there's no
    // routes/(app)/todos/todo-itme.component.lr." The folder holds only `page.lr`, nothing
    // close, so the fix is the check alone.
    assert_eq!(
        shown(&db, &errors_after),
        [Shown {
            code: Code::F002,
            at: (
                String::from("routes/todos/page.lr"),
                Some(nth_range(PAGE_SRC, "\"./todo-item.component\"", 0)),
            ),
            text: Some(String::from("\"./todo-item.component\"")),
            message: String::from(
                "./todo-item.component names no file: there's no routes/todos/todo-item.component.lr"
            ),
            fix: String::from("Check the path."),
            edit: None,
        }]
    );
}

#[test]
fn firewall_signature_body_and_resolution_backdate_on_comment_and_body_edits() {
    let mut db = LarosDb::with_event_logging();

    let path = fp("lib/range.lr");
    let src_v1 = concat!(
        "function number step(number from = 0, number to = from + 1) {\n",
        "  return to - from\n",
        "}\n",
    );
    let sf = db.set_file(path.clone(), src_v1);

    let fn_key = file_items(&db, sf.laros(&db).expect("a Laros file")).items[0]
        .key
        .clone();
    let fn_id = ItemId::new(&db, fn_key.clone());

    let sig_body_0 = signature_body(&db, fn_id);
    let sig_res_0 = signature_resolution(&db, fn_id);
    assert_eq!(sig_res_0.diagnostics, vec![]);
    let range = "lib/range.lr";
    let keys = Keys::files(&db, &[range]).item(fn_id, "step");
    forget_executed_queries(&db);

    // 1. Comment edit above/inside the function: `signature_body` backdates -> `signature_resolution` MUST NOT run!
    let with_comment = concat!(
        "<!-- computes step delta -->\n\n",
        "function number step(number from = 0, number to = from + 1) {\n",
        "  <!-- body comment -->\n",
        "  return to - from\n",
        "}\n",
    );
    db.set_file(path.clone(), with_comment);
    let fn_id_1 = ItemId::new(&db, fn_key.clone());
    let sig_body_1 = signature_body(&db, fn_id_1);
    let sig_res_1 = signature_resolution(&db, fn_id_1);
    assert_eq!(sig_body_0, sig_body_1);
    assert_eq!(sig_res_0, sig_res_1);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (range, REPARSE),
            (range, &["file_item_source_map"]),
            ("step", &["lowered_signature_body_pair", "signature_body"]),
        ])
    );

    // 2. Body-only edit (leaving signature byte offsets unchanged): even `lowered_signature_body_pair`
    //    backdates, so NEITHER `signature_body` NOR `signature_resolution` runs!
    let body_edited = concat!(
        "<!-- computes step delta -->\n\n",
        "function number step(number from = 0, number to = from + 1) {\n",
        "  number diff = to - from\n",
        "  return diff * 2\n",
        "}\n",
    );
    db.set_file(path.clone(), body_edited);
    let fn_id_2 = ItemId::new(&db, fn_key.clone());
    let sig_body_2 = signature_body(&db, fn_id_2);
    let sig_res_2 = signature_resolution(&db, fn_id_2);
    assert_eq!(sig_body_0, sig_body_2);
    assert_eq!(sig_res_0, sig_res_2);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (range, REPARSE),
            (range, &["file_item_source_map"]),
            ("step", &["lowered_signature_body_pair"]),
        ])
    );

    // 3. Editing a default expression in the signature DOES change `signature_body` ->
    //    `signature_resolution` MUST re-run and report `F009`!
    let sig_edited = concat!(
        "function number step(number from = to, number to = 1) {\n",
        "  number diff = to - from\n",
        "  return diff * 2\n",
        "}\n",
    );
    db.set_file(path, sig_edited);
    let fn_id_3 = ItemId::new(&db, fn_key);
    let sig_res_3 = signature_resolution(&db, fn_id_3);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (range, REPARSE),
            (range, &["file_item_source_map"]),
            (
                "step",
                &[
                    "lowered_signature_body_pair",
                    "signature_body",
                    "signature_resolution",
                ],
            ),
        ])
    );
    // Scope: "the default of `first` reads `last`, a parameter written after it."
    assert_eq!(
        shown(&db, &sig_res_3.diagnostics),
        [Shown {
            code: Code::F009,
            at: (
                String::from("lib/range.lr"),
                Some(nth_range(sig_edited, "to", 0)),
            ),
            text: Some(String::from("to")),
            message: String::from("the default of `from` reads `to`, a parameter written after it"),
            fix: String::from("Move `to` before `from`, or work the value out in the body."),
            edit: None,
        }]
    );
}
