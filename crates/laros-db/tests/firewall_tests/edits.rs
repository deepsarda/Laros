//! Salsa firewall tests for comment, body, signature, export, file-list, and `remove_file` edits.

use laros_db::{
    ItemId, LarosDb, body_kinds, body_resolution, body_source_map, docs, file_exports, file_items,
    file_kind, file_scope, project_modules,
};
use laros_diagnostics::Code;

use crate::{DB_TODOS_SRC, PAGE_SRC, TODO_ITEM_SRC, executed_query_counts, fp, query_counts};

#[test]
fn firewall_comment_body_signature_export_and_file_list_edits() {
    let mut db = LarosDb::with_event_logging();

    let db_path = fp("db/todos.lr");
    let comp_path = fp("routes/todos/todo-item.component.lr");
    let page_path = fp("routes/todos/page.lr");

    let _db_sf = db.set_file(db_path, DB_TODOS_SRC);
    let comp_sf = db.set_file(comp_path.clone(), TODO_ITEM_SRC);
    let page_sf = db.set_file(page_path, PAGE_SRC);
    let fl = db.file_list();

    // Prime all queries on initial state.
    let comp_items = file_items(&db, comp_sf);
    let todo_key = comp_items.items[0].key.clone();
    let todo_id = ItemId::new(&db, todo_key.clone());

    assert_eq!(file_scope(&db, fl, page_sf).diagnostics, vec![]);
    assert_eq!(body_resolution(&db, fl, todo_id).diagnostics, vec![]);
    let kinds_initial = body_kinds(&db, fl, todo_id);
    let bmap_initial = body_source_map(&db, fl, todo_id);
    let doc_initial = docs(&db, fl, todo_id);
    assert_eq!(doc_initial.as_deref(), Some("Renders one todo row."));
    let _pm = project_modules(&db, fl);
    let _fk = file_kind(&db, comp_sf);
    let _ex = file_exports(&db, comp_sf);

    let initial_counts = executed_query_counts(&db);
    assert!(
        initial_counts.get("parse").copied().unwrap_or(0) >= 3,
        "expected initial priming to parse all 3 files, got: {initial_counts:?}"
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
    let _ = file_exports(&db, comp_sf);
    let _ = file_scope(&db, fl, comp_sf);
    let _ = file_scope(&db, fl, page_sf);
    let _ = body_resolution(&db, fl, todo_id_1);
    let kinds_after_comment = body_kinds(&db, fl, todo_id_1);
    let bmap_after_comment = body_source_map(&db, fl, todo_id_1);

    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[
            ("parse", 1),
            ("file_items_with_map", 1),
            ("file_items", 1),
            ("file_item_source_map", 1),
            ("lowered_body_pair", 1),
            ("body", 1),
            ("body_source_map", 1),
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
    let res_before_reword = body_resolution(&db, fl, todo_id_1);
    let _ = executed_query_counts(&db);
    let reworded = TODO_ITEM_SRC.replace("Not saved. Try again", "Save failed. Retry");
    db.set_file(comp_path.clone(), reworded);

    let todo_id_2 = ItemId::new(&db, todo_key.clone());
    let _ = file_exports(&db, comp_sf);
    let _ = file_scope(&db, fl, page_sf);
    let res_after_reword = body_resolution(&db, fl, todo_id_2);
    let kinds_after_reword = body_kinds(&db, fl, todo_id_2);

    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[
            ("parse", 1),
            ("file_items_with_map", 1),
            ("file_items", 1),
            ("file_item_source_map", 1),
            ("lowered_body_pair", 1),
            ("body", 1),
            ("body_resolution", 1),
            ("body_kinds", 1),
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

    let _ = file_scope(&db, fl, page_sf);
    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[
            ("parse", 1),
            ("file_items_with_map", 1),
            ("file_items", 1),
            ("file_exports", 1),
        ])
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
    let _ = file_scope(&db, fl, page_sf);
    assert_eq!(executed_query_counts(&db), query_counts(&[("file_at", 1)]));

    // =========================================================================
    // FIREWALL 5: Rename the exported component (`TodoItem` -> `TodoRow`).
    // Expected: `file_exports` changes -> importing `page.lr`'s `file_scope`
    // MUST re-run and report exact F004!
    // =========================================================================
    let renamed_export = TODO_ITEM_SRC.replace("component TodoItem", "component TodoRow");
    db.set_file(comp_path, renamed_export);

    let page_scope_after = file_scope(&db, fl, page_sf);
    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[
            ("parse", 1),
            ("file_items_with_map", 1),
            ("file_items", 1),
            ("file_exports", 1),
            ("file_scope", 1),
        ])
    );
    assert_eq!(page_scope_after.diagnostics.len(), 1);
    assert_eq!(page_scope_after.diagnostics[0].code, Code::F004);
}

#[test]
fn firewall_remove_file_backdates_unrelated_and_reports_f002_on_imported() {
    let mut db = LarosDb::with_event_logging();

    let comp_path = fp("routes/todos/todo-item.component.lr");
    let page_path = fp("routes/todos/page.lr");
    let unrelated_path = fp("lib/unrelated.lr");

    db.set_file(comp_path.clone(), "component TodoItem() { <li /> }\n");
    let page_sf = db.set_file(page_path, PAGE_SRC);
    db.set_file(
        unrelated_path.clone(),
        "function number helper() { return 1 }\n",
    );
    let fl = db.file_list();

    // Prime `page.lr`'s `file_scope`.
    assert_eq!(file_scope(&db, fl, page_sf).diagnostics, vec![]);
    let _ = executed_query_counts(&db);

    // Removing a non-existent file returns `false` and does not disturb `FileList`.
    assert!(!db.remove_file(&fp("lib/never-existed.lr")));
    let _ = file_scope(&db, fl, page_sf);
    assert_eq!(executed_query_counts(&db), query_counts(&[]));

    // Removing an unrelated file updates `FileList`, so `file_at` re-checks and backdates;
    // `page.lr`'s `file_scope` MUST NOT re-execute!
    assert!(db.remove_file(&unrelated_path));
    assert_eq!(file_scope(&db, fl, page_sf).diagnostics, vec![]);
    assert_eq!(executed_query_counts(&db), query_counts(&[("file_at", 1)]));

    // Removing the imported component file invalidates `file_at` -> `page.lr`'s `file_scope`
    // MUST re-run and emit exact `F002`!
    assert!(db.remove_file(&comp_path));
    let scope_after = file_scope(&db, fl, page_sf);
    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[("file_at", 1), ("file_scope", 1)])
    );
    assert_eq!(scope_after.diagnostics.len(), 1);
    assert_eq!(scope_after.diagnostics[0].code, Code::F002);
}
