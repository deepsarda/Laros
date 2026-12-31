//! A name that a file misses may be another file's, and the error that people see says which. Finding that
//! out reads what every file declares. So it's asked only for a name that's missing, and only where errors
//! are shown: no body is resolved again when a declaration comes or goes in another file, and in a project
//! that misses no name, nobody asks (Compiler → 9. Incremental builds and the 50 ms target).

use laros_base::{ItemKey, ItemKind, ItemName, Name};
use laros_db::graph::facts::GraphScope;
use laros_db::{
    DbLocate, ItemId, LarosDb, NameId, as_shown, diagnostics_in_project, front_end_diagnostics,
};
use laros_diagnostics::{
    Arg, Change, Diagnostic, Locate, NoteId, Place,
    messages::{F007, R001},
};
use laros_graph::body_graph::{BodyId, BodyPlace};

use crate::{
    Keys, REPARSE, SCOPE, Shown, executed_queries, forget_executed_queries, fp, queries, shown,
};

const SHOP: &str = "lib/shop.lr";
const OTHER: &str = "lib/other.lr";
const USER: &str = "lib/user.lr";
const SECOND: &str = "lib/second.lr";
const SERVER: &str = "lib/shop.server.lr";
const PART: &str = "components/part.component.lr";

/// Misses `cart`.
const USER_SRC: &str = "function number f() { return cart() }\n";
const CART_SRC: &str = "function number cart() { return 1 }\n";
const OTHER_SRC: &str = "function number other(number n) {\n  return n\n}\n";

/// The two queries. The second runs for a name, whose key a test calls by the name in backticks.
const ALL_NAMES: (&str, &[&str]) = ("", &["declared_names"]);
const OF_CART: (&str, &[&str]) = ("`cart`", &["files_with_name"]);
const OF_TOTAL: (&str, &[&str]) = ("`total`", OF_CART.1);
const EXPORTS: &[&str] = &["file_exports"];

/// What a file with an error reads again when its lines move: its own rules and its places. Each
/// declaration's body is lowered again, comes out equal, and is resolved no second time.
const PLACES: &[&str] = &["file_item_source_map", "line_map"];
const LOWERED: &[&str] = &[
    "lowered_body_pair",
    "body",
    "body_source_map",
    "lowered_signature_body_pair",
    "signature_body",
];

/// A project where the errors of one file are read after each edit.
struct Project(LarosDb);

impl Project {
    fn new(files: &[(&str, &str)]) -> Self {
        let mut project = Self(LarosDb::with_event_logging());
        for (path, text) in files {
            project.set(path, text);
        }
        project
    }

    fn set(&mut self, path: &str, text: &str) {
        self.0.set_file(fp(path), text);
    }

    /// The errors of `path` itself, as people see them. Those of the whole app aren't among them: a ring of constants
    /// is looked for in the calls of every file, so another file's edit has to run something for that.
    fn errors(&self, path: &str) -> Vec<Diagnostic> {
        let file = self.0.laros_file(&fp(path)).expect("a Laros file");
        as_shown(&self.0, file, diagnostics_in_project(&self.0, file))
    }

    /// The error at each line of `path` that has one, as its message and its fix.
    fn told(&self, path: &str) -> Vec<String> {
        let errors = shown(&self.0, &self.errors(path));
        errors.into_iter().map(said).collect()
    }

    /// What the edits of the errors of `path` insert, each with its place in the file.
    fn written(&self, path: &str) -> Vec<(u32, String)> {
        let locate = DbLocate::new(&self.0);
        let mut written = Vec::new();
        for edit in self.errors(path).into_iter().filter_map(|error| error.edit) {
            for change in &edit.changes {
                let Change::Text {
                    at,
                    place: Place::Before,
                    text,
                } = change
                else {
                    panic!("it doesn't insert: {change:?}");
                };
                let at = locate.range(at).expect("a place").start();
                written.push((at.into(), text.clone()));
            }
        }
        written
    }

    /// What has run since the last time, each query with the file, the name or the item it ran for.
    fn ran(&self) -> Vec<(String, String)> {
        let all = [SHOP, OTHER, USER, SECOND, SERVER, PART];
        let there = all
            .into_iter()
            .filter(|path| self.0.source_file(&fp(path)).is_some());
        let functions = [(SHOP, "cart"), (SERVER, "total"), (SECOND, "f")];
        // Their keys are written here, since looking them up runs queries of its own.
        let mut keys = functions.into_iter().fold(
            Keys::files(&self.0, &there.collect::<Vec<_>>()),
            |mut keys, (path, name)| {
                let item = ItemKey {
                    file: fp(path),
                    kind: ItemKind::Function,
                    name: ItemName::Ident(Name::new(name)),
                    nth: 0,
                    container: None,
                };
                let label = format!("{path} {name}");
                let place = BodyPlace::Root;
                let graph = BodyId {
                    item: item.clone(),
                    place,
                };
                keys.name(&GraphScope::new(&self.0, graph), &format!("graph:{label}"));
                keys.item(ItemId::new(&self.0, item), &label)
            },
        );
        for name in ["cart", "total"] {
            keys.name(&NameId::new(&self.0, Name::new(name)), &format!("`{name}`"));
        }
        executed_queries(&self.0, &keys)
    }

    /// Asserts that exactly `expected` has run since the last time.
    #[track_caller]
    fn assert_ran(&self, what: &str, expected: &[(&str, &[&str])]) {
        assert_eq!(self.ran(), queries(expected), "{what}");
    }

    /// The runs of the two queries since the last time, whatever else ran.
    fn lookups(&self) -> Vec<(String, String)> {
        let is_lookup = |name: &str| ["declared_names", "files_with_name"].contains(&name);
        self.ran()
            .into_iter()
            .filter(|(name, _)| is_lookup(name))
            .collect()
    }
}

fn said(error: Shown) -> String {
    format!("{} {}", error.message, error.fix)
}

fn plain(name: &str) -> String {
    said(Shown::saying(F007::Function { name }))
}

fn shared_by(name: &str, path: &str) -> String {
    let module = path.strip_suffix(".lr").expect("a Laros file");
    let import = NoteId::ImportFromFile.with([path, name, &format!("~/{module}")]);
    reached(name, import)
}

/// What's said of `name`, which one other file has, with the `way` to use it here.
fn reached(name: &str, way: Arg) -> String {
    let ways = NoteId::Lines.with([way]);
    said(Shown::saying(F007::InOtherFiles { name, ways }))
}

#[test]
fn a_project_that_misses_no_name_never_looks_through_its_files() {
    let user = "import { cart } from \"./shop\"\nfunction number f() { return cart() }\n";
    let mut project = Project::new(&[(SHOP, CART_SRC), (OTHER, OTHER_SRC), (USER, user)]);
    assert_eq!(project.told(USER), Vec::<String>::new());
    assert_eq!(project.lookups(), []);

    project.set(
        OTHER,
        &format!("{OTHER_SRC}function number more() {{ return 1 }}\n"),
    );
    assert_eq!(project.told(USER), Vec::<String>::new());
    project.assert_ran("a new declaration in a file that nobody imports", &[]);

    project.set(
        SHOP,
        &format!("{CART_SRC}function number more() {{ return 1 }}\n"),
    );
    assert_eq!(project.told(USER), Vec::<String>::new());
    // The names in `cart()` are looked up again, since one could be another now: those of its signature, and those of
    // its block, since what `f` does rests on what `cart` does. They're the same, so nothing past them runs.
    let looked_up = &[
        "item",
        "lowered_signature_body_pair",
        "signature_resolution",
        "lowered_body_pair",
        "body_resolution",
    ];
    project.assert_ran(
        "a new declaration in the file that's imported",
        &[
            (SHOP, REPARSE),
            (SHOP, EXPORTS),
            (SHOP, &["file_item_source_map"]),
            (SHOP, &SCOPE[..2]),
            ("lib/shop.lr cart", looked_up),
            (USER, &SCOPE[..1]),
        ],
    );
}

/// What the file declares comes out equal, so neither query runs.
#[test]
fn an_edit_that_changes_no_name_of_another_file_looks_nothing_up_again() {
    let mut project = Project::new(&[(SHOP, CART_SRC), (OTHER, OTHER_SRC), (USER, USER_SRC)]);
    let told = [shared_by("cart", SHOP)];
    assert_eq!(project.told(USER), told);
    forget_executed_queries(&project.0);
    let edits: [(&str, &str, &str, &[&str]); 3] = [
        ("a body", "return n", "return n + 1", REPARSE),
        (
            "a comment",
            "return n",
            "<!-- as it came -->\n  return n",
            REPARSE,
        ),
        // Same byte length and `ItemTree` has no written types, so `file_items_with_map` backdates.
        (
            "a parameter's type",
            "(number n)",
            "(string n)",
            &["parse", "validate", "file_items_with_map"],
        ),
    ];
    for (what, from, to, ran) in edits {
        project.set(OTHER, &OTHER_SRC.replace(from, to));
        assert_eq!(project.told(USER), told, "{what}");
        project.assert_ran(what, &[(OTHER, ran)]);
        project.set(OTHER, OTHER_SRC);
        assert_eq!(project.told(USER), told, "{what}");
        forget_executed_queries(&project.0);
    }
}

#[test]
fn an_edit_of_the_file_that_misses_the_name_looks_nothing_up_again() {
    let mut project = Project::new(&[(SHOP, CART_SRC), (USER, USER_SRC)]);
    let told = [shared_by("cart", SHOP)];
    assert_eq!(project.told(USER), told);
    forget_executed_queries(&project.0);
    project.set(USER, &USER_SRC.replace("cart()", "cart() + 1"));
    assert_eq!(project.told(USER), told);
    assert_eq!(project.lookups(), []);
}

/// Where the import goes is worked out where the errors are shown, from the text as it is then. So a line that
/// moves the file's imports resolves no name again, and the import is written at the new place.
#[test]
fn a_comment_that_moves_the_imports_moves_the_one_that_is_written_and_resolves_nothing_again() {
    let import = "import { cart } from \"~/lib/shop\"\n";
    let comment = "<!-- What it's for. -->\n";
    for (imports, at, written) in [
        ("import { other } from \"./other\"\n", 0, import),
        ("import { more } from \"./shop\"\n", 9, "cart, "),
    ] {
        let user = format!("{imports}{USER_SRC}");
        let shop = format!("{CART_SRC}number more = 1\n");
        let mut project = Project::new(&[(SHOP, &shop), (OTHER, OTHER_SRC), (USER, &user)]);
        let told = [shared_by("cart", SHOP)];
        assert_eq!(project.told(USER), told);
        assert_eq!(project.written(USER), [(at, String::from(written))]);
        forget_executed_queries(&project.0);

        project.set(USER, &format!("{comment}{user}"));
        assert_eq!(project.told(USER), told);
        let keys = Keys::files(&project.0, &[SHOP, OTHER, USER]).items(&project.0, USER);
        let read_again = queries(&[(USER, REPARSE), (USER, PLACES), ("f", LOWERED)]);
        assert_eq!(executed_queries(&project.0, &keys), read_again, "{imports}");
        let moved = u32::try_from(comment.len()).expect("a short line");
        assert_eq!(project.written(USER), [(at + moved, String::from(written))]);
        project.assert_ran("nothing more for the place", &[]);
    }
}

/// Each query runs once, and nothing of the file that misses the name does.
#[test]
fn another_name_in_another_file_resolves_nothing_again() {
    let mut project = Project::new(&[(SHOP, CART_SRC), (OTHER, OTHER_SRC), (USER, USER_SRC)]);
    let told = [shared_by("cart", SHOP)];
    assert_eq!(project.told(USER), told);
    forget_executed_queries(&project.0);
    project.set(
        OTHER,
        &format!("{OTHER_SRC}function number more() {{ return 1 }}\n"),
    );
    assert_eq!(project.told(USER), told);
    project.assert_ran(
        "",
        &[(OTHER, REPARSE), (OTHER, EXPORTS), ALL_NAMES, OF_CART],
    );
}

/// The error follows what other files declare, and still nothing of the file that misses the name runs.
#[test]
fn a_missing_name_that_another_file_gains_and_loses_resolves_nothing_again() {
    let mut project = Project::new(&[(OTHER, OTHER_SRC), (USER, USER_SRC)]);
    assert_eq!(project.told(USER), [plain("cart")]);
    forget_executed_queries(&project.0);
    let ran = [(OTHER, REPARSE), (OTHER, EXPORTS), ALL_NAMES, OF_CART];

    project.set(OTHER, &format!("{OTHER_SRC}{CART_SRC}"));
    assert_eq!(project.told(USER), [shared_by("cart", OTHER)]);
    project.assert_ran("the name comes", &ran);

    project.set(OTHER, OTHER_SRC);
    assert_eq!(project.told(USER), [plain("cart")]);
    project.assert_ran("the name goes", &ran);
}

#[test]
fn each_missing_name_is_looked_up_once_for_all_files_and_what_they_declare_is_read_once() {
    let user = format!("{USER_SRC}function number g() {{ return total() }}\n");
    let project = Project::new(&[(SHOP, CART_SRC), (USER, &user), (SECOND, USER_SRC)]);
    assert_eq!(
        project.told(USER),
        [shared_by("cart", SHOP), plain("total")]
    );
    assert_eq!(project.told(SECOND), [shared_by("cart", SHOP)]);
    assert_eq!(project.lookups(), queries(&[ALL_NAMES, OF_CART, OF_TOTAL]));
}

/// A component can't call what a server file only `export`s. The word is no part of what an import finds,
/// so the names of a file that imports the function come out equal, and none of its bodies is resolved again.
/// The types in `f` are worked out again, since a call of an exposed function can fail on its way to the server, and
/// with them the graph of `f` and its facts, which say now that the call can fail. So whatever reads those facts asks
/// again: `graph_errors`, which has an error for that now, whose place in the file is looked up, and `checks_of`, which
/// finds nothing. The types in `total` are worked out again too, since its own signature says the word, and so are its
/// graph, its facts and what it calls, since what's written on a function also says where its code runs and who it knows.
/// Those four come out the same, so nothing past them runs, and nobody looks for a ring of calls again.
#[test]
fn an_exported_function_that_becomes_an_exposed_one_is_told_and_its_importers_stay() {
    let server = "export function number total() { return 1 }\n";
    let importer =
        "import { total } from \"./shop.server\"\nfunction number f() { return total() }\n";
    let part = "component Part() { <p>@{total()}</p> }\n";
    let mut project = Project::new(&[(SERVER, server), (SECOND, importer), (PART, part)]);
    let on_the_server = NoteId::CallItOnTheServer.with([SERVER, "total()"]);
    assert_eq!(project.told(PART), [reached("total", on_the_server)]);
    assert_eq!(project.told(SECOND), Vec::<String>::new());
    forget_executed_queries(&project.0);

    project.set(SERVER, &server.replace("export", "expose"));
    assert_eq!(project.told(PART), [shared_by("total", SERVER)]);
    let can_fail = said(Shown::saying(R001::Missing { call: "total" }));
    assert_eq!(project.told(SECOND), [can_fail]);
    let scope = (SECOND, &SCOPE[..1]);
    project.assert_ran(
        "",
        &[
            (SERVER, REPARSE),
            (SERVER, EXPORTS),
            (SERVER, &["file_item_source_map"]),
            (SERVER, &SCOPE[..1]),
            (
                "lib/shop.server.lr total",
                &[
                    "item",
                    "lowered_signature_body_pair",
                    "signature",
                    "lowered_body_pair",
                    "infer",
                    "body_graph",
                    "body_facts",
                    "callees",
                ],
            ),
            ALL_NAMES,
            OF_TOTAL,
            scope,
            (
                "lib/second.lr f",
                &["infer", "body_graph", "body_facts", "checks_of"],
            ),
            ("graph:lib/second.lr f", &["graph_errors"]),
            (SECOND, &["graph_diagnostics_for", "token_list", "line_map"]),
            ("lib/second.lr f", &["body_source_map"]),
        ],
    );
}

#[test]
fn a_name_whose_import_is_written_is_looked_up_no_more() {
    let mut project = Project::new(&[(SHOP, CART_SRC), (OTHER, OTHER_SRC), (USER, USER_SRC)]);
    assert_eq!(project.told(USER), [shared_by("cart", SHOP)]);
    project.set(
        USER,
        &format!("import {{ cart }} from \"~/lib/shop\"\n{USER_SRC}"),
    );
    assert_eq!(project.told(USER), Vec::<String>::new());
    forget_executed_queries(&project.0);
    project.set(OTHER, &format!("{OTHER_SRC}{CART_SRC}"));
    assert_eq!(project.told(USER), Vec::<String>::new());
    project.assert_ran("", &[]);
}

/// A file that comes, goes or gets another name changes the list of files, and with it the error. No body
/// is resolved again for that.
#[test]
fn the_error_follows_a_file_that_comes_goes_or_is_renamed() {
    let mut project = Project::new(&[(OTHER, OTHER_SRC), (USER, USER_SRC)]);
    let assert_told = |project: &Project, what: &str, told: String| {
        assert_eq!(project.told(USER), [told], "{what}");
        let resolves =
            |name: &str| name.ends_with("_resolution") || name == "front_end_diagnostics";
        let resolved: Vec<_> = project
            .ran()
            .into_iter()
            .filter(|(name, _)| resolves(name))
            .collect();
        assert_eq!(resolved, [], "{what}");
    };
    assert_eq!(project.told(USER), [plain("cart")]);
    forget_executed_queries(&project.0);

    project.set(SHOP, CART_SRC);
    assert_told(&project, "the file comes", shared_by("cart", SHOP));
    project.0.remove_file(&fp(SHOP));
    project.set(SECOND, CART_SRC);
    assert_told(&project, "it's renamed", shared_by("cart", SECOND));
    project.0.remove_file(&fp(SECOND));
    assert_told(&project, "it goes", plain("cart"));
}

/// An editor asks for the open file first. The others aren't read for that, not even parsed.
#[test]
fn the_errors_before_any_are_chosen_look_nothing_up() {
    let mut project = Project::new(&[(SHOP, CART_SRC), (USER, USER_SRC)]);
    for text in [USER_SRC, "function number f() { return cart() + 1 }\n"] {
        project.set(USER, text);
        let user = project.0.laros_file(&fp(USER)).expect("a Laros file");
        let found = shown(&project.0, &front_end_diagnostics(&project.0, user));
        let said: Vec<_> = found
            .into_iter()
            .map(|it| format!("{} {}", it.message, it.fix))
            .collect();
        assert_eq!(said, [plain("cart")]);
        let ran = project.ran();
        let is_of_the_others = |(name, key): &&(String, String)| {
            key == SHOP || ["declared_names", "files_with_name"].contains(&name.as_str())
        };
        assert_eq!(
            ran.iter().filter(is_of_the_others).collect::<Vec<_>>(),
            Vec::<&(String, String)>::new()
        );
    }
}
