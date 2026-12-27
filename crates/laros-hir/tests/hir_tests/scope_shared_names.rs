//! What a module shares, as an import's error names it (Language specification → Modules → What
//! a module shares): "These are the names you can use from there" lists them in the order the file writes
//! them, not sorted (sorted, `NewTodo` would come first).

use std::collections::BTreeMap;

use laros_diagnostics::{
    Anchor, Code, ImportPart, NoteId,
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
        crate::alone::resolve_scope_among(&path, FileKind::Page, &tree, &all, |p| exports.get(p));
    errors
        .iter()
        .zip(0..)
        .map(|(d, n)| {
            let at = import_at(&tree, &path, 0, ImportPart::Specifier(n));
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
fn a_name_near_none_that_the_file_shares_lists_them_in_written_order() {
    let db = concat!(
        "record Todo { string id; string title }\n",
        "record NewTodo { string title }\n",
        "function List<Todo> list() { return [] }\n",
    );
    let page = "import { Tod, Basket } from \"~/db/todos\"\npage P() { <p>a</p> }\n";
    let errors = import_errors(&[("db/todos.lr", db)], "routes/page.lr", page);
    assert_eq!(
        errors
            .iter()
            .map(|(code, _, message, fix)| (*code, message.clone(), fix.clone()))
            .collect::<Vec<_>>(),
        [
            said(F028::Near {
                name: "Tod",
                file: "db/todos.lr",
                near: "Todo"
            }),
            said(F028::OtherNames {
                name: "Basket",
                file: "db/todos.lr",
                names: NoteId::Names.with(["Todo", "NewTodo"])
            })
        ]
    );
}

#[test]
fn a_private_function_says_how_other_files_can_have_it() {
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
        [said(F029::Server { name: "clean" })]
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
            names: NoteId::Names.with(["Todo"])
        })]
    );
}

/// A file that shares nothing with the importing file: a name it doesn't declare lists no names.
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
        [said(F029::Server { name: "clean" })]
    );
    assert_eq!(
        errors("import { Tod } from \"~/lib/todos.server\"\npage P() { <p>a</p> }\n"),
        [said(F028::EmptyFile {
            name: "Tod",
            file: "lib/todos.server.lr"
        })]
    );
}
