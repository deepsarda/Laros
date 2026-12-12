//! Incremental Salsa (`=0.28.7`) query database for the Laros front end
//! (`docs/design.md:28948-29006`).
//!
//! Per Rule 2 (Single-Crate Isolation for External Tools), `salsa` is isolated
//! strictly inside this crate.

mod inputs;
mod queries;

use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex};

use laros_base::FilePath;
use salsa::{Database as SalsaDatabase, Durability, EventKind, Setter};

pub use inputs::{FileList, FilePathId, ItemId, PackageFile, SourceFile};
pub use queries::{
    body, body_kinds, body_resolution, body_source_map, docs, file_at, file_exports,
    file_item_source_map, file_items, file_kind, file_scope, front_end_diagnostics, parse,
    project_modules, signature_body, signature_body_source_map, signature_resolution, style_css,
    validate,
};

/// Execution event recorded by [`LarosDb::with_event_logging`] for Salsa firewall tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryEvent {
    /// Human-readable name of the executed query (e.g. `"parse"`, `"file_items"`, `"body_resolution"`).
    pub query: String,
}

/// Concrete Salsa database for the Laros compiler front end.
#[salsa::db]
#[derive(Clone)]
pub struct LarosDb {
    storage: salsa::Storage<Self>,
    file_list: Option<FileList>,
    files_by_path: BTreeMap<FilePath, SourceFile>,
    packages_by_name: BTreeMap<String, PackageFile>,
    executed_queries: Arc<Mutex<Option<Vec<QueryEvent>>>>,
}

impl fmt::Debug for LarosDb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LarosDb")
            .field("file_count", &self.files_by_path.len())
            .field("package_count", &self.packages_by_name.len())
            .finish_non_exhaustive()
    }
}

#[salsa::db]
impl SalsaDatabase for LarosDb {}

impl Default for LarosDb {
    fn default() -> Self {
        Self::new()
    }
}

impl LarosDb {
    /// Creates a fresh empty Laros database (with event logging disabled for zero overhead).
    #[must_use]
    pub fn new() -> Self {
        let mut db = Self {
            storage: salsa::Storage::new(None),
            file_list: None,
            files_by_path: BTreeMap::new(),
            packages_by_name: BTreeMap::new(),
            executed_queries: Arc::new(Mutex::new(None)),
        };
        let fl = FileList::builder(Arc::from([]))
            .files_durability(Durability::MEDIUM)
            .new(&db);
        db.file_list = Some(fl);
        db
    }

    /// Creates a fresh database that records every `EventKind::WillExecute` query invocation.
    ///
    /// Intended for Salsa firewall tests proving that edits backdate at the intended boundary.
    #[must_use]
    pub fn with_event_logging() -> Self {
        let log: Arc<Mutex<Option<Vec<QueryEvent>>>> = Arc::new(Mutex::new(Some(Vec::new())));
        let log_cb = log.clone();
        let storage = salsa::Storage::new(Some(Box::new(move |event| {
            if let EventKind::WillExecute { database_key } = event.kind
                && let Ok(mut guard) = log_cb.lock()
                && let Some(events) = guard.as_mut()
            {
                events.push(QueryEvent {
                    query: format!("{database_key:?}"),
                });
            }
        })));
        let mut db = Self {
            storage,
            file_list: None,
            files_by_path: BTreeMap::new(),
            packages_by_name: BTreeMap::new(),
            executed_queries: log,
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
        match guard.as_mut() {
            Some(events) => std::mem::take(events),
            None => Vec::new(),
        }
    }

    /// Returns the singleton [`FileList`] input.
    #[must_use]
    pub fn file_list(&self) -> FileList {
        self.file_list.expect("FileList initialized in constructor")
    }

    /// Looks up a registered [`SourceFile`] by exact [`FilePath`].
    #[must_use]
    pub fn source_file(&self, path: &FilePath) -> Option<SourceFile> {
        self.files_by_path.get(path).copied()
    }

    /// Inserts or updates a source file's text.
    ///
    /// - Updating an existing file's text mutates ONLY `SourceFile::text` with `Durability::LOW`
    ///   (leaving `FileList` untouched!).
    /// - Adding a new file also updates `FileList` with `Durability::MEDIUM`.
    pub fn set_file(&mut self, path: FilePath, text: impl Into<Arc<str>>) -> SourceFile {
        let text_arc: Arc<str> = text.into();
        if let Some(&existing) = self.files_by_path.get(&path) {
            existing
                .set_text(self)
                .with_durability(Durability::LOW)
                .to(text_arc);
            return existing;
        }

        let sf = SourceFile::builder(path.clone(), text_arc)
            .path_durability(Durability::MEDIUM)
            .text_durability(Durability::LOW)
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

    /// Inserts or updates a `.laros/npm/` package file with `Durability::MEDIUM`.
    pub fn set_package(
        &mut self,
        name: impl Into<String>,
        text: impl Into<Arc<str>>,
    ) -> PackageFile {
        let name_str = name.into();
        let text_arc: Arc<str> = text.into();
        if let Some(&existing) = self.packages_by_name.get(&name_str) {
            existing
                .set_text(self)
                .with_durability(Durability::MEDIUM)
                .to(text_arc);
            return existing;
        }

        let pf = PackageFile::builder(name_str.clone(), text_arc)
            .name_durability(Durability::MEDIUM)
            .text_durability(Durability::MEDIUM)
            .new(self);
        self.packages_by_name.insert(name_str, pf);
        pf
    }

    fn sync_file_list(&mut self) {
        let sorted: Arc<[SourceFile]> = self.files_by_path.values().copied().collect();
        let fl = self.file_list();
        fl.set_files(self)
            .with_durability(Durability::MEDIUM)
            .to(sorted);
    }
}
