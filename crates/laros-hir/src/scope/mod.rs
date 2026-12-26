//! `file_scope` and `project_modules`: import resolution, exact-case file matching,
//! names declared twice, and `db`/`content`/`env` module maps
//! (Language specification → Modules → Imports; The front end → Imports and file scope).

mod imports;
mod path;
mod project;
mod repeated;
mod resolver;
mod shared_name;
mod unneeded_packages;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use laros_base::{FilePath, Name};
use laros_diagnostics::{Arg, NoteId};

use crate::body::Body;
use crate::declared::{as_renamed, is_named_capitalized};
use crate::exports::FileExports;
use crate::item_tree::{ItemKey, ItemKind};
use crate::resolve::NamesToOffer;

pub use imports::{resolve_file_scope, resolve_file_scope_in};
pub(crate) use path::{names_laros_file, path_from_root};
pub use project::{DbLookup, DbModuleInfo, EnvVarInfo, ProjectModules};
pub use repeated::collections_named_elsewhere;
pub(crate) use shared_name::{FoundName, SharedName, nothing_called};

/// The resolved target of a binding in [`FileScope`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum FileBinding {
    /// A top-level declaration in this file.
    LocalItem(ItemKey),
    /// A declaration imported from another `.lr` file.
    ImportedItem(ItemKey),
    /// A whole-module namespace import (`import * as ns from "..."`).
    ImportedNamespace { target: ImportTarget },
    /// A binding imported from a `.ts` binding file in `bindings/`.
    BindingFileExport { file: FilePath, export_name: Name },
    /// A binding imported from an npm package (default, named, or namespace).
    PackageImport {
        package: String,
        export_name: Option<Name>,
    },
    /// An imported static asset (image, SVG, video, audio, PDF, or WASM).
    Asset { file: FilePath, kind: AssetKind },
    /// An import that failed to resolve still declares its name as `Unknown`
    /// so downstream uses emit zero cascading errors (The front end → Imports and file scope).
    ImportError,
}

impl FileBinding {
    /// Whether this declaration of `name` and another of it, whose names start with a capital
    /// letter or don't (`capitalized`), are of kinds that start with different ones, like
    /// `record todo` and a parameter `todo`. One of the two has the wrong first letter then, and
    /// that's the one error: with it mended, they're two names (Lexical structure → Names,
    /// rule 7).
    ///
    /// A name of a package's or an import's own is never wrong, so it's a second declaration.
    fn is_misnamed_beside(&self, name: &Name, capitalized: bool) -> bool {
        self.is_named_capitalized(name)
            .is_some_and(|this| this != capitalized)
    }

    /// What this declaration of `name` is called once its first letter is right: `name` itself,
    /// unless it's a declaration's of a Laros file and starts with the wrong one.
    pub(crate) fn as_renamed(&self, name: &Name) -> Name {
        match self.is_named_capitalized(name) {
            Some(capitalized) => as_renamed(name, capitalized),
            None => name.clone(),
        }
    }

    /// Whether the kind of declaration that gave `name` has names that start with a capital
    /// letter, or `None` when the name is no declaration's of a Laros file.
    fn is_named_capitalized(&self, name: &Name) -> Option<bool> {
        match self {
            Self::LocalItem(item) | Self::ImportedItem(item) => {
                (item.name.ident() == Some(name)).then(|| is_named_capitalized(item.kind))
            }
            Self::ImportedNamespace { .. }
            | Self::BindingFileExport { .. }
            | Self::PackageImport { .. }
            | Self::Asset { .. }
            | Self::ImportError => None,
        }
    }
}

/// Resolved target of an import path.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImportTarget {
    /// A `.lr` file, and the path that names it as the import writes it, `./lib`: what an
    /// import of one of the file's types by name says too.
    LarosFile {
        file: FilePath,
        path: String,
    },
    BindingFile(FilePath),
    Package(String),
    Asset(FilePath, AssetKind),
    PackageStylesheet(String),
}

/// Allowed static asset kinds (Language specification → Modules → Imports, rule 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    Image,
    Svg,
    MediaOrBinary,
}

/// Resolved top-level scope of a single `.lr` file (completely position-free): what its names
/// mean. The errors of its imports and of names declared twice aren't in it, so one whose text
/// changes, like the names near a misspelled one, resolves no body again.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct FileScope {
    pub bindings: BTreeMap<Name, FileBinding>,
    /// What each name of [`FileScope::bindings`] is, as the redeclaration error names it: a
    /// declaration of the file, with its place, or an import, with its path.
    pub declared_as: BTreeMap<Name, Arg>,
    /// What stands at the file's top level without its name.
    pub lost: LostNames,
    pub stylesheets: Vec<String>,
}

impl FileScope {
    /// What the file declares or imports as `name`, for the redeclaration error at another
    /// declaration of it, whose names start with a capital letter or don't (`capitalized`).
    /// `None` when it's neither, as for a name of the standard library, which can be reused
    /// (Declarations → Scope, rule 3), and when [the first letter of one is
    /// wrong](FileBinding::is_misnamed_beside).
    pub(crate) fn declared(&self, name: &Name, capitalized: bool) -> Option<Arg> {
        let binding = self.bindings.get(name)?;
        if binding.is_misnamed_beside(name, capitalized) {
            return None;
        }
        let what = self.declared_as.get(name).cloned();
        Some(what.unwrap_or_else(|| Arg::Note(NoteId::ADeclaration, Box::new([]))))
    }

    /// The unions the file declares or imports by name, in the order of the names it gives them.
    pub fn unions(&self) -> impl Iterator<Item = &ItemKey> {
        self.bindings.values().filter_map(|binding| match binding {
            FileBinding::LocalItem(item) | FileBinding::ImportedItem(item) => {
                (item.kind == ItemKind::Union).then_some(item)
            }
            FileBinding::ImportedNamespace { .. }
            | FileBinding::BindingFileExport { .. }
            | FileBinding::PackageImport { .. }
            | FileBinding::Asset { .. }
            | FileBinding::ImportError => None,
        })
    }
}

/// The declarations and imports of a file's top level that an error keeps from declaring their
/// names: most lost their own to it, like `record { string id }`. A name found nowhere may be
/// one of these, so while one it could mean is there it gets no error of its own: the lost
/// name's error is the one (Compiler → 10. The front end → Scopes inside a body, item 4).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct LostNames {
    /// The kinds of the declarations with no name.
    pub declarations: BTreeSet<ItemKind>,
    /// Whether an import has a name that broke. It could be a name of any kind.
    pub imports: bool,
    /// The names an error refuses to declare though it's plain what they are, so only a use of
    /// that very name may mean one: those of a declaration the grammar refuses
    /// ([`ItemTree::refused_names`]), of an import beside a missing `,` that's not found, and of
    /// a declaration or an import whose name is already another's (`F005`).
    ///
    /// [`ItemTree::refused_names`]: crate::item_tree::ItemTree::refused_names
    pub refused: BTreeSet<Name>,
    /// The names that the file's declarations and imports starting with the wrong letter are to
    /// have, like the `Card` of `component card`. They're declared by the names they have, so a
    /// use of the right one finds nothing, and the wrong letter's error is the one (Lexical
    /// structure → Names, rule 7).
    pub to_be: BTreeSet<Name>,
}

/// What resolving a file's imports reads of the rest of the project: implemented once over the
/// query database, and once over a list of files for tests.
pub trait ProjectView {
    /// Whether the project has a file of exactly this path, letter case included.
    fn has_file(&self, path: &FilePath) -> bool;

    /// Every file of the project, sorted by path. Read only when an exact lookup misses, to find
    /// the path in another letter case and a near name in its folder.
    fn all_files(&self) -> Vec<FilePath>;

    /// What the `.lr` file at `path` shares, or `None` when it isn't one of the project's.
    fn exports_of(&self, path: &FilePath) -> Option<Arc<FileExports>>;
}

/// What resolving a body reads of the rest of the project, beyond its file's scope. Each is
/// asked for only when the code names something it settles, so a body that names nothing of the
/// kind reads none of it, and no edit elsewhere resolves it again.
pub trait ProjectNames {
    /// The modules made from the project, for a member of `db`, `content` or `env`.
    fn modules(&self) -> Arc<ProjectModules>;

    /// What the `.lr` file at `path` shares, for a name read through `import * as` or
    /// `db.<file>`. `None` when it isn't one of the project's.
    fn shared_by(&self, path: &FilePath) -> Option<Arc<FileExports>>;

    /// The names a use of a case may have ([`UnionSig::names_of_cases`]), of the unions the file
    /// declares or imports ([`FileScope::unions`]): asked for only at a name that would otherwise
    /// be an error: one that's found nowhere, a JavaScript global Laros replaces, or one a setup
    /// statement starts with.
    ///
    /// [`UnionSig::names_of_cases`]: crate::item_tree::UnionSig::names_of_cases
    fn own_cases(&self) -> Arc<BTreeSet<Name>>;

    /// The names that the clauses of the declaration whose body this is give it as values
    /// ([`provided_names`](crate::provided_names)): asked for only at a name that would otherwise
    /// be an error.
    fn provided_names(&self) -> Arc<BTreeSet<Name>>;

    /// The signature body of the declaration whose body this is, where the type of a constant stands:
    /// asked for only at C#'s `new()`, which takes the place of a value of that type. `None` when it
    /// isn't known.
    fn signature(&self) -> Option<Arc<Body>> {
        None
    }

    /// What the names of the file, whose scope is `scope`, offer one that's found nowhere. It's
    /// the same for each body of the file, so a project that keeps its answers makes it once.
    fn names_to_offer(&self, scope: &FileScope) -> Arc<NamesToOffer> {
        Arc::new(NamesToOffer::of(scope))
    }
}

/// A project known by its modules alone: no file's own names, so a member read through
/// `import * as` is left unchecked, and no declaration's clauses.
impl ProjectNames for ProjectModules {
    fn modules(&self) -> Arc<ProjectModules> {
        Arc::new(self.clone())
    }

    fn shared_by(&self, _path: &FilePath) -> Option<Arc<FileExports>> {
        None
    }

    fn own_cases(&self) -> Arc<BTreeSet<Name>> {
        Arc::default()
    }

    fn provided_names(&self) -> Arc<BTreeSet<Name>> {
        Arc::default()
    }
}
