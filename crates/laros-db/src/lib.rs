//! Incremental Salsa (`=0.28.7`) query database for the Laros front end (Compiler → 10. The
//! front end → Queries, and what an edit rebuilds).
//!
//! Per Rule 2 (Single-Crate Isolation for External Tools), `salsa` is isolated
//! strictly inside this crate.

mod inputs;
mod laros_file;
mod locate;
mod queries;

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use laros_base::{BadUtf8, FilePath, SourceText, decode_source};
use salsa::plumbing::ZalsaDatabase as _;
use salsa::{Database as SalsaDatabase, DatabaseKeyIndex, Durability, EventKind, Setter};

pub use inputs::{FileList, FilePathId, FolderPathId, ItemId, NameId, SourceFile, TypeDefKeyId};

/// What every query reads besides its arguments: the project's one [`FileList`].
///
/// The list's handle is made with the database and never replaced, so reading it untracked
/// is safe; what the list holds is an input, and reading it (`files`) is tracked.
#[salsa::db]
pub trait Db: SalsaDatabase {
    /// The project's [`FileList`].
    fn file_list(&self) -> FileList;
}
pub use laros_file::{
    LarosFile, file_diagnostics, file_exports, file_item_source_map, file_items, file_scope,
    file_scope_errors, front_end_diagnostics, parse, validate,
};
pub use locate::DbLocate;
pub use queries::graph;
pub use queries::{
    as_shown, body, body_kinds, body_resolution, body_source_map, content_files, decl_checks,
    declared_names, destination_names, diagnostics_in_project, docs, env_names, file_at, file_kind,
    files_in, files_with_name, fit_checks, impls_of, infer, inhabited, item, markup_shape,
    match_report, package_exports, parse_back, placed_diagnostics, project_and_route_diagnostics,
    project_modules, provided, shown_diagnostics, shown_in_project, signature, signature_body,
    signature_body_source_map, signature_resolution, signed_in, style_css, suppress_allowed,
    type_decl, unfit_in, written_markup,
};

/// Execution event recorded by [`LarosDb::with_event_logging`] for Salsa firewall tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryEvent {
    /// The executed query's name, as declared (e.g. `"parse"`, `"file_items"`,
    /// `"body_resolution"`).
    pub name: &'static str,
    /// The executed query with its key, in Salsa's debug form (e.g. `parse(Id(0))`). For
    /// reading a log; [`QueryEvent::name`] is what to compare.
    pub query: String,
}

/// What the event callback records: the query's key, named once the log is taken.
#[derive(Debug, Clone)]
struct RawQueryEvent {
    key: DatabaseKeyIndex,
    query: String,
}

/// Concrete Salsa database for the Laros compiler front end.
#[salsa::db]
#[derive(Clone)]
pub struct LarosDb {
    storage: salsa::Storage<Self>,
    file_list: Option<FileList>,
    files_by_path: BTreeMap<FilePath, SourceFile>,
    executed_queries: Arc<Mutex<Option<Vec<RawQueryEvent>>>>,
}

impl fmt::Debug for LarosDb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LarosDb")
            .field("file_count", &self.files_by_path.len())
            .finish_non_exhaustive()
    }
}

#[salsa::db]
impl SalsaDatabase for LarosDb {}

#[salsa::db]
impl Db for LarosDb {
    fn file_list(&self) -> FileList {
        self.file_list.expect("FileList initialized in constructor")
    }
}

impl Default for LarosDb {
    fn default() -> Self {
        Self::new()
    }
}

impl LarosDb {
    /// Creates a fresh empty Laros database (with event logging disabled for zero overhead).
    #[must_use]
    pub fn new() -> Self {
        Self::from_storage(salsa::Storage::new(None), Arc::new(Mutex::new(None)))
    }

    /// Creates a fresh database that records every `EventKind::WillExecute` query invocation.
    ///
    /// Intended for Salsa firewall tests proving that edits backdate at the intended boundary.
    #[must_use]
    pub fn with_event_logging() -> Self {
        let log: Arc<Mutex<Option<Vec<RawQueryEvent>>>> = Arc::new(Mutex::new(Some(Vec::new())));
        let log_cb = log.clone();
        let storage = salsa::Storage::new(Some(Box::new(move |event| {
            if let EventKind::WillExecute { database_key } = event.kind
                && let Ok(mut guard) = log_cb.lock()
                && let Some(events) = guard.as_mut()
            {
                events.push(RawQueryEvent {
                    key: database_key,
                    query: format!("{database_key:?}"),
                });
            }
        })));
        Self::from_storage(storage, log)
    }

    fn from_storage(
        storage: salsa::Storage<Self>,
        executed_queries: Arc<Mutex<Option<Vec<RawQueryEvent>>>>,
    ) -> Self {
        let mut db = Self {
            storage,
            file_list: None,
            files_by_path: BTreeMap::new(),
            executed_queries,
        };
        let fl = FileList::builder(Arc::from([]))
            .files_durability(Durability::MEDIUM)
            .new(&db);
        db.file_list = Some(fl);
        db
    }

    /// Drains and returns all query execution events recorded since the last call.
    pub fn take_executed_queries(&self) -> Vec<QueryEvent> {
        let mut guard = self
            .executed_queries
            .lock()
            .expect("event log lock poisoned");
        let raw = guard.as_mut().map(std::mem::take).unwrap_or_default();
        drop(guard);
        let zalsa = self.zalsa();
        raw.into_iter()
            .map(|event| QueryEvent {
                name: zalsa
                    .lookup_ingredient(event.key.ingredient_index())
                    .debug_name(),
                query: event.query,
            })
            .collect()
    }

    /// Looks up a registered [`SourceFile`] by exact [`FilePath`].
    #[must_use]
    pub fn source_file(&self, path: &FilePath) -> Option<SourceFile> {
        self.files_by_path.get(path).copied()
    }

    /// Looks up a registered file by exact [`FilePath`], when it's Laros source.
    #[must_use]
    pub fn laros_file(&self, path: &FilePath) -> Option<LarosFile> {
        self.source_file(path)?.laros(self)
    }

    /// Inserts or updates a source file from its text, which its type makes valid UTF-8.
    ///
    /// - Updating an existing file's text mutates ONLY `SourceFile::text` with `Durability::LOW`
    ///   (leaving `FileList` untouched!).
    /// - Adding a new file also updates `FileList` with `Durability::MEDIUM`.
    pub fn set_file(&mut self, path: FilePath, text: impl Into<Arc<str>>) -> SourceFile {
        self.set_source(path, text.into(), None)
    }

    /// Inserts or updates a source file from the bytes read from disk, as [`Self::set_file`]
    /// does. They're decoded before they're set (Compiler → Incremental builds and the 50 ms
    /// target, "A file read from disk"): each broken UTF-8 sequence reads as one U+FFFD, and a
    /// Laros file that had one reports `S001` once, at the whole file.
    pub fn set_file_bytes(&mut self, path: FilePath, bytes: &[u8]) -> SourceFile {
        let SourceText { text, bad_utf8 } = decode_source(bytes);
        self.set_source(path, text.into(), bad_utf8)
    }

    fn set_source(
        &mut self,
        path: FilePath,
        text: Arc<str>,
        bad_utf8: Option<BadUtf8>,
    ) -> SourceFile {
        if let Some(&existing) = self.files_by_path.get(&path) {
            // Each is set only when it changes, so its readers are left alone by an edit that keeps it.
            if existing.text(self) != text {
                existing
                    .set_text(self)
                    .with_durability(Durability::LOW)
                    .to(text);
            }
            if existing.stored_bad_utf8(self) != bad_utf8 {
                existing
                    .set_bad_utf8(self)
                    .with_durability(Durability::LOW)
                    .to(bad_utf8);
            }
            return existing;
        }

        let sf = SourceFile::builder(path.clone(), text, bad_utf8)
            .path_durability(Durability::MEDIUM)
            .text_durability(Durability::LOW)
            .bad_utf8_durability(Durability::LOW)
            .new(self);
        self.files_by_path.insert(path, sf);
        self.sync_file_list();
        sf
    }

    /// Removes a source file from the project, updating `FileList` with `Durability::MEDIUM`.
    pub fn remove_file(&mut self, path: &FilePath) -> bool {
        if self.files_by_path.remove(path).is_some() {
            self.sync_file_list();
            true
        } else {
            false
        }
    }

    fn sync_file_list(&mut self) {
        let sorted: Arc<[SourceFile]> = self.files_by_path.values().copied().collect();
        let fl = Db::file_list(self);
        fl.set_files(self)
            .with_durability(Durability::MEDIUM)
            .to(sorted);
    }
}
