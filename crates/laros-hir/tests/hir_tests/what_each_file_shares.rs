//! "What a module shares" (Language specification → Modules), its table row by row: a file of each
//! kind holds one declaration of every sort, and an ordinary file and a test file import them
//! all. Each name comes in, or has the one error that says why it doesn't.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::{
    Code, ImportPart, Message,
    messages::{F029, F031},
};
use laros_hir::{
    FileBinding, FileExports, FileKind, ItemTree, classify_file_kind, compute_file_exports,
    lower_item_tree,
};
use laros_syntax::parse_file;

use crate::alone::resolve_scope_among;
use crate::{fp, import_at, render_diag_fix, render_diag_message, said};

/// What every file here declares: a type of each sort, a tag, a function shared each way and in
/// none, and a constant.
const EVERY_SORT: &str = "\
record Note { string id }
union Shape = Circle | Square
newtype NoteId(string)
interface Named { function string name() }
tag Notes
export function void exported() { }
expose function void exposed() { }
function void plain() { }
string limit = \"x\"
";

const TYPES: [&str; 4] = ["Note", "Shape", "NoteId", "Named"];

/// What an import of a name comes to: `None` where the name comes in, or its error's code,
/// message and fix.
type Outcome = Option<(Code, String, String)>;

fn tree(path: &str, src: &str) -> ItemTree {
    let parsed = parse_file(&fp(path), src);
    assert_eq!(parsed.errors(), &[], "{path}");
    lower_item_tree(&fp(path), &parsed.syntax()).0
}

/// Each name the file `path` declares, [`EVERY_SORT`] and `more`, with what importing it into
/// the file `importer` comes to.
///
/// A file that shares nothing at all with `importer` has one error for all of them, at the import's path:
/// it's each name's.
fn imported(path: &str, more: &str, importer: &str) -> Vec<(String, Outcome)> {
    let declared = tree(path, &[EVERY_SORT, more].concat());
    let exports = compute_file_exports(classify_file_kind(&fp(path)).kind, &declared);
    let names: Vec<String> = declared.items.iter().map(|i| i.name.to_string()).collect();

    let from = path.strip_suffix(".lr").expect("a Laros file");
    let import = format!("import {{ {} }} from \"~/{from}\"\n", names.join(", "));
    let importing = tree(importer, &import);
    let (scope, scope_errors) = resolve_scope_among(
        &fp(importer),
        classify_file_kind(&fp(importer)).kind,
        &importing,
        &[fp(path), fp(importer)],
        |file| (*file == fp(path)).then_some(&exports),
    );

    let mut errors: Vec<_> = scope_errors
        .iter()
        .map(|d| {
            let message = render_diag_message(&d.message);
            let error = (d.code(), message, render_diag_fix(&d.message));
            (d.anchor.clone(), error)
        })
        .collect();
    let at_path = import_at(&importing, &fp(importer), 0, ImportPart::Path);
    let of_all = errors.iter().position(|(at, _)| *at == at_path);
    let of_all = of_all.map(|at| errors.remove(at).1);
    let mut bindings = BTreeMap::new();
    let mut outcomes = Vec::new();
    for (n, (name, item)) in (0..).zip(names.into_iter().zip(&declared.items)) {
        let part = ImportPart::Specifier(n);
        let anchor = import_at(&importing, &fp(importer), 0, part);
        let at_name = errors.iter().position(|(at, _)| *at == anchor);
        let outcome = at_name.map(|at| errors.remove(at).1);
        let outcome = outcome.or_else(|| of_all.clone());
        let binding = match outcome {
            None => FileBinding::ImportedItem(item.key.clone()),
            Some(_) => FileBinding::ImportError,
        };
        bindings.insert(Name::new(&name), binding);
        outcomes.push((name, outcome));
    }
    assert_eq!(scope.bindings, bindings);
    assert_eq!(errors, vec![], "a second error at a name, or one at none");
    outcomes
}

/// What the error of a private declaration says, by its name.
type Private = fn(&str) -> Message;

/// Where every name is shared.
const NONE: Private = |name| panic!("{name} is private");

/// Where nothing else can be, so it goes to a file of its own.
const MOVE_IT: Private = |name| F029::NoPlaceToShare { name }.into();

/// Only a function can be marked, or called through its file.
fn is_function(name: &str) -> bool {
    ["exported", "exposed", "plain"].contains(&name)
}

/// Importing each name of the file `path` into `importer`: those of `shared` come in, and every
/// other is private to its file.
#[track_caller]
fn assert_shares(path: &str, more: &str, importer: &str, shared: &[&str], private: Private) {
    let found = imported(path, more, importer);
    let missing = shared
        .iter()
        .find(|name| !found.iter().any(|(n, _)| n == *name));
    assert_eq!(
        missing, None,
        "{path} declares each name it's said to share"
    );
    let expected: Vec<(String, Outcome)> = found
        .iter()
        .map(|(name, _)| {
            let is_shared = shared.contains(&name.as_str());
            let error = || said(private(name));
            (name.clone(), (!is_shared).then(error))
        })
        .collect();
    assert_eq!(found, expected, "{path} into {importer}");
}

const ORDINARY_FILE: &str = "lib/use.lr";
const TEST_FILE: &str = "lib/use.test.lr";

/// [`assert_shares`], where a test file and an ordinary file may import the same.
#[track_caller]
fn assert_shares_with_all(path: &str, more: &str, shared: &[&str], private: Private) {
    for importer in [ORDINARY_FILE, TEST_FILE] {
        assert_shares(path, more, importer, shared, private);
    }
}

/// The import of every name of the file `path` into `importer` is one error, since it's the file of a `kind`.
#[track_caller]
fn assert_shares_nothing(path: &str, more: &str, importer: &str, kind: &str) {
    let error = said(F031 { file: path, kind });
    for (name, outcome) in imported(path, more, importer) {
        assert_eq!(outcome, Some(error.clone()), "{name} of {path}");
    }
}

/// "An ordinary `.lr` file, a component or a store: every top-level declaration."
#[test]
fn an_ordinary_file_a_component_and_a_store_share_all_they_declare() {
    let rest = ["Notes", "exported", "exposed", "plain", "limit"];
    let all = [&TYPES[..], &rest].concat();
    for (path, more, own) in [
        ("lib/notes.lr", "", None),
        (
            "ui/card.component.lr",
            "component Card() { }\n",
            Some("Card"),
        ),
        ("lib/basket.store.lr", "store Basket { }\n", Some("Basket")),
    ] {
        let shared: Vec<&str> = all.iter().copied().chain(own).collect();
        assert_shares_with_all(path, more, &shared, NONE);
    }
}

/// "A `.server.lr` file: its types, tags and provided types …, its `expose`d functions …, its
/// `export`ed functions", and "everything else in a server file is private to that file".
#[test]
fn a_server_file_shares_its_types_its_tags_and_the_functions_it_marks() {
    let shared = [&TYPES[..], &["Notes", "exported", "exposed"]].concat();
    // An `export` is for the server's own code. For a page there's more to choose from.
    let from_an_ordinary_file: Private = |name| match is_function(name) {
        true => F029::Server { name }.into(),
        false => F029::Value { name }.into(),
    };
    let from_a_test: Private = |name| match is_function(name) {
        true => F029::Export { name }.into(),
        false => F029::Value { name }.into(),
    };
    let more = "cookie Note currency\nmetric Counter saves\n";
    for path in ["lib/notes.server.lr", "routes/notes/route.server.lr"] {
        assert_shares(path, more, ORDINARY_FILE, &shared, from_an_ordinary_file);
        assert_shares(path, more, TEST_FILE, &shared, from_a_test);
    }
}

/// "A `db/` file: its types and tags …. Its functions are reached only from server code, as
/// `db.<file>.<function>`", however they're marked.
#[test]
fn a_database_file_shares_its_types_and_its_tags() {
    let shared = [&TYPES[..], &["Notes"]].concat();
    let private: Private = |name| match is_function(name) {
        true => F029::Database {
            name,
            right: format!("db.notes.{name}"),
        }
        .into(),
        false => F029::ValueOfTheDatabase { name }.into(),
    };
    assert_shares_with_all("db/notes.lr", "", &shared, private);
}

/// "A `.client.lr` file: its types …. Its `export`ed functions", and a `.worker.lr` file the same.
#[test]
fn a_client_file_and_a_worker_file_share_their_types_and_exported_functions() {
    let shared = [&TYPES[..], &["exported"]].concat();
    let private: Private = |name| match is_function(name) {
        true => F029::Export { name }.into(),
        false => F029::Value { name }.into(),
    };
    for path in ["lib/notes.client.lr", "lib/notes.worker.lr"] {
        assert_shares_with_all(path, "", &shared, private);
    }
}

/// "A `.content.lr` file: its collection's type."
#[test]
fn a_content_file_shares_its_collection() {
    let collection = "collection Post from \"posts/*.md\" { string title }\n";
    assert_shares_with_all("lib/notes.content.lr", collection, &["Post"], MOVE_IT);
}

/// "A `.test.lr` file: nothing", and "`tokens.lr` and `app.config.lr`: nothing by import". Those two
/// declare no function and no type.
#[test]
fn a_test_file_the_tokens_and_the_config_share_nothing() {
    for importer in [ORDINARY_FILE, TEST_FILE] {
        assert_shares_nothing("lib/notes.test.lr", "", importer, "test");
    }

    for (path, kind, all_it_declares) in [
        (
            "tokens.lr",
            FileKind::Tokens,
            "tokens { }\ntheme Dark { }\n",
        ),
        ("app.config.lr", FileKind::Config, "config { }\n"),
    ] {
        let declared = tree(path, &[all_it_declares, "test \"a\" { }\n"].concat());
        let shared = compute_file_exports(kind, &declared);
        assert_eq!(shared, FileExports::default(), "{path}");
    }
}

/// "`page.lr`, `layout.lr`, `not-found.lr` and `forbidden.lr`: nothing to app code …. One
/// exception: a `.test.lr` file can import a page or a layout, to render it", and nothing else
/// such a file declares.
#[test]
fn a_routes_file_shares_its_page_or_its_layout_with_test_files_alone() {
    let page = ("page Home() { }\n", "Home");
    let layout = ("layout Shell(Markup children) { }\n", "Shell");
    for (path, (more, own)) in [
        ("routes/page.lr", page),
        ("routes/layout.lr", layout),
        ("routes/not-found.lr", page),
        ("routes/forbidden.lr", page),
    ] {
        assert_shares(path, more, TEST_FILE, &[own], MOVE_IT);
        let kind = if own == "Shell" { "layout" } else { "page" };
        assert_shares_nothing(path, more, ORDINARY_FILE, kind);
    }
}

/// Of two declarations with one name, the first has it, so whether the name is shared goes by that one.
#[test]
fn a_name_declared_twice_is_shared_or_private_as_its_first_declaration_is() {
    let path = "lib/notes.server.lr";
    let exports = |text: &str| compute_file_exports(FileKind::Server, &tree(path, text));
    let declarations = [
        "export function void note() { }\n",
        "function void note() { }\n",
        "string note = \"x\"\n",
    ];
    for first in declarations {
        for second in declarations {
            let both = [first, second].concat();
            assert_eq!(exports(&both), exports(first), "{both}");
        }
    }
}
