//! Module export tables (`file_exports`; Language specification → Modules → What a module shares).

use std::collections::{BTreeMap, BTreeSet};

use laros_base::Name;

use crate::declared::{as_renamed, is_named_capitalized, right_name};
use crate::file_kind::FileKind;
use crate::item_tree::{ItemKey, ItemKind, ItemTree, Shared};

/// Who may import a shared declaration from a file.
///
/// Where the importing file runs never decides this (Language specification → Modules →
/// Imports, rule 13): a server file's `export`ed function imports into any file, and the call
/// from code that runs where the function can't is the error, at the call. That check reads the
/// declaring file's kind and the declaration's `export` or `expose`, not this table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ExportVisibility {
    /// Any file in the project may import this declaration.
    AnyFile,
    /// Only `.test.lr` files may import it: a route's page or layout, which only the router uses
    /// otherwise.
    TestFilesOnly,
}

/// One exported name in a file's [`FileExports`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ExportEntry {
    pub name: Name,
    pub kind: ItemKind,
    pub item: ItemKey,
    /// The word in front of it. Of a server file, an `expose`d function can be called from the
    /// browser, and an `export`ed one only from other server files.
    pub shared: Shared,
    pub visibility: ExportVisibility,
}

/// What a file shares with other modules (Language specification → Modules → What a module shares).
///
/// Contains NO signatures or bodies, so editing a body or even a parameter type
/// leaves `FileExports` equal and backdates importing files' `file_scope`!
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct FileExports {
    /// What the file shares, one entry per name, in the order the file declares them: the
    /// order an import's error lists them in ("It shares Todo and NewTodo."). The item tree's
    /// order is written order, so this holds no position.
    pub entries: Vec<ExportEntry>,
    /// Declarations that exist in the file but are NOT shared by this file's kind, each with
    /// its kind: an import tells "private to its file", `F029`, from "not declared", `F028`,
    /// and says how a declaration of that kind reaches other files.
    pub private_names: BTreeMap<Name, ItemKind>,
    /// The names of the declarations the file's syntax errors refuse
    /// ([`ItemTree::refused_names`]), and the names that those starting with the wrong letter are
    /// to have ([`laros_syntax::right_name`]). The error is in that file, so a name of theirs that
    /// another file looks for here is no second one.
    pub refused_names: BTreeSet<Name>,
}

impl FileExports {
    /// The entry the file shares as `name`.
    #[must_use]
    pub fn get(&self, name: &Name) -> Option<&ExportEntry> {
        self.entries.iter().find(|entry| entry.name == *name)
    }

    /// The names a message offers a file of kind `importer_kind` to import, in written order:
    /// each [as it's to be called](as_renamed).
    pub(crate) fn names_to_offer(&self, importer_kind: FileKind) -> impl Iterator<Item = Name> {
        self.entries
            .iter()
            .filter(move |entry| is_visible_to(entry.visibility, importer_kind))
            .map(|entry| as_renamed(&entry.name, is_named_capitalized(entry.kind)))
    }
}

/// Checks whether an export with `visibility` may be imported by a file of `importer_kind`.
#[must_use]
pub(crate) const fn is_visible_to(visibility: ExportVisibility, importer_kind: FileKind) -> bool {
    match visibility {
        ExportVisibility::AnyFile => true,
        ExportVisibility::TestFilesOnly => matches!(importer_kind, FileKind::Test),
    }
}

/// What the one thing is that a file of the kind `file` is there for, "page", when it shares nothing at
/// all with a file of the kind `importer`. An import of anything from it is one error, whatever it
/// names: only a test can import from a route's file, to show the page.
pub(crate) const fn shares_nothing_with(
    file: FileKind,
    importer: FileKind,
) -> Option<&'static str> {
    let is_test = matches!(importer, FileKind::Test);
    match file {
        FileKind::Page | FileKind::NotFound | FileKind::Forbidden if !is_test => Some("page"),
        FileKind::Layout if !is_test => Some("layout"),
        FileKind::Test => Some("test"),
        FileKind::Tokens => Some("`tokens` block"),
        FileKind::Config => Some("`config` block"),
        FileKind::Page
        | FileKind::NotFound
        | FileKind::Forbidden
        | FileKind::Layout
        | FileKind::RouteServer
        | FileKind::Server
        | FileKind::Database
        | FileKind::Client
        | FileKind::Worker
        | FileKind::Component
        | FileKind::Store
        | FileKind::Content
        | FileKind::Ordinary
        | FileKind::Ignored => None,
    }
}

/// Which files may import a declaration of the kind `item`, `shared` so, from a file of the kind
/// `file_kind`, or `None` when no other file may (Language specification → Modules → What a module
/// shares).
pub(crate) fn visibility(
    file_kind: FileKind,
    item: ItemKind,
    shared: Shared,
) -> Option<ExportVisibility> {
    match file_kind {
        // Ordinary `.lr`, component, or store: shares every top-level declaration.
        FileKind::Ordinary | FileKind::Component | FileKind::Store => {
            Some(ExportVisibility::AnyFile)
        }
        // `.server.lr` and `route.server.lr`: its types and tags, and its `expose`d and
        // `export`ed functions; everything else is private. An `export`ed function is
        // callable only from other server files, which is checked at each call.
        FileKind::Server | FileKind::RouteServer => {
            if item.is_type()
                || item == ItemKind::Tag
                || matches!(shared, Shared::Expose | Shared::Export)
            {
                Some(ExportVisibility::AnyFile)
            } else {
                None
            }
        }
        // `db/*.lr`: shares its types and tags with any file; its functions are reached
        // through `db.<file>.<function>`, NOT direct import.
        FileKind::Database => {
            if item.is_type() || item == ItemKind::Tag {
                Some(ExportVisibility::AnyFile)
            } else {
                None
            }
        }
        // `.client.lr` and `.worker.lr`: shares its types and `export`ed functions.
        FileKind::Client | FileKind::Worker => {
            if item.is_type() || shared == Shared::Export {
                Some(ExportVisibility::AnyFile)
            } else {
                None
            }
        }
        // Route pages/layouts: nothing to app code; `.test.lr` may import them to render.
        FileKind::Page | FileKind::Layout | FileKind::NotFound | FileKind::Forbidden => {
            if matches!(item, ItemKind::Page | ItemKind::Layout) {
                Some(ExportVisibility::TestFilesOnly)
            } else {
                None
            }
        }
        // `.content.lr`: shares its collection's type.
        FileKind::Content => {
            if item == ItemKind::Collection {
                Some(ExportVisibility::AnyFile)
            } else {
                None
            }
        }
        // `.test.lr`, `tokens.lr`, `app.config.lr`, `Ignored`: share nothing by import.
        FileKind::Test | FileKind::Tokens | FileKind::Config | FileKind::Ignored => None,
    }
}

/// Computes the exact [`FileExports`] for a file from its [`FileKind`] and [`ItemTree`]
/// (Language specification → Modules → What a module shares).
///
/// There are no re-exports in Laros (Compiler → 10. The front end → Name resolution → Imports, item 2), so `compute_file_exports`
/// never reads any other file.
#[must_use]
pub fn compute_file_exports(file_kind: FileKind, tree: &ItemTree) -> FileExports {
    let mut entries: Vec<ExportEntry> = Vec::new();
    let mut shared: BTreeSet<&Name> = BTreeSet::new();
    let mut private_names: BTreeMap<Name, ItemKind> = BTreeMap::new();

    for item in &tree.items {
        if !item.key.kind.has_file_scope_name() || item.name.is_missing() {
            continue;
        }
        // Only the first declaration of a duplicate name determines the export slot
        // (even across different `ItemKind`s like `record Foo` + `function Foo`).
        if item.key.nth > 0 || shared.contains(&item.name) || private_names.contains_key(&item.name)
        {
            continue;
        }

        if let Some(visibility) = visibility(file_kind, item.key.kind, item.shared) {
            shared.insert(&item.name);
            entries.push(ExportEntry {
                name: item.name.clone(),
                kind: item.key.kind,
                item: item.key.clone(),
                shared: item.shared,
                visibility,
            });
        } else {
            private_names.insert(item.name.clone(), item.key.kind);
        }
    }

    let right_names = tree
        .items
        .iter()
        .filter(|item| item.key.kind.has_file_scope_name())
        .filter_map(|item| right_name(&item.name, is_named_capitalized(item.key.kind)));
    let refused_names = tree.refused_names.iter().cloned().chain(right_names);
    FileExports {
        entries,
        private_names,
        refused_names: refused_names.collect(),
    }
}
