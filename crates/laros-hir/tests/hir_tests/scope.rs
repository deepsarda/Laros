//! Exhaustive tests for `FileExports`, `ProjectModules`, and `FileScope`.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{FilePath, Name};
use laros_diagnostics::Code;
use laros_hir::{
    AssetKind, DbLookup, DbModuleInfo, EnvVarInfo, ExportEntry, ExportVisibility, FileBinding,
    FileExports, FileKind, ImportKind, ItemKey, ItemKind, ItemTree, ProjectModules,
    ScopeDiagAnchor, classify_file_kind, compute_file_exports, lower_item_tree, resolve_file_scope,
};
use laros_syntax::parse_file;

use crate::{fp, render_diag_fix, render_diag_message};

#[test]
fn exports_project_modules_and_file_scope_exact_case_and_errors() {
    let db_path = fp("db/todos.lr");
    let srv_path = fp("routes/shop/todos.server.lr");
    let comp_path = fp("routes/shop/todo-item.component.lr");
    let cfg_path = fp("app.config.lr");
    let col_path = fp("content/blog.content.lr");
    let page_path = fp("routes/shop/page.lr");
    let binding_path = fp("bindings/notes.ts");
    let bad_binding_path = fp("lib/raw.ts");
    let img_path = fp("routes/shop/hero.png");

    let db_src = concat!(
        "record Todo { string id; string title }\n",
        "tag Todos\n",
        "@reads(Todos)\n",
        "function List<Todo> list() { return [] }\n",
    );
    let srv_src = concat!(
        "record Order { string id }\n",
        "expose function List<Order> listOrders() { return [] }\n",
        "export function number countOrders() { return 0 }\n",
        "function number secretHelper() { return 1 }\n",
    );
    let comp_src = "component TodoItem(string title) { <li>@{title}</li> }\n";
    let cfg_src = concat!(
        "config {\n",
        "  env {\n",
        "    public string appUrl = \"http://localhost:3000\"\n",
        "    string dbUrl\n",
        "  }\n",
        "}\n",
    );
    let col_src = "collection BlogPost from \"content/blog/*.md\" { string title }\n";

    let mut trees: BTreeMap<FilePath, ItemTree> = BTreeMap::new();
    let mut exports: BTreeMap<FilePath, FileExports> = BTreeMap::new();
    for (p, src) in [
        (&db_path, db_src),
        (&srv_path, srv_src),
        (&comp_path, comp_src),
        (&cfg_path, cfg_src),
        (&col_path, col_src),
    ] {
        let parsed = parse_file(src);
        assert_eq!(parsed.errors(), &[], "syntax errors in {p}");
        let (tree, _) = lower_item_tree(p, &parsed.syntax());
        let exp = compute_file_exports(classify_file_kind(p).kind, &tree);
        trees.insert(p.clone(), tree);
        exports.insert(p.clone(), exp);
    }

    // Complete `FileExports` for `db/todos.lr`.
    let todo_key = ItemKey {
        file: db_path.clone(),
        kind: ItemKind::Record,
        name: Name::new("Todo"),
        nth: 0,
        container: None,
    };
    let todos_tag_key = ItemKey {
        file: db_path.clone(),
        kind: ItemKind::Tag,
        name: Name::new("Todos"),
        nth: 0,
        container: None,
    };
    assert_eq!(
        exports[&db_path],
        FileExports {
            entries: BTreeMap::from([
                (
                    Name::new("Todo"),
                    ExportEntry {
                        name: Name::new("Todo"),
                        kind: ItemKind::Record,
                        item: todo_key.clone(),
                        visibility: ExportVisibility::AnyFile,
                    },
                ),
                (
                    Name::new("Todos"),
                    ExportEntry {
                        name: Name::new("Todos"),
                        kind: ItemKind::Tag,
                        item: todos_tag_key,
                        visibility: ExportVisibility::AnyFile,
                    },
                ),
            ]),
            private_names: BTreeSet::from([Name::new("list")]),
        }
    );

    // Complete `FileExports` for `routes/shop/todos.server.lr`.
    assert_eq!(
        exports[&srv_path],
        FileExports {
            entries: BTreeMap::from([
                (
                    Name::new("Order"),
                    ExportEntry {
                        name: Name::new("Order"),
                        kind: ItemKind::Record,
                        item: ItemKey {
                            file: srv_path.clone(),
                            kind: ItemKind::Record,
                            name: Name::new("Order"),
                            nth: 0,
                            container: None,
                        },
                        visibility: ExportVisibility::AnyFile,
                    },
                ),
                (
                    Name::new("countOrders"),
                    ExportEntry {
                        name: Name::new("countOrders"),
                        kind: ItemKind::Function,
                        item: ItemKey {
                            file: srv_path.clone(),
                            kind: ItemKind::Function,
                            name: Name::new("countOrders"),
                            nth: 0,
                            container: None,
                        },
                        visibility: ExportVisibility::ServerFilesOnly,
                    },
                ),
                (
                    Name::new("listOrders"),
                    ExportEntry {
                        name: Name::new("listOrders"),
                        kind: ItemKind::Function,
                        item: ItemKey {
                            file: srv_path.clone(),
                            kind: ItemKind::Function,
                            name: Name::new("listOrders"),
                            nth: 0,
                            container: None,
                        },
                        visibility: ExportVisibility::AnyFile,
                    },
                ),
            ]),
            private_names: BTreeSet::from([Name::new("secretHelper")]),
        }
    );

    // Complete `ProjectModules` structure.
    let file_list = vec![
        db_path.clone(),
        srv_path.clone(),
        comp_path.clone(),
        cfg_path.clone(),
        col_path.clone(),
        page_path.clone(),
        binding_path.clone(),
        bad_binding_path.clone(),
        img_path.clone(),
    ];
    let proj = ProjectModules::build(&file_list, |p| trees.get(p));
    let expected_db_info = DbModuleInfo {
        stem: Name::new("todos"),
        file: db_path.clone(),
        functions: BTreeSet::from([Name::new("list")]),
    };
    assert_eq!(
        proj,
        ProjectModules {
            db_files: BTreeMap::from([(Name::new("todos"), expected_db_info.clone())]),
            collections: BTreeMap::from([(Name::new("BlogPost"), col_path.clone())]),
            env_vars: BTreeMap::from([
                (
                    Name::new("appUrl"),
                    EnvVarInfo {
                        name: Name::new("appUrl"),
                        is_public: true,
                        has_default: true,
                    },
                ),
                (
                    Name::new("dbUrl"),
                    EnvVarInfo {
                        name: Name::new("dbUrl"),
                        is_public: false,
                        has_default: false,
                    },
                ),
            ]),
        }
    );
    assert_eq!(
        proj.lookup_db_file("todos"),
        DbLookup::Exact(&expected_db_info)
    );
    assert_eq!(
        proj.lookup_db_file("Todos"),
        DbLookup::WrongCase(&expected_db_info)
    );
    assert_eq!(proj.lookup_db_file("missing"), DbLookup::Missing);

    // Resolve imports inside `routes/shop/page.lr`.
    let page_src = concat!(
        "import { Todo } from \"~/db/todos\"\n",
        "import { TodoItem } from \"./Todo-Item.component\"\n",
        "import { Tod } from \"~/db/todos\"\n",
        "import { secretHelper } from \"./todos.server\"\n",
        "import { Missing } from \"./todo-itme.component\"\n",
        "import hero from \"./hero.png\"\n",
        "import { search } from \"~/bindings/notes.ts\"\n",
        "import { bad } from \"~/lib/raw.ts\"\n",
        "import \"leaflet/dist/leaflet.css\"\n",
        "page Shop() { <h1>Shop</h1> }\n",
    );
    let page_parse = parse_file(page_src);
    assert_eq!(page_parse.errors(), &[]);
    let (page_tree, _) = lower_item_tree(&page_path, &page_parse.syntax());
    assert_eq!(page_tree.imports.len(), 9);
    assert_eq!(page_tree.imports[8].kind, ImportKind::SideEffect);

    let scope = resolve_file_scope(&page_path, FileKind::Page, &page_tree, &file_list, |p| {
        exports.get(p)
    });

    // Assert COMPLETE `FileScope.bindings` map.
    let expected_bindings = BTreeMap::from([
        (Name::new("Missing"), FileBinding::ImportError),
        (
            Name::new("Shop"),
            FileBinding::LocalItem(ItemKey {
                file: page_path.clone(),
                kind: ItemKind::Page,
                name: Name::new("Shop"),
                nth: 0,
                container: None,
            }),
        ),
        (Name::new("Tod"), FileBinding::ImportError),
        (Name::new("Todo"), FileBinding::ImportedItem(todo_key)),
        (Name::new("TodoItem"), FileBinding::ImportError),
        (Name::new("bad"), FileBinding::ImportError),
        (
            Name::new("hero"),
            FileBinding::Asset {
                file: img_path,
                kind: AssetKind::Image,
            },
        ),
        (
            Name::new("search"),
            FileBinding::BindingFileExport {
                file: binding_path,
                export_name: Name::new("search"),
            },
        ),
        (Name::new("secretHelper"), FileBinding::ImportError),
    ]);
    assert_eq!(scope.bindings, expected_bindings);
    assert_eq!(
        scope.stylesheets,
        vec![String::from("leaflet/dist/leaflet.css")]
    );

    // Assert EXACT diagnostics: code, anchor, safe_replacement, rendered message, and rendered fix.
    let rendered: Vec<(Code, ScopeDiagAnchor, Option<&str>, String, String)> = scope
        .diagnostics
        .iter()
        .map(|d| {
            (
                d.code,
                d.anchor.clone(),
                d.safe_replacement.as_deref(),
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
            )
        })
        .collect();
    assert_eq!(
        rendered,
        vec![
            (
                Code::F003,
                ScopeDiagAnchor::ImportPath { import_idx: 1 },
                Some("\"./todo-item.component\""),
                String::from(
                    "./Todo-Item.component names the file routes/shop/todo-item.component.lr in another letter case"
                ),
                String::from("Write \"./todo-item.component\". laros fix writes it."),
            ),
            (
                Code::F004,
                ScopeDiagAnchor::ImportSpec {
                    import_idx: 2,
                    spec_idx: 0,
                },
                None,
                String::from("`Tod` isn't exported by `db/todos.lr`"),
                String::from("Did you mean `Todo`? It shares: Todo, Todos."),
            ),
            (
                Code::F004,
                ScopeDiagAnchor::ImportSpec {
                    import_idx: 3,
                    spec_idx: 0,
                },
                None,
                String::from("`secretHelper` isn't exported by `routes/shop/todos.server.lr`"),
                String::from(
                    "`secretHelper` is private to `routes/shop/todos.server.lr`. It shares: Order, countOrders, listOrders."
                ),
            ),
            (
                Code::F002,
                ScopeDiagAnchor::ImportPath { import_idx: 4 },
                None,
                String::from("no file `./todo-itme.component` exists in the project"),
                String::from(
                    "Check the path: there is no `routes/shop/todo-itme.component.lr`. Did you mean `todo-item.component.lr`?"
                ),
            ),
            (
                Code::F001,
                ScopeDiagAnchor::ImportPath { import_idx: 7 },
                None,
                String::from("binding file `lib/raw.ts` must live under `bindings/`"),
                String::from("Move this TypeScript binding file into `bindings/`."),
            ),
        ]
    );
}

#[test]
fn session_and_record_with_same_name_do_not_emit_duplicate_f005() {
    let path = fp("lib/auth.server.lr");
    let src = concat!(
        "record SessionData {\n",
        "  string userId\n",
        "}\n",
        "session SessionData\n",
    );
    let parsed = parse_file(src);
    assert_eq!(parsed.errors(), &[]);

    let (tree, _) = lower_item_tree(&path, &parsed.syntax());
    assert_eq!(tree.items.len(), 2);
    assert_eq!(tree.items[0].kind, ItemKind::Record);
    assert_eq!(tree.items[1].kind, ItemKind::Session);

    let scope = resolve_file_scope(
        &path,
        FileKind::Server,
        &tree,
        std::slice::from_ref(&path),
        |_| None,
    );
    assert_eq!(scope.diagnostics, vec![]);
    assert_eq!(
        scope.bindings,
        BTreeMap::from([(
            Name::new("SessionData"),
            FileBinding::LocalItem(tree.items[0].key.clone()),
        )])
    );

    let exp = compute_file_exports(FileKind::Server, &tree);
    assert_eq!(
        exp,
        FileExports {
            entries: BTreeMap::from([(
                Name::new("SessionData"),
                ExportEntry {
                    name: Name::new("SessionData"),
                    kind: ItemKind::Record,
                    item: tree.items[0].key.clone(),
                    visibility: ExportVisibility::AnyFile,
                },
            )]),
            private_names: BTreeSet::new(),
        }
    );
}

#[test]
fn project_modules_ignores_misplaced_db_subfolder_and_nested_app_config() {
    let bad_db = fp("db/sub/x.lr");
    let bad_cfg = fp("sub/app.config.lr");
    let good_db = fp("db/users.lr");

    let mut trees: BTreeMap<FilePath, ItemTree> = BTreeMap::new();
    for (p, src) in [
        (&bad_db, "function void hidden() {}\n"),
        (
            &bad_cfg,
            "config {\n  env {\n    public string leaked = \"x\"\n  }\n}\n",
        ),
        (&good_db, "function void find() {}\n"),
    ] {
        let parsed = parse_file(src);
        assert_eq!(parsed.errors(), &[]);
        let (tree, _) = lower_item_tree(p, &parsed.syntax());
        trees.insert(p.clone(), tree);
    }

    let file_list = vec![bad_db, bad_cfg, good_db.clone()];
    let proj = ProjectModules::build(&file_list, |p| trees.get(p));
    assert_eq!(
        proj,
        ProjectModules {
            db_files: BTreeMap::from([(
                Name::new("users"),
                DbModuleInfo {
                    stem: Name::new("users"),
                    file: good_db,
                    functions: BTreeSet::from([Name::new("find")]),
                },
            )]),
            collections: BTreeMap::new(),
            env_vars: BTreeMap::new(),
        }
    );
}
