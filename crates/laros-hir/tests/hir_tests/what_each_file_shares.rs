//! "What a module shares" (Language specification → Modules), its table row by row: a file of each
//! kind holds one declaration of every sort, and an ordinary file and a test file import them
//! all. Each name comes in, or has the one error that says why it doesn't.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::{Code, ImportPart};
use laros_hir::{
    FileBinding, FileExports, FileKind, ItemTree, classify_file_kind, compute_file_exports,
    lower_item_tree, resolve_file_scope,
};
use laros_syntax::parse_file;

use crate::{fp, import_at, render_diag_fix, render_diag_message};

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
fn imported(path: &str, more: &str, importer: &str) -> Vec<(String, Outcome)> {
    let declared = tree(path, &[EVERY_SORT, more].concat());
    let exports = compute_file_exports(classify_file_kind(&fp(path)).kind, &declared);
    let names: Vec<String> = declared.items.iter().map(|i| i.name.to_string()).collect();

    let from = path.strip_suffix(".lr").expect("a Laros file");
    let import = format!("import {{ {} }} from \"~/{from}\"\n", names.join(", "));
    let importing = tree(importer, &import);
    let (scope, scope_errors) = resolve_file_scope(
        &fp(importer),
        classify_file_kind(&fp(importer)).kind,
        &importing,
        &[fp(path), fp(importer)],
        |file| (*file == fp(path)).then_some(&exports),
    );

    let mut errors: Vec<_> = scope_errors
        .iter()
        .map(|d| {
            let message = render_diag_message(d.code, &d.args);
            let error = (d.code, message, render_diag_fix(d.code, &d.args));
            (d.anchor.clone(), error)
        })
        .collect();
    let mut bindings = BTreeMap::new();
    let mut outcomes = Vec::new();
    for (n, (name, item)) in (0..).zip(names.into_iter().zip(&declared.items)) {
        let part = ImportPart::Specifier(n);
        let anchor = import_at(&importing, &fp(importer), 0, part);
        let at_name = errors.iter().position(|(at, _)| *at == anchor);
        let outcome = at_name.map(|at| errors.remove(at).1);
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

/// What to do about a private declaration, by its name: how it could reach other files.
type Advice = fn(&str) -> String;

const MOVE_IT: Advice = |_| String::from("Move it to a file that shares it");

/// `how` for a function. Only a function can be marked or called through its file, so anything
/// else has to move.
fn for_a_function(name: &str, how: &str) -> String {
    if ["exported", "exposed", "plain"].contains(&name) {
        return how.replace("{name}", name);
    }
    MOVE_IT(name)
}

/// The error for `name`, private to the file `path`, which shares `shared`.
fn private(name: &str, path: &str, shared: &[&str], advice: Advice) -> Outcome {
    let how = advice(name);
    let fix = match shared {
        [] => format!("{how}."),
        _ => format!(
            "{how}, or import what the file shares: {}.",
            shared.join(", ")
        ),
    };
    let message = format!("{name} is private to {path}, so other files can't import it");
    Some((Code::F029, message, fix))
}

/// Importing each name of the file `path` into `importer`: those of `shared` come in, and every
/// other is private to its file.
#[track_caller]
fn assert_shares(path: &str, more: &str, importer: &str, shared: &[&str], advice: Advice) {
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
            let error = || private(name, path, shared, advice);
            (name.clone(), if is_shared { None } else { error() })
        })
        .collect();
    assert_eq!(found, expected, "{path} into {importer}");
}

const ORDINARY_FILE: &str = "lib/use.lr";
const TEST_FILE: &str = "lib/use.test.lr";

/// [`assert_shares`], where a test file and an ordinary file may import the same.
#[track_caller]
fn assert_shares_with_all(path: &str, more: &str, shared: &[&str], advice: Advice) {
    for importer in [ORDINARY_FILE, TEST_FILE] {
        assert_shares(path, more, importer, shared, advice);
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
        assert_shares_with_all(path, more, &shared, MOVE_IT);
    }
}

/// "A `.server.lr` file: its types, tags and provided types …, its `expose`d functions …, its
/// `export`ed functions", and "everything else in a server file is private to that file".
#[test]
fn a_server_file_shares_its_types_its_tags_and_the_functions_it_marks() {
    let shared = [&TYPES[..], &["Notes", "exported", "exposed"]].concat();
    let advice: Advice =
        |name| for_a_function(name, "Mark it export to share it with other server files");
    let more = "cookie Note currency\nmetric Counter saves\n";
    for path in ["lib/notes.server.lr", "routes/notes/route.server.lr"] {
        assert_shares_with_all(path, more, &shared, advice);
    }
}

/// "A `db/` file: its types and tags …. Its functions are reached only from server code, as
/// `db.<file>.<function>`", however they're marked.
#[test]
fn a_database_file_shares_its_types_and_its_tags() {
    let shared = [&TYPES[..], &["Notes"]].concat();
    let advice: Advice = |name| for_a_function(name, "Call it from server code as db.notes.{name}");
    assert_shares_with_all("db/notes.lr", "", &shared, advice);
}

/// "A `.client.lr` file: its types …. Its `export`ed functions", and a `.worker.lr` file the same.
#[test]
fn a_client_file_and_a_worker_file_share_their_types_and_exported_functions() {
    let shared = [&TYPES[..], &["exported"]].concat();
    let advice: Advice = |name| for_a_function(name, "Mark it export to share it");
    for path in ["lib/notes.client.lr", "lib/notes.worker.lr"] {
        assert_shares_with_all(path, "", &shared, advice);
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
    assert_shares_with_all("lib/notes.test.lr", "", &[], MOVE_IT);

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

        let found = imported(path, more, ORDINARY_FILE);
        let expected: Vec<(String, Outcome)> = found
            .iter()
            .map(|(name, _)| {
                if name != own {
                    return (name.clone(), private(name, path, &[], MOVE_IT));
                }
                let message = format!(
                    "{own} is declared in {path}, a route's file, which only test files can \
                     import from"
                );
                let fix = format!("Move {own} to a file that shares it.");
                (name.clone(), Some((Code::F031, message, fix)))
            })
            .collect();
        assert_eq!(found, expected, "{path}");
        assert_eq!(found.last().map(|(name, _)| name.as_str()), Some(own));
    }
}
