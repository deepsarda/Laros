//! Regression tests for `FileScope` and `ProjectModules`: namespace imports,
//! `session` + `record` same-name coexistence, and misplaced `db/` / `app.config.lr` filtering.

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{FilePath, Name};
use laros_diagnostics::{Anchor, Code, ImportPart};
use laros_hir::{
    DbModuleInfo, ExportEntry, ExportVisibility, FileBinding, FileExports, FileKind, ImportKind,
    ImportTarget, ItemKey, ItemKind, ItemName, ItemTree, ProjectModules, compute_file_exports,
    lower_item_tree, resolve_file_scope,
};
use laros_syntax::parse_file;

use crate::{fp, import_at, render_diag_fix, render_diag_message, safe_replacement};

#[test]
fn session_and_record_with_same_name_do_not_emit_duplicate_f005() {
    let path = fp("lib/auth.server.lr");
    let src = concat!(
        "record SessionData {\n",
        "  string userId\n",
        "}\n",
        "session SessionData\n",
    );
    let parsed = parse_file(&path, src);
    assert_eq!(parsed.errors(), &[]);

    let (tree, _) = lower_item_tree(&path, &parsed.syntax());
    assert_eq!(tree.items.len(), 2);
    assert_eq!(tree.items[0].kind(), ItemKind::Record);
    assert_eq!(tree.items[1].kind(), ItemKind::Session);

    let (scope, scope_errors) = resolve_file_scope(
        &path,
        FileKind::Server,
        &tree,
        std::slice::from_ref(&path),
        |_| None,
    );
    assert_eq!(scope_errors, vec![]);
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
            entries: vec![ExportEntry {
                name: Name::new("SessionData"),
                kind: ItemKind::Record,
                item: tree.items[0].key.clone(),
                visibility: ExportVisibility::AnyFile,
            }],
            private_names: BTreeMap::new(),
            refused_names: BTreeSet::new(),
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
        let parsed = parse_file(p, src);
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
                    file: good_db.clone(),
                    functions: BTreeMap::from([(
                        Name::new("find"),
                        ItemKey {
                            file: good_db,
                            kind: ItemKind::Function,
                            name: ItemName::Ident(Name::new("find")),
                            nth: 0,
                            container: None,
                        },
                    )]),
                },
            )]),
            collections: BTreeMap::new(),
            env_vars: BTreeMap::new(),
        }
    );
}

#[test]
fn namespace_imports_bind_laros_package_and_ts_binding_targets_without_diagnostics() {
    let srv_path = fp("routes/shop/todos.server.lr");
    let binding_path = fp("bindings/notes.ts");
    let page_path = fp("routes/shop/page.lr");

    let srv_parse = parse_file(&srv_path, "expose function number count() { return 0 }\n");
    assert_eq!(srv_parse.errors(), &[]);
    let (srv_tree, _) = lower_item_tree(&srv_path, &srv_parse.syntax());
    let srv_exports = compute_file_exports(FileKind::Server, &srv_tree);

    let page_src = concat!(
        "import * as ns from \"./todos.server\"\n",
        "import * as d3 from \"d3\"\n",
        "import * as b from \"~/bindings/notes.ts\"\n",
        "page Shop() { <h1>Shop</h1> }\n",
    );
    let page_parse = parse_file(&page_path, page_src);
    assert_eq!(page_parse.errors(), &[]);
    let (page_tree, _) = lower_item_tree(&page_path, &page_parse.syntax());

    assert_eq!(
        page_tree
            .imports
            .iter()
            .map(|imp| (&imp.kind, imp.path.as_deref()))
            .collect::<Vec<_>>(),
        vec![
            (
                &ImportKind::Namespace(Name::new("ns")),
                Some("./todos.server")
            ),
            (&ImportKind::Namespace(Name::new("d3")), Some("d3")),
            (
                &ImportKind::Namespace(Name::new("b")),
                Some("~/bindings/notes.ts")
            ),
        ]
    );

    let file_list = vec![srv_path.clone(), binding_path.clone(), page_path.clone()];
    let (scope, scope_errors) =
        resolve_file_scope(&page_path, FileKind::Page, &page_tree, &file_list, |p| {
            if p == &srv_path {
                Some(&srv_exports)
            } else {
                None
            }
        });

    assert_eq!(scope_errors, vec![]);
    assert_eq!(scope.stylesheets, Vec::<String>::new());
    assert_eq!(
        scope.bindings,
        BTreeMap::from([
            (
                Name::new("Shop"),
                FileBinding::LocalItem(ItemKey {
                    file: page_path,
                    kind: ItemKind::Page,
                    name: ItemName::Ident(Name::new("Shop")),
                    nth: 0,
                    container: None,
                }),
            ),
            (
                Name::new("b"),
                FileBinding::ImportedNamespace {
                    target: ImportTarget::BindingFile(binding_path),
                },
            ),
            (
                Name::new("d3"),
                FileBinding::ImportedNamespace {
                    target: ImportTarget::Package(String::from("d3")),
                },
            ),
            (
                Name::new("ns"),
                FileBinding::ImportedNamespace {
                    target: ImportTarget::LarosFile {
                        file: srv_path,
                        path: String::from("./todos.server"),
                    },
                },
            ),
        ])
    );
}

#[test]
fn file_scope_enforces_visibility_rejects_local_extensions_and_disallows_default_lr_imports() {
    let db_path = fp("db/todos.lr");
    let srv_path = fp("routes/shop/todos.server.lr");
    let page_path = fp("routes/shop/page.lr");
    let comp_path = fp("routes/shop/card.component.lr");
    let ord_path = fp("lib/util.lr");

    let db_parse = parse_file(&db_path, "record Todo { string id }\n");
    let srv_parse = parse_file(
        &srv_path,
        concat!(
            "expose function number listOrders() { return 0 }\n",
            "export function number countOrders() { return 0 }\n",
        ),
    );
    let page_parse = parse_file(&page_path, "page Shop() { <h1>Shop</h1> }\n");
    assert_eq!(db_parse.errors(), &[]);
    assert_eq!(srv_parse.errors(), &[]);
    assert_eq!(page_parse.errors(), &[]);

    let (db_tree, _) = lower_item_tree(&db_path, &db_parse.syntax());
    let (srv_tree, _) = lower_item_tree(&srv_path, &srv_parse.syntax());
    let (page_tree, _) = lower_item_tree(&page_path, &page_parse.syntax());

    let db_exp = compute_file_exports(FileKind::Database, &db_tree);
    let srv_exp = compute_file_exports(FileKind::Server, &srv_tree);
    let page_exp = compute_file_exports(FileKind::Page, &page_tree);

    let exports = BTreeMap::from([
        (db_path.clone(), db_exp),
        (srv_path.clone(), srv_exp),
        (page_path.clone(), page_exp),
    ]);
    let file_list = vec![
        db_path.clone(),
        srv_path.clone(),
        page_path.clone(),
        comp_path.clone(),
        ord_path.clone(),
    ];

    // 1. Component file importing a server file's `export` (`countOrders`), which any file may
    //    import (Modules → Imports, rule 13: what's checked is each call), rejected local
    //    extensions (`.lr`, `.json`, `.css`, `.woff2`), local side-effect CSS, and a default `.lr`
    //    import.
    let comp_src = concat!(
        "import { countOrders } from \"./todos.server\"\n",
        "import { Todo } from \"~/db/todos.lr\"\n",
        "import data from \"./data.json\"\n",
        "import styles from \"./local.css\"\n",
        "import font from \"./font.woff2\"\n",
        "import \"./local.css\"\n",
        "import TodoDef from \"~/db/todos\"\n",
        "component Card() { <div /> }\n",
    );
    let comp_parse = parse_file(&comp_path, comp_src);
    assert_eq!(comp_parse.errors(), &[]);
    let (comp_tree, _) = lower_item_tree(&comp_path, &comp_parse.syntax());
    let (comp_scope, comp_errors) = resolve_file_scope(
        &comp_path,
        FileKind::Component,
        &comp_tree,
        &file_list,
        |p| exports.get(p),
    );

    assert_eq!(
        comp_scope.bindings,
        BTreeMap::from([
            (
                Name::new("Card"),
                FileBinding::LocalItem(comp_tree.items[0].key.clone()),
            ),
            (Name::new("Todo"), FileBinding::ImportError),
            (Name::new("TodoDef"), FileBinding::ImportError),
            (
                Name::new("countOrders"),
                FileBinding::ImportedItem(srv_tree.items[1].key.clone()),
            ),
            (Name::new("data"), FileBinding::ImportError),
            (Name::new("font"), FileBinding::ImportError),
            (Name::new("styles"), FileBinding::ImportError),
        ])
    );

    let comp_diags: Vec<(Code, Anchor, Option<&str>, String, String)> = comp_errors
        .iter()
        .map(|d| {
            (
                d.code,
                d.anchor.clone(),
                safe_replacement(d),
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
            )
        })
        .collect();
    // Each import names what's wrong with it: the `.lr` extension (Imports, rule 3), a JSON
    // file and a font (rule 11's table), a CSS file of the project's own and a name-less import
    // of one (rule 12), and a one-name import of a Laros file, which has no default export.
    assert_eq!(
        comp_diags,
        vec![
            (
                Code::F027,
                import_at(&comp_tree, &comp_path, 1, ImportPart::Path),
                Some("\"~/db/todos\""),
                String::from("~/db/todos.lr ends with .lr, which an import leaves off"),
                String::from("Write \"~/db/todos\". laros fix writes it."),
            ),
            (
                Code::F024,
                import_at(&comp_tree, &comp_path, 2, ImportPart::Path),
                None,
                String::from("./data.json is a JSON file, which can't be imported"),
                String::from(
                    "Read data through a content collection, or decode text with json.parse<T>."
                ),
            ),
            (
                Code::F026,
                import_at(&comp_tree, &comp_path, 3, ImportPart::Path),
                None,
                String::from("./local.css is a CSS file of your own, which can't be imported"),
                String::from("Use a style block or app.css."),
            ),
            (
                Code::F025,
                import_at(&comp_tree, &comp_path, 4, ImportPart::Path),
                None,
                String::from("./font.woff2 is a font, and fonts aren't imported"),
                String::from("Write @font-face in app.css, with the files in static/."),
            ),
            (
                Code::F023,
                import_at(&comp_tree, &comp_path, 5, ImportPart::Path),
                None,
                String::from(
                    "./local.css is imported with no names, and only a package's stylesheet can be"
                ),
                String::from(
                    "Import names from it, or bring in local styles with a style block or app.css."
                ),
            ),
            (
                Code::F032,
                import_at(&comp_tree, &comp_path, 6, ImportPart::Specifier(0)),
                None,
                String::from(
                    "db/todos.lr is a Laros file, which has no default export, so TodoDef can't be imported from it"
                ),
                String::from("Import its declarations by name: import { … } from \"~/db/todos\"."),
            ),
        ]
    );

    // 2. An ordinary file importing a page, which only a test file may import (What a module
    //    shares, the row of `page.lr`) -> `F031`.
    let ord_src = concat!(
        "import { Shop } from \"~/routes/shop/page\"\n",
        "function void f() {}\n",
    );
    let ord_parse = parse_file(&ord_path, ord_src);
    assert_eq!(ord_parse.errors(), &[]);
    let (ord_tree, _) = lower_item_tree(&ord_path, &ord_parse.syntax());
    let (ord_scope, ord_errors) =
        resolve_file_scope(&ord_path, FileKind::Ordinary, &ord_tree, &file_list, |p| {
            exports.get(p)
        });
    assert_eq!(
        ord_scope.bindings,
        BTreeMap::from([
            (Name::new("Shop"), FileBinding::ImportError),
            (
                Name::new("f"),
                FileBinding::LocalItem(ord_tree.items[0].key.clone()),
            ),
        ])
    );
    let ord_diags: Vec<(Code, Anchor, String, String)> = ord_errors
        .iter()
        .map(|d| {
            (
                d.code,
                d.anchor.clone(),
                render_diag_message(d.code, &d.args),
                render_diag_fix(d.code, &d.args),
            )
        })
        .collect();
    assert_eq!(
        ord_diags,
        vec![(
            Code::F031,
            import_at(&ord_tree, &ord_path, 0, ImportPart::Specifier(0)),
            String::from(
                "Shop is declared in routes/shop/page.lr, a route's file, which only test files can import from"
            ),
            String::from("Move Shop to a file that shares it."),
        )]
    );
}
