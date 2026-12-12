//! Project-generated standard modules (`db`, `content`, `env`) (`docs/design.md:28704`).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{FilePath, Name};

use crate::file_kind::{FileKind, classify_file_kind};
use crate::item_tree::{ItemKind, ItemTree};

/// Information about one `db/<stem>.lr` module for `db.<stem>.<fn>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DbModuleInfo {
    pub stem: Name,
    pub file: FilePath,
    /// Function names declared in this database file.
    pub functions: BTreeSet<Name>,
}

/// Information about one `env` variable declared in `app.config.lr`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnvVarInfo {
    pub name: Name,
    pub is_public: bool,
    pub has_default: bool,
}

/// Project-generated standard modules (`db`, `content`, `env`), built from the file list
/// and relevant item trees (`docs/design.md:28704`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ProjectModules {
    pub db_files: BTreeMap<Name, DbModuleInfo>,
    pub collections: BTreeMap<Name, FilePath>,
    pub env_vars: BTreeMap<Name, EnvVarInfo>,
}

impl ProjectModules {
    /// Builds [`ProjectModules`] from all project file paths and an `item_tree` lookup callback.
    pub fn build<'a>(
        file_list: &[FilePath],
        mut item_tree_of: impl FnMut(&FilePath) -> Option<&'a ItemTree>,
    ) -> Self {
        let mut out = Self::default();

        for path in file_list {
            let kind = classify_file_kind(path).kind;
            match kind {
                FileKind::Database => {
                    // Only files directly inside root `db/` belong to `db.<stem>` (ignore misplaced `db/sub/x.lr`).
                    if path.parent() == Some("db")
                        && let Some(stem) = path
                            .file_name()
                            .strip_suffix(".lr")
                            .filter(|s| !s.is_empty())
                    {
                        let mut functions = BTreeSet::new();
                        if let Some(tree) = item_tree_of(path) {
                            for item in &tree.items {
                                if item.kind == ItemKind::Function && item.key.nth == 0 {
                                    functions.insert(item.name.clone());
                                }
                            }
                        }
                        out.db_files.insert(
                            Name::new(stem),
                            DbModuleInfo {
                                stem: Name::new(stem),
                                file: path.clone(),
                                functions,
                            },
                        );
                    }
                }
                FileKind::Content => {
                    if let Some(tree) = item_tree_of(path) {
                        for item in &tree.items {
                            if item.kind == ItemKind::Collection && item.key.nth == 0 {
                                out.collections.insert(item.name.clone(), path.clone());
                            }
                        }
                    }
                }
                FileKind::Config => {
                    // Only root `app.config.lr` contributes `env` vars (ignore misplaced `sub/app.config.lr`).
                    if path.parent().is_none()
                        && let Some(tree) = item_tree_of(path)
                    {
                        for item in &tree.items {
                            if item.kind == ItemKind::Config {
                                for env in &item.signature.env_decls {
                                    out.env_vars.insert(
                                        env.name.clone(),
                                        EnvVarInfo {
                                            name: env.name.clone(),
                                            is_public: env.is_public,
                                            has_default: env.has_default,
                                        },
                                    );
                                }
                            }
                        }
                    }
                }
                FileKind::Page
                | FileKind::Layout
                | FileKind::NotFound
                | FileKind::Forbidden
                | FileKind::RouteServer
                | FileKind::Server
                | FileKind::Client
                | FileKind::Worker
                | FileKind::Component
                | FileKind::Store
                | FileKind::Test
                | FileKind::Tokens
                | FileKind::Ordinary
                | FileKind::Ignored => {}
            }
        }

        out
    }

    /// Looks up `db.<name>` with exact case first, falling back to case-insensitive match.
    #[must_use]
    pub fn lookup_db_file(&self, name: &str) -> DbLookup<'_> {
        if let Some(info) = self.db_files.get(name) {
            return DbLookup::Exact(info);
        }
        let matches: Vec<&DbModuleInfo> = self
            .db_files
            .values()
            .filter(|info| info.stem.as_str().eq_ignore_ascii_case(name))
            .collect();
        if matches.len() == 1 {
            DbLookup::WrongCase(matches[0])
        } else {
            DbLookup::Missing
        }
    }
}

/// Result of looking up a database file name under `db.<name>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbLookup<'a> {
    Exact(&'a DbModuleInfo),
    WrongCase(&'a DbModuleInfo),
    Missing,
}
