//! What a module shares, as an import's error names it (Language specification → Modules → What
//! a module shares): "It shares Todo and NewTodo. Did you mean Todo?" and "import what the file
//! shares: Todo, listTodos, countFor." list the shared names in the order the file writes them,
//! not sorted (sorted, `NewTodo` would come first, and `countFor` before `listTodos`).

use std::collections::BTreeMap;

use laros_diagnostics::{
    Anchor, Arg, Code, ImportPart, NoteId,
    messages::{F028, F029},
};
use laros_hir::{FileKind, classify_file_kind, compute_file_exports, lower_item_tree};
use laros_syntax::parse_file;

use crate::{fp, import_at, render_diag_fix, render_diag_message, said};

/// The import errors of `importer` (a page), with `files` the project's other files.
fn import_errors(
    files: &[(&str, &str)],
    importer: &str,
    importer_src: &str,
) -> Vec<(Code, Anchor, String, String)> {
    let mut trees = BTreeMap::new();
    let mut exports = BTreeMap::new();
    for &(path, src) in files {
        let path = fp(path);
        let parsed = parse_file(&path, src);
        assert_eq!(parsed.errors(), &[], "{path}");
        let (tree, _) = lower_item_tree(&path, &parsed.syntax());
        exports.insert(
            path.clone(),
            compute_file_exports(classify_file_kind(&path).kind, &tree),
        );
        trees.insert(path, tree);
    }
    let path = fp(importer);
    let parsed = parse_file(&path, importer_src);
    assert_eq!(parsed.errors(), &[]);
    let (tree, _) = lower_item_tree(&path, &parsed.syntax());
    let all: Vec<_> = trees.keys().cloned().chain([path.clone()]).collect();
    let (_, errors) =
        laros_hir::resolve_file_scope(&path, FileKind::Page, &tree, &all, |p| exports.get(p));
    let at = import_at(&tree, &path, 0, ImportPart::Specifier(0));
    errors
        .iter()
        .map(|d| {
            assert_eq!(d.anchor, at, "the error is at the import's name");
            (
                d.code(),
                d.anchor.clone(),
                render_diag_message(&d.message),
                render_diag_fix(&d.message),
            )
        })
        .collect()
}

#[test]
fn a_name_the_file_doesnt_declare_lists_what_it_shares_in_written_order() {
    let db = concat!(
        "record Todo { string id; string title }\n",
        "record NewTodo { string title }\n",
        "function List<Todo> list() { return [] }\n",
    );
    let page = "import { Tod } from \"~/db/todos\"\npage P() { <p>a</p> }\n";
    let errors = import_errors(&[("db/todos.lr", db)], "routes/page.lr", page);
    assert_eq!(
        errors
            .iter()
            .map(|(code, _, message, fix)| (*code, message.clone(), fix.clone()))
            .collect::<Vec<_>>(),
        [said(F028::Near {
            name: "Tod",
            file: "db/todos.lr",
            names: NoteId::BareNames.with(["Todo", "NewTodo"]),
            near: "Todo"
        })]
    );
}

#[test]
fn a_private_name_lists_what_the_file_shares_in_written_order() {
    let server = concat!(
        "record Todo { string id; string title; boolean done = false }\n",
        "expose function List<Todo> listTodos() { return [] }\n",
        "export function number countFor(string user) { return 0 }\n",
        "function Todo clean(Todo t) { return t }\n",
    );
    let page = "import { clean } from \"./todos.server\"\npage P() { <p>a</p> }\n";
    let errors = import_errors(
        &[("routes/todos.server.lr", server)],
        "routes/page.lr",
        page,
    );
    assert_eq!(
        errors
            .iter()
            .map(|(code, _, message, fix)| (*code, message.clone(), fix.clone()))
            .collect::<Vec<_>>(),
        [said(F029 {
            name: "clean",
            file: "routes/todos.server.lr",
            fix: NoteId::OrImportShared.with([
                Arg::from(NoteId::MarkExportForServerFiles),
                NoteId::NamesAfterColon.with(["Todo", "listTodos", "countFor"])
            ])
        })]
    );
}

/// A name that's close to none the file shares gets no "Did you mean" line (Compiler → 12.
/// Diagnostics → A nearest name, rule 6), and one shared name is listed alone.
#[test]
fn a_name_close_to_nothing_shared_has_no_nearest_name_line() {
    let db = "record Todo { string id }\nfunction List<Todo> list() { return [] }\n";
    let page = "import { Basket } from \"~/db/todos\"\npage P() { <p>a</p> }\n";
    let errors = import_errors(&[("db/todos.lr", db)], "routes/page.lr", page);
    assert_eq!(
        errors
            .iter()
            .map(|(code, _, message, fix)| (*code, message.clone(), fix.clone()))
            .collect::<Vec<_>>(),
        [said(F028::OtherNames {
            name: "Basket",
            file: "db/todos.lr",
            names: NoteId::BareNames.with(["Todo"])
        })]
    );
}

/// A file that shares nothing with the importing file: a private name's fix has no "or import
/// what the file shares" part, and a name it doesn't declare says it shares nothing.
#[test]
fn a_file_that_shares_nothing_says_so_in_both_errors() {
    let server = "function number clean() { return 1 }\n";
    let errors = |page: &str| {
        import_errors(&[("lib/todos.server.lr", server)], "routes/page.lr", page)
            .into_iter()
            .map(|(code, _, message, fix)| (code, message, fix))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        errors("import { clean } from \"~/lib/todos.server\"\npage P() { <p>a</p> }\n"),
        [said(F029 {
            name: "clean",
            file: "lib/todos.server.lr",
            fix: NoteId::MarkExportForServerFiles
        })]
    );
    assert_eq!(
        errors("import { Tod } from \"~/lib/todos.server\"\npage P() { <p>a</p> }\n"),
        [said(F028::OtherNames {
            name: "Tod",
            file: "lib/todos.server.lr",
            names: NoteId::BareNames
        })]
    );
}
