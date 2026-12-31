//! Only Laros source is read as Laros. A project holds other files too, a binding's `.ts`, a
//! stylesheet, a script, an SVG, and `.lr` files in folders that hold no code (Language
//! specification → Modules → File kinds: "the compiler doesn't look for `.lr` files inside a
//! folder named `node_modules`, or inside one whose name starts with a dot … A `.lr` file there
//! gets no kind and no error"): none is parsed or reported on, and an import of a Laros file
//! never finds or suggests one. A file whose name is miscased is still Laros source, checked
//! as what its name meant ("Until the rename, the compiler checks the file as what its name
//! was meant to say, so the rename is the file's one error").

use laros_base::{ItemKey, ItemName, Name};
use laros_db::{ItemId, LarosDb, file_items, file_kind, front_end_diagnostics, placed_diagnostics};
use laros_diagnostics::{
    CommandKind, JsonRange, Message, NoSource, NoteId, PlacedDiagnostic,
    messages::{F002, F020, S065},
};
use laros_hir::{FileKind, ItemKind};

use crate::{CONFIG, Keys, REPARSE, executed_queries, fp, queries};

/// The file of the standard library that declares `log.info`.
const LOG: &str = ".laros/std/log.lr";

/// A placed diagnostic as the terminal prints it: code, file, line, column, end line and end
/// column, message and fix.
type Printed = (
    &'static str,
    Option<String>,
    Option<(u32, u32, u32, u32)>,
    String,
    String,
);

/// An error that says `message`.
fn error(message: impl Into<Message>, file: &str, place: Option<(u32, u32, u32, u32)>) -> Printed {
    let message = message.into();
    (
        message.code().as_str(),
        Some(file.to_owned()),
        place,
        message.text(&NoSource),
        message.help(&NoSource),
    )
}

fn printed(placed: &[PlacedDiagnostic]) -> Vec<Printed> {
    placed
        .iter()
        .map(|d| {
            assert_eq!(d.chain, vec![], "{:?} has a chain", d.code);
            assert_eq!(d.more, 0, "{:?}", d.code);
            (
                d.code.as_str(),
                d.file.as_ref().map(|f| f.as_str().to_owned()),
                d.range.map(
                    |JsonRange {
                         line,
                         column,
                         end_line,
                         end_column,
                     }| (line, column, end_line, end_column),
                ),
                d.message.clone(),
                d.fix.clone(),
            )
        })
        .collect()
}

const APP_SRC: &str = concat!(
    "import { z } from \"~/bindings/b.ts\"\n",
    "import { k } from \"~/.cache/gen\"\n",
    "import logo from \"~/assets/logo.svg\"\n",
    "function number total() { return z + k() }\n",
);

/// The project of every kind of file: Laros source, other files, and `.lr` files where no code
/// is looked for.
fn mixed_project() -> LarosDb {
    let mut db = LarosDb::new();
    for (path, text) in [
        ("lib/app.lr", APP_SRC),
        ("bindings/b.ts", "export const z: number = 1\n"),
        (".cache/gen.lr", "export function number k() { return 1 }\n"),
        ("node_modules/pkg/broken.lr", "function (\n"),
        ("scripts/tool.js", "console.log('hi')\n"),
        ("styles/site.css", "body { color: red; }\n"),
        (
            "assets/logo.svg",
            "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg>\n",
        ),
        (
            "lib/jobs.server.lr",
            "@public expose function number count() { return 0 }\n",
        ),
        (
            "lib/sum.test.lr",
            "test \"sums\" {\n  assert 1 + 1 == 2\n}\n",
        ),
        (
            "lib/Shout.LR",
            "function string shout(string s) { return s }\n",
        ),
    ] {
        db.set_file(fp(path), text);
    }
    db
}

/// The binding file, the SVG, the script and the stylesheet aren't Laros, and the `.lr` files
/// under `.cache/` and `node_modules/` are in folders that hold no code: none of them gives an
/// error, and the import of `~/.cache/gen` finds no file. What's left is the miscased
/// extension and that import, and nothing follows from either.
#[test]
fn a_project_reports_only_its_laros_sources_mistakes() {
    let db = mixed_project();
    assert_eq!(
        printed(&placed_diagnostics(&db, CommandKind::Check)),
        [
            error(
                F020 {
                    found: "Shout.LR",
                    right: "Shout.lr",
                    kind: NoteId::LarosFile
                },
                "lib/Shout.LR",
                None
            ),
            error(
                F002::Unknown {
                    found: "~/.cache/gen",
                    file: ".cache/gen.lr"
                },
                "lib/app.lr",
                Some((2, 19, 2, 33))
            ),
        ]
    );
    for path in [
        "bindings/b.ts",
        ".cache/gen.lr",
        "node_modules/pkg/broken.lr",
        "scripts/tool.js",
        "styles/site.css",
        "assets/logo.svg",
    ] {
        assert_eq!(db.laros_file(&fp(path)), None, "{path}");
    }
}

/// "Did you mean" names the nearest Laros file of the folder: a `.ts` or a `.css` beside
/// the missing file is never offered, however close its name. Nor does a `.lr` file in a
/// folder that holds no code match an import in another letter case.
#[test]
fn a_missing_files_suggestion_names_only_laros_files() {
    let page_src = concat!(
        "import { TodoItem } from \"./todo-itme.component\"\n",
        "import { k } from \"~/.Cache/gen\"\n",
        "page Todos() { <h1>Todos</h1> }\n",
    );
    let mut db = LarosDb::new();
    db.set_file(fp("routes/todos/page.lr"), page_src);
    db.set_file(
        fp("routes/todos/todo-itme.component.ts"),
        "export const a = 1\n",
    );
    db.set_file(
        fp("routes/todos/todo-itme.component.css"),
        "p { color: red; }\n",
    );
    db.set_file(fp(".cache/gen.lr"), "function number k() { return 1 }\n");
    let missing = |the_file: Message| {
        vec![
            error(the_file, "routes/todos/page.lr", Some((1, 26, 1, 49))),
            error(
                F002::Unknown {
                    found: "~/.Cache/gen",
                    file: ".Cache/gen.lr",
                },
                "routes/todos/page.lr",
                Some((2, 19, 2, 33)),
            ),
        ]
    };
    assert_eq!(
        printed(&placed_diagnostics(&db, CommandKind::Check)),
        missing(
            F002::Unknown {
                found: "./todo-itme.component",
                file: "routes/todos/todo-itme.component.lr",
            }
            .into()
        )
    );

    // With a Laros file beside them, that one is offered.
    db.set_file(
        fp("routes/todos/todo-item.component.lr"),
        "component TodoItem() { <li /> }\n",
    );
    assert_eq!(
        printed(&placed_diagnostics(&db, CommandKind::Check)),
        missing(
            F002::Near {
                found: "./todo-itme.component",
                near: "./todo-item.component",
            }
            .into()
        )
    );
}

/// `routes/about/Page.lr` is a page in another letter case: the rename is its one error, and
/// it's checked as the page it was meant to be.
#[test]
fn a_miscased_page_is_checked_as_a_page_and_its_name_is_its_one_error() {
    let mut db = LarosDb::new();
    let sf = db.set_file(
        fp("routes/about/Page.lr"),
        "page About() {\n  <h1>About</h1>\n}\n",
    );
    let file = sf.laros(&db).expect("a miscased page is Laros source");
    assert_eq!(file_kind(&db, sf).kind, FileKind::Page);
    assert_eq!(
        file_items(&db, file)
            .items
            .iter()
            .map(|item| item.kind())
            .collect::<Vec<_>>(),
        [ItemKind::Page]
    );
    assert_eq!(
        front_end_diagnostics(&db, file)
            .iter()
            .map(|d| d.code().as_str())
            .collect::<Vec<_>>(),
        ["F020"]
    );
    assert_eq!(
        printed(&placed_diagnostics(&db, CommandKind::Check)),
        [error(
            F020 {
                found: "Page.lr",
                right: "page.lr",
                kind: NoteId::PageFile
            },
            "routes/about/Page.lr",
            None
        )]
    );
}

/// A syntax error inside a miscased file is a second, separate mistake: both are reported.
#[test]
fn a_miscased_file_with_a_syntax_error_reports_both() {
    let src = "function string shout(string s) { return s +\n}\n";
    let mut db = LarosDb::new();
    let sf = db.set_file(fp("lib/Shout.LR"), src);
    assert_eq!(file_kind(&db, sf).kind, FileKind::Ordinary);
    assert_eq!(
        printed(&placed_diagnostics(&db, CommandKind::Check)),
        [
            error(
                F020 {
                    found: "Shout.LR",
                    right: "Shout.lr",
                    kind: NoteId::LarosFile
                },
                "lib/Shout.LR",
                None
            ),
            error(
                S065::Value {
                    sign: "+",
                    what: NoteId::MissingValue
                },
                "lib/Shout.LR",
                Some((1, 45, 1, 45))
            ),
        ]
    );
}

/// Adding or removing a file that isn't Laros changes the project's file list, so what reads
/// the list runs again: each file's lookup, the files of `db/`, `routes/` and `static/`, the content files, the rings
/// of the calls in all Laros files, and the `env` names and the routes, which look for a config file in another letter
/// case, since this project has none. Each comes out the same, so no Laros file is parsed again, and nothing past them
/// runs, the project's modules included. The file of the standard library that has `log.info` is never looked up: no
/// project's list has it.
#[test]
fn adding_or_removing_a_stylesheet_parses_no_laros_file_again() {
    let mut db = LarosDb::with_event_logging();
    db.set_file(
        fp("db/todos.lr"),
        "record Todo { string id }\n@reads()\nfunction List<Todo> list() { return [] }\n",
    );
    db.set_file(
        fp("lib/a.server.lr"),
        "export function void touch() {\n  log.info(\"seen\", todos: db.todos.list()?)\n}\n",
    );
    db.set_file(
        fp("routes/page.lr"),
        "import { Todo } from \"~/db/todos\"\npage Home() { <p>a</p> }\n",
    );
    assert_eq!(printed(&placed_diagnostics(&db, CommandKind::Check)), []);
    let files = ["db/todos.lr", "lib/a.server.lr", "routes/page.lr"];
    let log_info = ItemKey {
        file: fp(LOG),
        kind: ItemKind::Function,
        name: ItemName::Ident(Name::new("info")),
        nth: 0,
        container: None,
    };
    let keys = files
        .iter()
        .fold(Keys::files(&db, &files), |keys, path| {
            keys.items(&db, path).graphs(&db, path)
        })
        .path(&db, CONFIG)
        .path(&db, LOG)
        .item(ItemId::new(&db, log_info), "log.info")
        .folder(&db, "db")
        .folder(&db, "routes")
        .folder(&db, "static");
    // Priming reads each of the three files once, lowers, resolves and type-checks each of their four
    // declarations once, block and signature, reads the exports of the one file imported, and
    // builds the project's modules once, for `db.todos`, from the files of `db/`, the content
    // files and the config file's `env` names. The routes are listed once, from the files of `routes/` and `static/`.
    // `touch` calls `list` and `log.info`, so it reads what the one does, for which `list` looks whether it's in a ring of
    // calls, and the signature of the other. The fields of a page stand in its block, so nothing asks for the `type_decl`
    // of `Home`.
    let file: &[&str] = &[
        "file_at",
        "file_kind",
        "file_item_source_map",
        "file_scope_with_errors",
        "file_scope",
        "file_scope_errors",
        "front_end_diagnostics",
        "file_diagnostics",
        "graph_diagnostics_for",
    ];
    let item: &[&str] = &[
        "lowered_body_pair",
        "body",
        "body_resolution",
        "lowered_signature_body_pair",
        "signature_body",
        "signature_resolution",
        "signature",
        "decl_checks",
        "item",
        "written_markup",
        "markup_shape",
        "misfits",
        "parse_back",
        "fit_checks",
        "infer",
        "body_kinds",
        "match_report",
        "link_sites",
        "link_checks",
        "body_graph",
        "body_facts",
        "uncovered_calls",
        "callees",
        "checks_of",
    ];
    assert_eq!(
        executed_queries(&db, &keys),
        queries(&[
            ("db/todos.lr", REPARSE),
            ("db/todos.lr", file),
            ("db/todos.lr", &["file_exports"]),
            ("Todo", item),
            ("Todo", &["type_decl"]),
            ("graph:Todo", &["graph_errors"]),
            ("type:Todo", &["impls_of", "inhabited"]),
            ("list", item),
            ("list", &["type_decl", "group_of", "summary"]),
            ("graph:list", &["graph_errors"]),
            ("lib/a.server.lr", REPARSE),
            ("lib/a.server.lr", file),
            ("touch", item),
            ("touch", &["type_decl"]),
            ("log.info", &["signature"]),
            ("graph:touch", &["graph_errors"]),
            ("routes/page.lr", REPARSE),
            ("routes/page.lr", file),
            ("Home", item),
            ("graph:Home", &["graph_errors"]),
            ("route:Home", &["route_entry", "layout_fit"]),
            ("db/", &["files_in"]),
            ("routes/", &["files_in"]),
            ("static/", &["files_in"]),
            (CONFIG, &["file_at"]),
            (
                "",
                &[
                    "project_modules",
                    "content_files",
                    "env_names",
                    "project_and_route_diagnostics",
                    "call_groups",
                    "constant_cycles",
                    "once_per_app",
                    "route_table",
                ],
            ),
        ])
    );

    for edit in ["add", "remove"] {
        if edit == "add" {
            db.set_file(fp("styles/site.css"), "body { color: red; }\n");
        } else {
            assert!(db.remove_file(&fp("styles/site.css")));
        }
        assert_eq!(printed(&placed_diagnostics(&db, CommandKind::Check)), []);
        assert_eq!(
            executed_queries(&db, &keys),
            queries(&[
                ("db/todos.lr", &["file_at"]),
                ("lib/a.server.lr", &["file_at"]),
                ("routes/page.lr", &["file_at"]),
                (CONFIG, &["file_at"]),
                ("db/", &["files_in"]),
                ("routes/", &["files_in"]),
                ("static/", &["files_in"]),
                (
                    "",
                    &[
                        "call_groups",
                        "content_files",
                        "env_names",
                        "once_per_app",
                        "project_and_route_diagnostics",
                        "route_table",
                    ],
                ),
            ]),
            "{edit}"
        );
    }
}
