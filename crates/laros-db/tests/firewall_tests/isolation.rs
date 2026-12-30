//! Salsa isolation firewall tests: `project_modules`, `docs`, `style_css`,
//! sibling `impl` methods, and asset imports not querying bogus `.lr` paths.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_db::{
    ItemId, LarosDb, body_kinds, body_resolution, docs, file_exports, file_items, file_scope,
    front_end_diagnostics, project_modules, style_css,
};
use laros_hir::{DbLookup, DbModuleInfo, EnvVarInfo, ItemKey, ItemKind, ItemName, ProjectModules};

use crate::{
    DB_TODOS_SRC, Keys, PAGE_SRC, REPARSE, SCOPE, TODO_ITEM_SRC, executed_queries,
    forget_executed_queries, fp, queries, scope_errors,
};

const DB: &str = "db/todos.lr";
const COMPONENT: &str = "routes/todos/todo-item.component.lr";
const PAGE: &str = "routes/todos/page.lr";

#[test]
fn firewall_project_modules_ignores_ordinary_and_db_body_edits_but_tracks_db_and_env_sigs() {
    let mut db = LarosDb::with_event_logging();

    let db_path = fp(DB);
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

    // Prime `project_modules`.
    let pm0 = project_modules(&db);
    assert!(matches!(pm0.lookup_db_file("todos"), DbLookup::Exact(_)));
    assert!(pm0.env_vars.contains_key("appUrl"));
    let config = "app.config.lr";
    let keys = Keys::files(&db, &[DB, config, "components/card.component.lr"]);
    forget_executed_queries(&db);

    // 1. Editing an ordinary/component file MUST NOT re-run `project_modules` at all!
    db.set_file(
        comp_path,
        "component Card(string heading) { <section>@{heading}</section> }\n",
    );
    let pm1 = project_modules(&db);
    assert_eq!(pm0, pm1);
    assert_eq!(executed_queries(&db, &keys), queries(&[]));

    // 2. Editing a `db/*.lr` function body backdates `file_items` -> `project_modules` MUST NOT re-run!
    let db_body_edit = DB_TODOS_SRC.replace("return []", "List<Todo> out = []; return out");
    db.set_file(db_path.clone(), db_body_edit);
    let pm2 = project_modules(&db);
    assert_eq!(pm0, pm2);
    assert_eq!(executed_queries(&db, &keys), queries(&[(DB, REPARSE)]));

    // 3. Adding a new function to `db/todos.lr` changes `file_items` -> `project_modules` MUST re-run!
    let db_added_fn = format!("{DB_TODOS_SRC}@writes()\nfunction void clear() {{}}\n");
    db.set_file(db_path, db_added_fn);
    let pm3 = project_modules(&db);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[(DB, REPARSE), ("", &["project_modules"])])
    );
    // The whole project's modules: `db.todos` now with both functions, and `env` unchanged.
    let todos = |functions: &[&str]| DbModuleInfo {
        stem: Name::new("todos"),
        file: fp("db/todos.lr"),
        functions: functions
            .iter()
            .map(|f| {
                let key = ItemKey {
                    file: fp("db/todos.lr"),
                    kind: ItemKind::Function,
                    name: ItemName::Ident(Name::new(f)),
                    nth: 0,
                    container: None,
                };
                (Name::new(f), key)
            })
            .collect(),
    };
    let env_var = |name: &str, is_public: bool| {
        (
            Name::new(name),
            EnvVarInfo {
                config: ItemKey {
                    file: fp("app.config.lr"),
                    kind: ItemKind::Config,
                    name: ItemName::Sole,
                    nth: 0,
                    container: None,
                },
                name: Name::new(name),
                is_public,
            },
        )
    };
    assert_eq!(
        *pm3,
        ProjectModules {
            db_files: BTreeMap::from([(Name::new("todos"), todos(&["clear", "list"]))]),
            collections: BTreeMap::new(),
            env_vars: BTreeMap::from([env_var("appUrl", true)]),
        }
    );
    assert_eq!(
        *pm0,
        ProjectModules {
            db_files: BTreeMap::from([(Name::new("todos"), todos(&["list"]))]),
            ..(*pm3).clone()
        }
    );

    // 4. Adding an `env` var in `app.config.lr` changes `file_items`, and so `env_names` ->
    //    `project_modules` MUST re-run!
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
    let pm4 = project_modules(&db);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[(config, REPARSE), ("", &["env_names", "project_modules"])])
    );
    // `dbUrl` is private; `db.todos` is as step 3 left it.
    assert_eq!(
        *pm4,
        ProjectModules {
            env_vars: BTreeMap::from([env_var("appUrl", true), env_var("dbUrl", false)]),
            ..(*pm3).clone()
        }
    );
}

#[test]
fn firewall_docs_edit_rebuilds_docs_only_and_backdates_semantic_queries() {
    let mut db = LarosDb::with_event_logging();

    let db_path = fp(DB);
    let comp_path = fp(COMPONENT);
    let page_path = fp(PAGE);

    db.set_file(db_path, DB_TODOS_SRC);
    let comp_sf = db.set_file(comp_path.clone(), TODO_ITEM_SRC);
    let page_sf = db.set_file(page_path, PAGE_SRC);

    let todo_key = file_items(&db, comp_sf.laros(&db).expect("a Laros file")).items[0]
        .key
        .clone();
    let todo_id = ItemId::new(&db, todo_key.clone());

    assert_eq!(docs(&db, todo_id).as_deref(), Some("Renders one todo row."));
    let _ = file_exports(&db, comp_sf.laros(&db).expect("a Laros file"));
    let _ = file_scope(&db, comp_sf.laros(&db).expect("a Laros file"));
    let _ = file_scope(&db, page_sf.laros(&db).expect("a Laros file"));
    let _ = body_resolution(&db, todo_id);
    let _ = body_kinds(&db, todo_id);
    let keys = Keys::files(&db, &[DB, COMPONENT, PAGE]).item(todo_id, "TodoItem");
    forget_executed_queries(&db);

    // Edit ONLY the doc comment above `TodoItem`.
    let edited_doc = TODO_ITEM_SRC.replace(
        "<!-- Renders one todo row. -->",
        "<!-- Renders a single task item row with retry button. -->",
    );
    db.set_file(comp_path, edited_doc);

    let todo_id_after = ItemId::new(&db, todo_key);
    let new_doc = docs(&db, todo_id_after);
    let _ = file_exports(&db, comp_sf.laros(&db).expect("a Laros file"));
    let _ = file_scope(&db, comp_sf.laros(&db).expect("a Laros file"));
    let _ = file_scope(&db, page_sf.laros(&db).expect("a Laros file"));
    let _ = body_resolution(&db, todo_id_after);
    let _ = body_kinds(&db, todo_id_after);

    assert_eq!(
        new_doc.as_deref(),
        Some("Renders a single task item row with retry button.")
    );
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (COMPONENT, REPARSE),
            (COMPONENT, &["file_item_source_map"]),
            ("TodoItem", &["docs", "lowered_body_pair", "body"]),
        ])
    );
}

#[test]
fn firewall_style_css_edit_rebuilds_style_css_without_re_running_exports_or_resolution() {
    let mut db = LarosDb::with_event_logging();

    let db_path = fp(DB);
    let comp_path = fp(COMPONENT);

    db.set_file(db_path, DB_TODOS_SRC);
    let comp_sf = db.set_file(comp_path.clone(), TODO_ITEM_SRC);

    let todo_key = file_items(&db, comp_sf.laros(&db).expect("a Laros file")).items[0]
        .key
        .clone();
    let todo_id = ItemId::new(&db, todo_key.clone());

    let css_before = style_css(&db, todo_id).expect("style block");
    let _ = file_exports(&db, comp_sf.laros(&db).expect("a Laros file"));
    let _ = body_resolution(&db, todo_id);
    let _ = body_kinds(&db, todo_id);
    let keys = Keys::files(&db, &[DB, COMPONENT]).item(todo_id, "TodoItem");
    forget_executed_queries(&db);

    // Edit ONLY the CSS inside `style { ... }`.
    let edited_css = TODO_ITEM_SRC.replace(
        ".note { color: red; }",
        ".note { color: crimson; font-weight: 600; }",
    );
    db.set_file(comp_path, edited_css);

    let todo_id_after = ItemId::new(&db, todo_key);
    let css_after = style_css(&db, todo_id_after).expect("style block");
    let _ = file_exports(&db, comp_sf.laros(&db).expect("a Laros file"));
    let _ = body_resolution(&db, todo_id_after);
    let _ = body_kinds(&db, todo_id_after);

    assert_ne!(css_before, css_after);
    assert_eq!(
        css_after.css,
        "\n    \n    .note { color: crimson; font-weight: 600; }\n  "
    );
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (COMPONENT, REPARSE),
            (COMPONENT, &["file_item_source_map"]),
            (
                "TodoItem",
                &["lowered_body_pair", "body", "body_source_map", "style_css"],
            ),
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

    let tree = file_items(&db, sf.laros(&db).expect("a Laros file"));
    let impl_item = &tree.items[1];
    assert_eq!(impl_item.inner.len(), 2);
    let key_is_zero = impl_item.inner[0].key.clone();
    let key_whole = impl_item.inner[1].key.clone();
    assert_eq!(key_is_zero.name, ItemName::Ident(Name::new("isZero")));
    assert_eq!(key_whole.name, ItemName::Ident(Name::new("whole")));

    let id_is_zero = ItemId::new(&db, key_is_zero.clone());
    let id_whole = ItemId::new(&db, key_whole.clone());
    assert_eq!(body_resolution(&db, id_is_zero).diagnostics, vec![]);
    assert_eq!(body_resolution(&db, id_whole).diagnostics, vec![]);
    let money = "lib/money.lr";
    let keys = Keys::files(&db, &[money])
        .item(id_is_zero, "isZero")
        .item(id_whole, "whole");
    forget_executed_queries(&db);

    // Edit ONLY `isZero`'s body with a different byte length so `whole`'s byte offsets shift.
    let src_v2 = src_v1.replace("self.cents == 0", "self.cents <= 1000");
    db.set_file(path, src_v2);

    let id_is_zero_2 = ItemId::new(&db, key_is_zero);
    let id_whole_2 = ItemId::new(&db, key_whole);
    assert_eq!(body_resolution(&db, id_is_zero_2).diagnostics, vec![]);
    assert_eq!(body_resolution(&db, id_whole_2).diagnostics, vec![]);

    // `body_resolution` runs for `isZero`, NOT for its sibling `whole`, whose body only moved!
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (money, REPARSE),
            (money, &["file_item_source_map"]),
            ("isZero", &["lowered_body_pair", "body", "body_resolution"]),
            ("whole", &["lowered_body_pair", "body"]),
        ])
    );
}

#[test]
fn asset_import_does_not_query_bogus_lr_path_in_file_at() {
    let mut db = LarosDb::with_event_logging();

    let image = "routes/shop/hero.png";
    let page = "routes/shop/page.lr";

    db.set_file(fp(image), "");
    let page_sf = db.set_file(
        fp(page),
        concat!(
            "import hero from \"./hero.png\"\n",
            "page Shop() { <img src=@{hero} alt=\"Hero\" /> }\n",
        ),
    );

    let errors = scope_errors(&db, page_sf.laros(&db).expect("a Laros file"));
    assert_eq!(errors.as_ref(), &[]);

    // `file_at` must be called ONLY ONCE (for `routes/shop/hero.png`), NOT a second time
    // for a bogus `routes/shop/hero.png.lr` path! The image itself is never parsed.
    let keys = Keys::files(&db, &[image, page]);
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            (image, &["file_at"]),
            (page, REPARSE),
            (page, &["file_kind"]),
            (page, SCOPE),
        ])
    );
}

#[test]
fn firewall_clean_front_end_diagnostics_backdates_without_re_executing_on_comment_edit() {
    let mut db = LarosDb::with_event_logging();

    let path = fp("lib/clean.lr");
    let src_v1 = concat!(
        "function number add(number a, number b) {\n",
        "  return a + b\n",
        "}\n",
    );
    let sf = db.set_file(path.clone(), src_v1);

    // Prime `front_end_diagnostics` on the clean file.
    assert_eq!(
        front_end_diagnostics(&db, sf.laros(&db).expect("a Laros file")).as_ref(),
        &[]
    );
    let keys = Keys::files(&db, &["lib/clean.lr"]).items(&db, "lib/clean.lr");
    forget_executed_queries(&db);

    // Edit ONLY a comment inside the function body and re-query `front_end_diagnostics`.
    // Because `front_end_diagnostics` avoids reading `parse` / `file_item_source_map` when
    // `file_scope_errors` is empty, all direct dependencies backdate and `front_end_diagnostics`
    // itself MUST NOT re-execute!
    let src_v2 = concat!(
        "function number add(number a, number b) {\n",
        "  <!-- simple sum -->\n",
        "  return a + b\n",
        "}\n",
    );
    db.set_file(path, src_v2);
    assert_eq!(
        front_end_diagnostics(&db, sf.laros(&db).expect("a Laros file")).as_ref(),
        &[]
    );
    // The signature is above the comment, so nothing of it moved: even its lowered pair is
    // equal, and `signature_body` doesn't run.
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            ("lib/clean.lr", REPARSE),
            ("lib/clean.lr", &["validate", "file_item_source_map"]),
            (
                "add",
                &["lowered_body_pair", "body", "lowered_signature_body_pair"],
            ),
        ])
    );
}
