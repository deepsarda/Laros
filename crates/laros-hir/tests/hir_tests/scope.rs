//! Exhaustive tests for `FileExports`, `ProjectModules`, and `FileScope`.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{FilePath, Name};
use laros_diagnostics::{
    ImportPart,
    messages::{F002, F003, F021, F028, F029},
};
use laros_hir::{
    AssetKind, DbLookup, DbModuleInfo, EnvVarInfo, ExportEntry, ExportVisibility, FileBinding,
    FileExports, FileKind, ImportKind, ItemKey, ItemKind, ItemName, ItemTree, ProjectModules,
    Shared, classify_file_kind, compute_file_exports, lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::resolve_scope_among;
use crate::{config_key, fp, import_at, quick_fix, render_diag_fix, render_diag_message, said_at};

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
        let parsed = parse_file(p, src);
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
        name: ItemName::Ident(Name::new("Todo")),
        nth: 0,
        container: None,
    };
    let todos_tag_key = ItemKey {
        file: db_path.clone(),
        kind: ItemKind::Tag,
        name: ItemName::Ident(Name::new("Todos")),
        nth: 0,
        container: None,
    };
    assert_eq!(
        exports[&db_path],
        FileExports {
            entries: vec![
                ExportEntry {
                    name: Name::new("Todo"),
                    kind: ItemKind::Record,
                    item: todo_key.clone(),
                    shared: Shared::None,
                    visibility: ExportVisibility::AnyFile,
                },
                ExportEntry {
                    name: Name::new("Todos"),
                    kind: ItemKind::Tag,
                    item: todos_tag_key,
                    shared: Shared::None,
                    visibility: ExportVisibility::AnyFile,
                },
            ],
            private_names: BTreeMap::from([(Name::new("list"), ItemKind::Function)]),
            refused_names: BTreeSet::new(),
        }
    );

    // Complete `FileExports` for `routes/shop/todos.server.lr`.
    assert_eq!(
        exports[&srv_path],
        FileExports {
            entries: vec![
                ExportEntry {
                    name: Name::new("Order"),
                    kind: ItemKind::Record,
                    item: ItemKey {
                        file: srv_path.clone(),
                        kind: ItemKind::Record,
                        name: ItemName::Ident(Name::new("Order")),
                        nth: 0,
                        container: None,
                    },
                    shared: Shared::None,
                    visibility: ExportVisibility::AnyFile,
                },
                ExportEntry {
                    name: Name::new("listOrders"),
                    kind: ItemKind::Function,
                    item: ItemKey {
                        file: srv_path.clone(),
                        kind: ItemKind::Function,
                        name: ItemName::Ident(Name::new("listOrders")),
                        nth: 0,
                        container: None,
                    },
                    shared: Shared::Expose,
                    visibility: ExportVisibility::AnyFile,
                },
                ExportEntry {
                    name: Name::new("countOrders"),
                    kind: ItemKind::Function,
                    item: ItemKey {
                        file: srv_path.clone(),
                        kind: ItemKind::Function,
                        name: ItemName::Ident(Name::new("countOrders")),
                        nth: 0,
                        container: None,
                    },
                    shared: Shared::Export,
                    visibility: ExportVisibility::AnyFile,
                },
            ],
            private_names: BTreeMap::from([(Name::new("secretHelper"), ItemKind::Function)]),
            refused_names: BTreeSet::new(),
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
        functions: BTreeMap::from([(
            Name::new("list"),
            ItemKey {
                file: db_path.clone(),
                kind: ItemKind::Function,
                name: ItemName::Ident(Name::new("list")),
                nth: 0,
                container: None,
            },
        )]),
    };
    assert_eq!(
        proj,
        ProjectModules {
            db_files: BTreeMap::from([(Name::new("todos"), expected_db_info.clone())]),
            collections: BTreeMap::from([(
                Name::new("BlogPost"),
                ItemKey {
                    file: col_path.clone(),
                    kind: ItemKind::Collection,
                    name: ItemName::Ident(Name::new("BlogPost")),
                    nth: 0,
                    container: None,
                },
            )]),
            env_vars: BTreeMap::from([
                (
                    Name::new("appUrl"),
                    EnvVarInfo {
                        config: config_key(),
                        name: Name::new("appUrl"),
                        is_public: true,
                    },
                ),
                (
                    Name::new("dbUrl"),
                    EnvVarInfo {
                        config: config_key(),
                        name: Name::new("dbUrl"),
                        is_public: false,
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
        "import { search as find } from \"~/bindings/notes.ts\"\n",
        "import { bad } from \"~/lib/raw.ts\"\n",
        "import \"leaflet/dist/leaflet.css\"\n",
        "import { Map as LeafletMap } from \"leaflet\"\n",
        "import notes from \"~/bindings/notes.ts\"\n",
        "import dayjs from \"dayjs\"\n",
        "page Shop() { <h1>Shop</h1> }\n",
    );
    let page_parse = parse_file(&page_path, page_src);
    assert_eq!(page_parse.errors(), &[]);
    let (page_tree, _) = lower_item_tree(&page_path, &page_parse.syntax());
    assert_eq!(page_tree.imports.len(), 12);
    assert_eq!(page_tree.imports[8].kind, ImportKind::SideEffect);

    let (scope, scope_errors) =
        resolve_scope_among(&page_path, FileKind::Page, &page_tree, &file_list, |p| {
            exports.get(p)
        });

    // Assert COMPLETE `FileScope.bindings` map.
    let expected_bindings = BTreeMap::from([
        (
            Name::new("LeafletMap"),
            FileBinding::PackageImport {
                package: String::from("leaflet"),
                export_name: Some(Name::new("Map")),
            },
        ),
        (Name::new("Missing"), FileBinding::ImportError),
        (
            Name::new("Shop"),
            FileBinding::LocalItem(ItemKey {
                file: page_path.clone(),
                kind: ItemKind::Page,
                name: ItemName::Ident(Name::new("Shop")),
                nth: 0,
                container: None,
            }),
        ),
        (Name::new("Tod"), FileBinding::ImportError),
        (Name::new("Todo"), FileBinding::ImportedItem(todo_key)),
        (Name::new("TodoItem"), FileBinding::ImportError),
        (Name::new("bad"), FileBinding::ImportError),
        (
            Name::new("dayjs"),
            FileBinding::PackageImport {
                package: String::from("dayjs"),
                export_name: None,
            },
        ),
        (
            Name::new("find"),
            FileBinding::BindingFileExport {
                file: binding_path.clone(),
                export_name: Name::new("search"),
            },
        ),
        (
            Name::new("hero"),
            FileBinding::Asset {
                file: img_path,
                kind: AssetKind::Image,
            },
        ),
        (
            Name::new("notes"),
            FileBinding::BindingFileExport {
                file: binding_path,
                export_name: Name::new("default"),
            },
        ),
        (Name::new("secretHelper"), FileBinding::ImportError),
    ]);
    assert_eq!(scope.bindings, expected_bindings);
    assert_eq!(
        scope.stylesheets,
        vec![String::from("leaflet/dist/leaflet.css")]
    );

    // Assert EXACT diagnostics: code, anchor, rendered message, rendered fix, and quick fix.
    let rendered: Vec<_> = scope_errors
        .iter()
        .map(|d| {
            let says = (
                d.code(),
                d.anchor.clone(),
                render_diag_message(&d.message),
                render_diag_fix(&d.message),
            );
            (says, quick_fix(d))
        })
        .collect();
    assert_eq!(
        rendered,
        vec![
            (
                said_at(
                    import_at(&page_tree, &page_path, 1, ImportPart::Path),
                    F003::Path {
                        right: "./todo-item.component"
                    }
                ),
                Some(String::from("safe: `\"./todo-item.component\"`"))
            ),
            (
                said_at(
                    import_at(&page_tree, &page_path, 2, ImportPart::Specifier(0)),
                    F028::Near {
                        name: "Tod",
                        file: "db/todos.lr",
                        near: "Todo"
                    }
                ),
                Some(String::from(
                    "not safe: `Todo` Replace [import ~/db/todos Imported(0)]"
                ))
            ),
            (
                said_at(
                    import_at(&page_tree, &page_path, 3, ImportPart::Specifier(0)),
                    F029::Server {
                        name: "secretHelper"
                    }
                ),
                None
            ),
            (
                said_at(
                    import_at(&page_tree, &page_path, 4, ImportPart::Path),
                    F002::Near {
                        found: "./todo-itme.component",
                        near: "./todo-item.component"
                    }
                ),
                Some(String::from("not safe: `\"./todo-item.component\"`"))
            ),
            (
                said_at(
                    import_at(&page_tree, &page_path, 7, ImportPart::Path),
                    F021 {}
                ),
                None
            ),
        ]
    );
}
