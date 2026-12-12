//! Salsa isolation firewall tests: `project_modules`, `docs`, `style_css`,
//! sibling `impl` methods, and asset imports not querying bogus `.lr` paths.

use laros_base::Name;
use laros_db::{
    ItemId, LarosDb, body_kinds, body_resolution, docs, file_exports, file_items, file_scope,
    project_modules, style_css,
};
use laros_hir::DbLookup;

use crate::{DB_TODOS_SRC, PAGE_SRC, TODO_ITEM_SRC, executed_query_counts, fp, query_counts};

#[test]
fn firewall_project_modules_ignores_ordinary_and_db_body_edits_but_tracks_db_and_env_sigs() {
    let mut db = LarosDb::with_event_logging();

    let db_path = fp("db/todos.lr");
    let cfg_path = fp("app.config.lr");
    let comp_path = fp("components/card.component.lr");

    db.set_file(db_path.clone(), DB_TODOS_SRC);
    db.set_file(
        cfg_path.clone(),
        concat!(
            "config {\n",
            "  env {\n",
            "    public string appUrl = \"http://localhost:3000\"\n",
            "  }\n",
            "}\n",
        ),
    );
    db.set_file(
        comp_path.clone(),
        "component Card(string title) { <div>@{title}</div> }\n",
    );
    let fl = db.file_list();

    // Prime `project_modules`.
    let pm0 = project_modules(&db, fl);
    assert!(matches!(pm0.lookup_db_file("todos"), DbLookup::Exact(_)));
    assert!(pm0.env_vars.contains_key("appUrl"));
    let _ = executed_query_counts(&db);

    // 1. Editing an ordinary/component file MUST NOT re-run `project_modules` at all!
    db.set_file(
        comp_path,
        "component Card(string heading) { <section>@{heading}</section> }\n",
    );
    let pm1 = project_modules(&db, fl);
    assert_eq!(pm0, pm1);
    assert_eq!(executed_query_counts(&db), query_counts(&[]));

    // 2. Editing a `db/*.lr` function body backdates `file_items` -> `project_modules` MUST NOT re-run!
    let db_body_edit = DB_TODOS_SRC.replace("return []", "List<Todo> out = []; return out");
    db.set_file(db_path.clone(), db_body_edit);
    let pm2 = project_modules(&db, fl);
    assert_eq!(pm0, pm2);
    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[("parse", 1), ("file_items_with_map", 1), ("file_items", 1),])
    );

    // 3. Adding a new function to `db/todos.lr` changes `file_items` -> `project_modules` MUST re-run!
    let db_added_fn = format!("{DB_TODOS_SRC}@writes\nfunction void clear() {{}}\n");
    db.set_file(db_path, db_added_fn);
    let pm3 = project_modules(&db, fl);
    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[
            ("parse", 1),
            ("file_items_with_map", 1),
            ("file_items", 1),
            ("project_modules", 1),
        ])
    );
    let DbLookup::Exact(info) = pm3.lookup_db_file("todos") else {
        panic!(
            "expected Exact(todos), got {:?}",
            pm3.lookup_db_file("todos")
        );
    };
    assert!(info.functions.contains("list"));
    assert!(info.functions.contains("clear"));

    // 4. Adding an `env` var in `app.config.lr` changes `file_items` -> `project_modules` MUST re-run!
    db.set_file(
        cfg_path,
        concat!(
            "config {\n",
            "  env {\n",
            "    public string appUrl = \"http://localhost:3000\"\n",
            "    string dbUrl\n",
            "  }\n",
            "}\n",
        ),
    );
    let pm4 = project_modules(&db, fl);
    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[
            ("parse", 1),
            ("file_items_with_map", 1),
            ("file_items", 1),
            ("project_modules", 1),
        ])
    );
    assert!(pm4.env_vars.contains_key("dbUrl"));
}

#[test]
fn firewall_docs_edit_rebuilds_docs_only_and_backdates_semantic_queries() {
    let mut db = LarosDb::with_event_logging();

    let db_path = fp("db/todos.lr");
    let comp_path = fp("routes/todos/todo-item.component.lr");
    let page_path = fp("routes/todos/page.lr");

    db.set_file(db_path, DB_TODOS_SRC);
    let comp_sf = db.set_file(comp_path.clone(), TODO_ITEM_SRC);
    let page_sf = db.set_file(page_path, PAGE_SRC);
    let fl = db.file_list();

    let todo_key = file_items(&db, comp_sf).items[0].key.clone();
    let todo_id = ItemId::new(&db, todo_key.clone());

    assert_eq!(
        docs(&db, fl, todo_id).as_deref(),
        Some("Renders one todo row.")
    );
    let _ = file_exports(&db, comp_sf);
    let _ = file_scope(&db, fl, comp_sf);
    let _ = file_scope(&db, fl, page_sf);
    let _ = body_resolution(&db, fl, todo_id);
    let _ = body_kinds(&db, fl, todo_id);
    let _ = executed_query_counts(&db);

    // Edit ONLY the doc comment above `TodoItem`.
    let edited_doc = TODO_ITEM_SRC.replace(
        "<!-- Renders one todo row. -->",
        "<!-- Renders a single task item row with retry button. -->",
    );
    db.set_file(comp_path, edited_doc);

    let todo_id_after = ItemId::new(&db, todo_key);
    let new_doc = docs(&db, fl, todo_id_after);
    let _ = file_exports(&db, comp_sf);
    let _ = file_scope(&db, fl, comp_sf);
    let _ = file_scope(&db, fl, page_sf);
    let _ = body_resolution(&db, fl, todo_id_after);
    let _ = body_kinds(&db, fl, todo_id_after);

    assert_eq!(
        new_doc.as_deref(),
        Some("Renders a single task item row with retry button.")
    );
    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[
            ("parse", 1),
            ("file_items_with_map", 1),
            ("file_items", 1),
            ("file_item_source_map", 1),
            ("docs", 1),
            ("lowered_body_pair", 1),
            ("body", 1),
        ])
    );
}

#[test]
fn firewall_style_css_edit_rebuilds_style_css_without_re_running_exports_or_resolution() {
    let mut db = LarosDb::with_event_logging();

    let db_path = fp("db/todos.lr");
    let comp_path = fp("routes/todos/todo-item.component.lr");

    db.set_file(db_path, DB_TODOS_SRC);
    let comp_sf = db.set_file(comp_path.clone(), TODO_ITEM_SRC);
    let fl = db.file_list();

    let todo_key = file_items(&db, comp_sf).items[0].key.clone();
    let todo_id = ItemId::new(&db, todo_key.clone());

    let css_before = style_css(&db, fl, todo_id).expect("style block");
    let _ = file_exports(&db, comp_sf);
    let _ = body_resolution(&db, fl, todo_id);
    let _ = body_kinds(&db, fl, todo_id);
    let _ = executed_query_counts(&db);

    // Edit ONLY the CSS inside `style { ... }`.
    let edited_css = TODO_ITEM_SRC.replace(
        ".note { color: red; }",
        ".note { color: crimson; font-weight: 600; }",
    );
    db.set_file(comp_path, edited_css);

    let todo_id_after = ItemId::new(&db, todo_key);
    let css_after = style_css(&db, fl, todo_id_after).expect("style block");
    let _ = file_exports(&db, comp_sf);
    let _ = body_resolution(&db, fl, todo_id_after);
    let _ = body_kinds(&db, fl, todo_id_after);

    assert_ne!(css_before, css_after);
    assert_eq!(
        css_after.css,
        "\n    \n    .note { color: crimson; font-weight: 600; }\n  "
    );
    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[
            ("parse", 1),
            ("file_items_with_map", 1),
            ("file_items", 1),
            ("file_item_source_map", 1),
            ("lowered_body_pair", 1),
            ("body_source_map", 1),
            ("style_css", 1),
            ("body", 1),
        ])
    );
}

#[test]
fn firewall_editing_one_impl_method_body_does_not_re_run_sibling_method_resolution() {
    let mut db = LarosDb::with_event_logging();

    let path = fp("lib/money.lr");
    let src_v1 = concat!(
        "record Money { number cents }\n",
        "impl Money {\n",
        "  function boolean isZero() { return self.cents == 0 }\n",
        "  function number whole() { return self.cents / 100 }\n",
        "}\n",
    );
    let sf = db.set_file(path.clone(), src_v1);
    let fl = db.file_list();

    let tree = file_items(&db, sf);
    let impl_item = &tree.items[1];
    assert_eq!(impl_item.inner.len(), 2);
    let key_is_zero = impl_item.inner[0].key.clone();
    let key_whole = impl_item.inner[1].key.clone();
    assert_eq!(key_is_zero.name, Name::new("isZero"));
    assert_eq!(key_whole.name, Name::new("whole"));

    let id_is_zero = ItemId::new(&db, key_is_zero.clone());
    let id_whole = ItemId::new(&db, key_whole.clone());
    assert_eq!(body_resolution(&db, fl, id_is_zero).diagnostics, vec![]);
    assert_eq!(body_resolution(&db, fl, id_whole).diagnostics, vec![]);
    let _ = executed_query_counts(&db);

    // Edit ONLY `isZero`'s body with a different byte length so `whole`'s byte offsets shift.
    let src_v2 = src_v1.replace("self.cents == 0", "self.cents <= 1000");
    db.set_file(path, src_v2);

    let id_is_zero_2 = ItemId::new(&db, key_is_zero);
    let id_whole_2 = ItemId::new(&db, key_whole);
    assert_eq!(body_resolution(&db, fl, id_is_zero_2).diagnostics, vec![]);
    assert_eq!(body_resolution(&db, fl, id_whole_2).diagnostics, vec![]);

    // `body_resolution` runs ONLY ONCE (for `isZero`), NOT for sibling `whole`!
    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[
            ("parse", 1),
            ("file_items_with_map", 1),
            ("file_items", 1),
            ("file_item_source_map", 1),
            ("lowered_body_pair", 2),
            ("body", 2),
            ("body_resolution", 1),
        ])
    );
}

#[test]
fn asset_import_does_not_query_bogus_lr_path_in_file_at() {
    let mut db = LarosDb::with_event_logging();

    let img_path = fp("routes/shop/hero.png");
    let page_path = fp("routes/shop/page.lr");

    db.set_file(img_path, "");
    let page_sf = db.set_file(
        page_path,
        concat!(
            "import hero from \"./hero.png\"\n",
            "page Shop() { <img src=@{hero} alt=\"Hero\" /> }\n",
        ),
    );
    let fl = db.file_list();

    let scope = file_scope(&db, fl, page_sf);
    assert_eq!(scope.diagnostics, vec![]);

    // `file_at` must be called ONLY ONCE (for `routes/shop/hero.png`), NOT a second time
    // for a bogus `routes/shop/hero.png.lr` path!
    assert_eq!(
        executed_query_counts(&db),
        query_counts(&[
            ("file_kind", 1),
            ("parse", 1),
            ("file_items_with_map", 1),
            ("file_items", 1),
            ("file_at", 1),
            ("file_scope", 1),
        ])
    );
}
