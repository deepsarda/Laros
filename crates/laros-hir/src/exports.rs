//! Module export tables (`file_exports`, `docs/design.md:12106-12149, 28651`).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;

use crate::file_kind::FileKind;
use crate::item_tree::{ItemKey, ItemKind, ItemTree, Shared};

/// Who may import an exported declaration from a file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ExportVisibility {
    /// Any file in the project may import this declaration.
    AnyFile,
    /// Only server files (`*.server.lr`, `route.server.lr`, `db/*.lr`) may import it
    /// (plus a page's `@shared(paths: ...)` build-time exception checked later).
    ServerFilesOnly,
    /// Only `.test.lr` files may import it (`page.lr`, `layout.lr`, `not-found.lr`, `forbidden.lr`).
    TestFilesOnly,
}

/// One exported name in a file's [`FileExports`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExportEntry {
    pub name: Name,
    pub kind: ItemKind,
    pub item: ItemKey,
    pub visibility: ExportVisibility,
}

/// What a file shares with other modules (`docs/design.md:12117-12127`).
///
/// Contains NO signatures or bodies, so editing a body or even a parameter type
/// leaves `FileExports` equal and backdates importing files' `file_scope`!
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct FileExports {
    pub entries: BTreeMap<Name, ExportEntry>,
    /// Declarations that exist in the file but are NOT shared by this file's kind
    /// (used so `F004` distinguishes "private to file" from "does not exist").
    pub private_names: BTreeSet<Name>,
}

impl FileExports {
    /// Returns the sorted list of names visible to `importer_kind`.
    #[must_use]
    pub fn visible_names_for(&self, importer_kind: FileKind) -> Vec<&Name> {
        self.entries
            .values()
            .filter(|e| is_visible_to(e.visibility, importer_kind))
            .map(|e| &e.name)
            .collect()
    }
}

/// Checks whether an export with `visibility` may be imported by a file of `importer_kind`.
#[must_use]
pub const fn is_visible_to(visibility: ExportVisibility, importer_kind: FileKind) -> bool {
    match visibility {
        ExportVisibility::AnyFile => true,
        ExportVisibility::ServerFilesOnly => {
            importer_kind.is_server_file()
                || matches!(importer_kind, FileKind::Test | FileKind::Page)
        }
        ExportVisibility::TestFilesOnly => matches!(importer_kind, FileKind::Test),
    }
}

/// Computes the exact [`FileExports`] for a file from its [`FileKind`] and [`ItemTree`]
/// (`docs/design.md:12117-12127`).
///
/// There are no re-exports in Laros (`docs/design.md:28703`), so `compute_file_exports`
/// never reads any other file.
#[must_use]
pub fn compute_file_exports(file_kind: FileKind, tree: &ItemTree) -> FileExports {
    let mut entries: BTreeMap<Name, ExportEntry> = BTreeMap::new();
    let mut private_names: BTreeSet<Name> = BTreeSet::new();

    for item in &tree.items {
        if !item.kind.has_file_scope_name() {
            continue;
        }
        // Only the first declaration of a duplicate name determines the export slot
        // (even across different `ItemKind`s like `record Foo` + `function Foo`).
        if item.key.nth > 0
            || entries.contains_key(&item.name)
            || private_names.contains(&item.name)
        {
            continue;
        }

        let vis = match file_kind {
            // Ordinary `.lr`, component, or store: shares every top-level declaration.
            FileKind::Ordinary | FileKind::Component | FileKind::Store => {
                Some(ExportVisibility::AnyFile)
            }
            // `.server.lr` and `route.server.lr`:
            // - types, tags, and `@provides` functions/types: AnyFile
            // - `expose` functions: AnyFile
            // - `export` functions: ServerFilesOnly
            // - everything else: private
            FileKind::Server | FileKind::RouteServer => {
                if item.kind.is_type()
                    || item.kind == ItemKind::Tag
                    || item.shared == Shared::Expose
                {
                    Some(ExportVisibility::AnyFile)
                } else if item.shared == Shared::Export {
                    Some(ExportVisibility::ServerFilesOnly)
                } else {
                    None
                }
            }
            // `db/*.lr`: shares its types and tags with any file; its functions are reached
            // through `db.<file>.<function>`, NOT direct import.
            FileKind::Database => {
                if item.kind.is_type() || item.kind == ItemKind::Tag {
                    Some(ExportVisibility::AnyFile)
                } else {
                    None
                }
            }
            // `.client.lr` and `.worker.lr`: shares its types and `export`ed functions.
            FileKind::Client | FileKind::Worker => {
                if item.kind.is_type() || item.shared == Shared::Export {
                    Some(ExportVisibility::AnyFile)
                } else {
                    None
                }
            }
            // Route pages/layouts: nothing to app code; `.test.lr` may import them to render.
            FileKind::Page | FileKind::Layout | FileKind::NotFound | FileKind::Forbidden => {
                if matches!(item.kind, ItemKind::Page | ItemKind::Layout) {
                    Some(ExportVisibility::TestFilesOnly)
                } else {
                    None
                }
            }
            // `.content.lr`: shares its collection's type.
            FileKind::Content => {
                if item.kind == ItemKind::Collection {
                    Some(ExportVisibility::AnyFile)
                } else {
                    None
                }
            }
            // `.test.lr`, `tokens.lr`, `app.config.lr`, `Ignored`: share nothing by import.
            FileKind::Test | FileKind::Tokens | FileKind::Config | FileKind::Ignored => None,
        };

        if let Some(visibility) = vis {
            entries.insert(
                item.name.clone(),
                ExportEntry {
                    name: item.name.clone(),
                    kind: item.kind,
                    item: item.key.clone(),
                    visibility,
                },
            );
        } else {
            private_names.insert(item.name.clone());
        }
    }

    FileExports {
        entries,
        private_names,
    }
}
