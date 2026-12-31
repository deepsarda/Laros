//! Salsa incremental firewall tests (Compiler → 10. The front end → Queries, and what an edit
//! rebuilds).
//!
//! Every test records real `salsa::EventKind::WillExecute` events via
//! [`LarosDb::with_event_logging`] and asserts exactly which queries ran, each with the file or
//! item it ran for ([`executed_queries`]): which ran, and which downstream queries were
//! **backdated and did NOT execute**.

mod a_second_provider;
mod accounts_checked_again;
mod after_an_edit;
mod allowed_lints;
mod broken_edits;
mod bytes_from_disk;
mod calls_after_an_edit;
mod collections;
mod config_env_types;
mod destinations;
mod diagnostics;
mod dirty_paths;
mod edits;
mod edits_of_a_binding_file;
mod edits_of_a_class_in_a_binding_file;
mod edits_of_a_written_type;
mod errors_of_imports;
mod export_order;
mod fields_of_a_form;
mod files_saved_without_a_change;
mod first_letter_of_a_declaration;
mod graphs_after_an_edit;
mod impl_methods;
mod inferred_types;
mod isolation;
mod keys_of_parts_after_an_edit;
mod laros_source_only;
mod layouts_after_an_edit;
mod lines_and_quotes;
mod links_after_an_edit;
mod links_of_an_error;
mod long_chains_of_calls;
mod long_quotes;
mod markup_checked_again;
mod matches_checked_again;
mod members_of_declarations;
mod members_of_self;
mod methods_checked_again;
mod mistakes_in_markup_checked_again;
mod name_errors_after_an_edit;
mod names_of_other_files;
mod names_to_offer;
mod placement;
mod places_of_attribute_names;
mod programs_that_differ;
mod project_names;
mod provided_values;
mod providers_checked_again;
mod receipts_checked_again;
mod rings_at_the_limit;
mod routes_after_an_edit;
mod saved_types_of_packages;
mod settings_checked_again;
mod signature_types;
mod summaries_after_an_edit;
mod todos_checked_again;
mod type_declarations;
mod types_of_the_browser;
mod variables_of_env;
mod ways_of_errors_after_an_edit;
mod what_a_file_holds;
mod who_is_signed_in;
mod words_of_other_languages;

use std::collections::BTreeMap;
use std::fmt::Debug;
use std::ops::Range;
use std::sync::Arc;

use laros_base::{FilePath, ItemKey, ItemKind, ItemName};
use laros_db::graph::body::body_graph;
use laros_db::graph::facts::GraphScope;
use laros_db::graph::routes::RouteId;
use laros_db::{
    DbLocate, FilePathId, FolderPathId, ItemId, LarosDb, LarosFile, TypeDefKeyId, file_items,
    file_scope, file_scope_errors,
};
use laros_diagnostics::{
    Anchor, Change, Code, Diagnostic, Edit, Locate, Message, MessageLine, NoSource, Place, words,
};
use laros_types::TypeDefId;

/// What the row for `word` at `place` in the table of words says. The sentences of all rows are written
/// out in the table's own snapshot, so a test names the word alone.
#[track_caller]
fn row_says(word: &str, place: words::Place) -> Message {
    let row = words::row(word, place).unwrap_or_else(|| panic!("no row for `{word}`"));
    Message::of_word(row, word)
}

pub fn fp(s: &str) -> FilePath {
    FilePath::new(s).expect("valid test path")
}

/// Forgets the queries run so far, so the next [`executed_queries`] holds only a step's own.
pub fn forget_executed_queries(db: &LarosDb) {
    let _ = db.take_executed_queries();
}

/// What a test calls the keys of the queries it expects to run: each file it holds, and each
/// path a file is looked up by, by the path; each folder whose files are listed, by its path and
/// a `/`; each item it holds by a name of the test's own.
/// A query's key is logged only as Salsa's id for it, so this is how a test says which file or
/// item a query ran for, not only which query ran.
#[derive(Debug, Default)]
pub struct Keys(BTreeMap<String, String>);

impl Keys {
    /// Names each of `paths`, as the database holds them now: the file there (for the queries
    /// over a file), and the path itself (for [`laros_db::file_at`], which looks a file up by
    /// its path).
    pub fn files(db: &LarosDb, paths: &[&str]) -> Self {
        let mut keys = Self::default();
        for &path in paths {
            keys = keys.path(db, path);
            if let Some(file) = db.source_file(&fp(path)) {
                keys.name(&file, path);
            }
        }
        keys
    }

    /// Names `path`, as [`laros_db::file_at`] looks a file up by it, whether or not a file is
    /// there.
    pub fn path(mut self, db: &LarosDb, path: &str) -> Self {
        let id = FilePathId::new(db, fp(path));
        self.name(&id, path);
        self
    }

    /// Names `folder`, as [`laros_db::files_in`] lists its files, `folder/`.
    pub fn folder(mut self, db: &LarosDb, folder: &str) -> Self {
        let id = FolderPathId::new(db, fp(folder));
        self.name(&id, &format!("{folder}/"));
        self
    }

    /// Names `item`, for the queries over an item, `label`: a name no other item of the test has.
    pub fn item(mut self, item: ItemId<'_>, label: &str) -> Self {
        assert!(
            !self.0.values().any(|name| name == label),
            "two items are named `{label}`"
        );
        self.name(&item, label);
        self
    }

    /// Names `def`, for the queries over a [`TypeDefKeyId`] (`impls_of`, `inhabited`), `label`.
    pub fn type_def(mut self, def: TypeDefKeyId<'_>, label: &str) -> Self {
        assert!(
            !self.0.values().any(|name| name == label),
            "two keys are named `{label}`"
        );
        self.name(&def, label);
        self
    }

    /// Names every declaration of the file at `path` by its own name, and the second one of a
    /// name `name#1`. For type declarations (`record`, `union`, `newtype`, `interface`,
    /// `collection`), also names its [`TypeDefKeyId`] as `type:<label>`. Reads the file's items,
    /// so a test names them before it starts recording.
    pub fn items(mut self, db: &LarosDb, path: &str) -> Self {
        let file = db.laros_file(&fp(path)).expect("a Laros file");
        for item in file_items(db, file).all_items() {
            let label = name_of(&item.key);
            self = self.item(ItemId::new(db, item.key.clone()), &label);
            if item.key.kind.is_type() {
                let def = TypeDefKeyId::new(db, TypeDefId::Item(item.key.clone()));
                self = self.type_def(def, &format!("type:{label}"));
            }
        }
        self
    }

    /// Names the graph of every body in the file at `path`, for `graph_errors`: `graph:` and the declaration's name, and
    /// `graph:Name 1` for the first body inside of it, like that of an `effect`. The route of a page there is
    /// `route:Name`. A test names them before it starts recording, since this reads the graphs.
    pub fn graphs(mut self, db: &LarosDb, path: &str) -> Self {
        let file = db.laros_file(&fp(path)).expect("a Laros file");
        for item in file_items(db, file).all_items() {
            let id = ItemId::new(db, item.key.clone());
            if item.key.kind == ItemKind::Page {
                let label = format!("route:{}", name_of(&item.key));
                self.name(&RouteId::new(db, id), &label);
            }
            let graph = body_graph(db, id);
            for (nth, body) in graph.bodies.iter().enumerate() {
                let name = name_of(&item.key);
                let label = match nth {
                    0 => format!("graph:{name}"),
                    nth => format!("graph:{name} {nth}"),
                };
                self.name(&GraphScope::new(db, body.id.clone()), &label);
            }
        }
        self
    }

    fn name(&mut self, handle: &impl Debug, label: &str) {
        let id = salsa_id(handle);
        if let Some(earlier) = self.0.insert(id.clone(), String::from(label)) {
            assert_eq!(earlier, label, "{id} is named twice");
        }
    }
}

/// What a test calls the declaration `key`: by its own name, `impl Todo`, `session Visit`, `test a title`, or by its
/// word where it has none, like `config`. The second one of a name is `name#1`.
fn name_of(key: &ItemKey) -> String {
    let name = match &key.name {
        ItemName::Ident(name) => name.to_string(),
        ItemName::Impl(written) => match &written.interface_name {
            Some(interface) => format!("impl {interface} for {}", written.target_type),
            None => format!("impl {}", written.target_type),
        },
        ItemName::Sole => String::from(key.kind.word().expect("a word for one without a name")),
        ItemName::Session(data) => format!("session {data}"),
        ItemName::Test(title) => format!("test {title}"),
        ItemName::Setup(_) | ItemName::Missing => panic!("a declaration with a name, got {key:?}"),
    };
    match key.nth {
        0 => name,
        nth => format!("{name}#{nth}"),
    }
}

/// The Salsa id in `handle`'s debug form: `SourceFile { [salsa id]: Id(0) }` and `ItemId(Id(5))`
/// both print it as `Id(…)` with a hex number inside.
fn salsa_id(handle: &impl Debug) -> String {
    let debug = format!("{handle:?}");
    let start = debug
        .match_indices("Id(")
        .map(|(at, _)| at)
        .find(|&at| debug[at + 3..].starts_with(|c: char| c.is_ascii_hexdigit()))
        .unwrap_or_else(|| panic!("no Salsa id in {debug}"));
    let end = start + debug[start..].find(')').expect("an id ends with `)`") + 1;
    String::from(&debug[start..end])
}

/// The queries that give a file's scope: its names with their errors, and then each apart. The last two
/// run only for who asks for them, and only when the first came out different.
pub const SCOPE: &[&str] = &["file_scope_with_errors", "file_scope", "file_scope_errors"];

/// The errors of `file`'s scope, with its names asked for beside them, so a list of the queries that ran
/// tells of both.
pub fn scope_errors(db: &LarosDb, file: LarosFile) -> Arc<[Diagnostic]> {
    let _ = file_scope(db, file);
    file_scope_errors(db, file)
}

/// The queries that take the database alone, so have no key of their own to name.
const KEYLESS: &[&str] = &[
    "project_modules",
    "content_files",
    "env_names",
    "destination_names",
    "declared_names",
    "project_and_route_diagnostics",
    "call_groups",
    "constant_cycles",
    "once_per_app",
    "route_table",
    "signed_in",
];

/// Drains the executed Salsa queries, each as its name and its key as `keys` names it (empty
/// for a query that takes no key; comma-separated for multi-argument interned queries such as
/// `misfits(Id(x), Id(y))`), sorted: the multiset of what ran, and for what. A key the
/// test didn't name reads as `unnamed Id(…)`, so it fails any expectation.
pub fn executed_queries(db: &LarosDb, keys: &Keys) -> Vec<(String, String)> {
    let mut ran: Vec<(String, String)> = db
        .take_executed_queries()
        .into_iter()
        .map(|event| {
            let key = if KEYLESS.contains(&event.name) {
                String::new()
            } else {
                let args = event
                    .query
                    .strip_prefix(event.name)
                    .and_then(|rest| rest.strip_prefix('('))
                    .and_then(|rest| rest.strip_suffix(')'))
                    .unwrap_or_else(|| panic!("{} isn't `{}(key)`", event.query, event.name));
                args.split(", ")
                    .map(|id| {
                        keys.0
                            .get(id)
                            .cloned()
                            .unwrap_or_else(|| format!("unnamed {id}"))
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            (String::from(event.name), key)
        })
        .collect();
    ran.sort();
    ran
}

/// The queries a step is expected to run, sorted as [`executed_queries`] gives them: each key
/// with the names of the queries that run for it, once each (a name twice runs twice).
pub fn queries(by_key: &[(&str, &[&str])]) -> Vec<(String, String)> {
    let mut expected: Vec<(String, String)> = by_key
        .iter()
        .flat_map(|&(key, names)| {
            names
                .iter()
                .map(move |&name| (String::from(name), String::from(key)))
        })
        .collect();
    expected.sort();
    expected
}

/// The queries that run, for one file, when its text changes and its items are read again:
/// parsed, its syntax errors found, which say what a declaration may have lost, and its item tree built.
pub const REPARSE: &[&str] = &["parse", "validate", "file_items_with_map", "file_items"];

/// The project's config file, which the project's modules look up, whether or not it's there, for
/// its `env` names.
pub const CONFIG: &str = "app.config.lr";

pub const DB_TODOS_SRC: &str = concat!(
    "record Todo { string id; string title; boolean done }\n",
    "@reads()\n",
    "function List<Todo> list() { return [] }\n",
);

pub const TODO_ITEM_SRC: &str = concat!(
    "import { Todo } from \"~/db/todos\"\n\n",
    "<!-- Renders one todo row. -->\n",
    "component TodoItem(Todo todo, Async<void>? status, void mark(boolean done), void retry()) {\n",
    "  <li class:done=@{todo.done}>\n",
    "    <label>\n",
    "      <input type=\"checkbox\" checked=@{todo.done} on:change=@{() => mark(!todo.done)} /> @{todo.title}\n",
    "    </label>\n",
    "    @match (status) {\n",
    "      null | Pending | Done => nothing\n",
    "      Failed(GaveUp(_))     => <button class=\"note\" on:click=@{() => retry()}>Not saved. Try again</button>\n",
    "      Failed                => raise\n",
    "    }\n",
    "  </li>\n",
    "  style {\n",
    "    <!-- button style -->\n",
    "    .note { color: red; }\n",
    "  }\n",
    "}\n",
);

pub const PAGE_SRC: &str = concat!(
    "import { TodoItem } from \"./todo-item.component\"\n\n",
    "page Todos() {\n",
    "  <h1>Todos</h1>\n",
    "}\n",
);

/// One placed `via` chain link of a [`Shown`] diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShownLink {
    pub at: (String, Option<Range<u32>>),
    pub text: Option<String>,
    pub note: String,
}

/// A diagnostic as a reader of the project sees it, its anchors placed against the database's
/// current text through [`DbLocate`]: its code, the bytes it points at and the text written
/// there, its message and fix printed with their places and quotes, its `via` chain links, and
/// its edit's changes, placed too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    pub code: Code,
    /// The anchor's file and bytes, or the file alone for a whole file.
    pub at: (String, Option<Range<u32>>),
    /// The text written at those bytes, as it stands in the file.
    pub text: Option<String>,
    pub message: String,
    pub fix: String,
    /// The placed `via` chain links (empty for diagnostics with no chain).
    pub chain: Vec<ShownLink>,
    /// Each change of the edit, as `replace <bytes> with <text>` or `rename <from> to <to>`,
    /// and whether the edit is safe.
    pub edit: Option<(Vec<String>, bool)>,
}

impl Shown {
    /// An expected error that says `message`, for a test that gives the rest. A test has the message's own
    /// words, and what the words stand in is written out once, in `all_messages` of `laros-diagnostics`.
    pub fn saying(message: impl Into<Message>) -> Self {
        let message = message.into();
        Self {
            code: message.code(),
            at: (String::new(), None),
            text: None,
            message: message.text(&NoSource),
            fix: message.help(&NoSource),
            chain: Vec::new(),
            edit: None,
        }
    }
}

/// The bytes `anchor` names in the database's text, as a range of byte offsets.
pub fn bytes(db: &LarosDb, anchor: &Anchor) -> Option<Range<u32>> {
    DbLocate::new(db)
        .range(anchor)
        .map(|r| u32::from(r.start())..u32::from(r.end()))
}

/// [`Shown`] for each of `diagnostics`.
pub fn shown(db: &LarosDb, diagnostics: &[Diagnostic]) -> Vec<Shown> {
    let locate = DbLocate::new(db);
    diagnostics
        .iter()
        .map(|d| {
            let file = d
                .anchor
                .file()
                .map(|f| f.as_str().to_owned())
                .unwrap_or_default();
            let range = bytes(db, &d.anchor);
            if !matches!(d.anchor, Anchor::File(_) | Anchor::Project) {
                assert!(
                    range.is_some(),
                    "{:?}'s anchor {:?} places nowhere",
                    d.code(),
                    d.anchor
                );
            }
            let chain = d
                .chain
                .iter()
                .map(|link| {
                    let link_file = link
                        .at
                        .file()
                        .map(|f| f.as_str().to_owned())
                        .unwrap_or_default();
                    let link_range = bytes(db, &link.at);
                    if !matches!(link.at, Anchor::File(_) | Anchor::Project) {
                        assert!(
                            link_range.is_some(),
                            "{:?}'s chain anchor {:?} places nowhere",
                            d.code(),
                            link.at
                        );
                    }
                    let link_text = link_range.clone().map(|bytes| {
                        let source = db
                            .source_file(link.at.file().expect("a placed chain anchor has a file"))
                            .expect("the chain anchor's file is in the project");
                        source.text(db)[bytes.start as usize..bytes.end as usize].to_owned()
                    });
                    ShownLink {
                        at: (link_file, link_range),
                        text: link_text,
                        note: link.note.print(&locate, MessageLine::First),
                    }
                })
                .collect();
            let edit = d.edit.as_ref().map(|Edit { changes, safe }| {
                let changes = changes
                    .iter()
                    .map(|change| match change {
                        Change::Text { at, place, text } => {
                            let at = bytes(db, at).expect("a change's anchor places");
                            let place = match place {
                                Place::Before => "before",
                                Place::After => "after",
                                Place::Replace => "replace",
                            };
                            format!("{place} {at:?} with {text}")
                        }
                        Change::Rename { file, to } => format!("rename {file} to {to}"),
                    })
                    .collect();
                (changes, *safe)
            });
            let text = range.clone().map(|bytes| {
                let source = db
                    .source_file(d.anchor.file().expect("a placed anchor has a file"))
                    .expect("the anchor's file is in the project");
                source.text(db)[bytes.start as usize..bytes.end as usize].to_owned()
            });
            Shown {
                code: d.code(),
                at: (file, range),
                text,
                message: d.message.text(&locate),
                fix: d.message.help(&locate),
                chain,
                edit,
            }
        })
        .collect()
}

/// The bytes of the `nth` `needle` in `src`.
pub fn nth_range(src: &str, needle: &str, nth: usize) -> Range<u32> {
    let (start, _) = src
        .match_indices(needle)
        .nth(nth)
        .unwrap_or_else(|| panic!("`{needle}` #{nth} isn't in the source"));
    start as u32..(start + needle.len()) as u32
}
