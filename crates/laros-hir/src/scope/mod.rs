//! `file_scope` and `project_modules`: import resolution, exact-case file matching,
//! duplicate top-level declaration detection, and `db`/`content`/`env` module maps
//! (`docs/design.md:11973-12140, 28676-28708`).

mod imports;
mod kinds;
mod path;
mod project;

use std::collections::BTreeMap;

use laros_base::{FilePath, Name};
use laros_diagnostics::{Arg, Code};

use crate::item_tree::ItemKey;

pub use imports::{resolve_file_scope, resolve_file_scope_with_lookup};
pub use project::{DbLookup, DbModuleInfo, EnvVarInfo, ProjectModules};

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
    /// so downstream uses emit zero cascading errors (`docs/design.md:28702`).
    ImportError,
}

/// Resolved target of an import path.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImportTarget {
    LarosFile(FilePath),
    BindingFile(FilePath),
    Package(String),
    Asset(FilePath, AssetKind),
    PackageStylesheet(String),
}

/// Allowed static asset kinds (`docs/design.md:12045-12055`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    Image,
    Svg,
    MediaOrBinary,
}

/// Position-free anchor for a [`ScopeDiagnostic`], resolved to a source span via [`crate::ItemSourceMap`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ScopeDiagAnchor {
    /// Points at an import declaration's path string literal.
    ImportPath { import_idx: usize },
    /// Points at a specific specifier inside an import declaration.
    ImportSpec { import_idx: usize, spec_idx: usize },
    /// Points at a top-level item declaration (e.g., duplicate declaration `F005`).
    Item(ItemKey),
}

/// Position-free diagnostic emitted during `file_scope` construction.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ScopeDiagnostic {
    pub code: Code,
    pub anchor: ScopeDiagAnchor,
    pub args: Vec<Arg>,
    /// Optional safe text replacement for `laros fix` (e.g., corrected import path casing for `F003`).
    pub safe_replacement: Option<String>,
}

/// Resolved top-level scope of a single `.lr` file (completely position-free).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct FileScope {
    pub bindings: BTreeMap<Name, FileBinding>,
    pub stylesheets: Vec<String>,
    pub diagnostics: Vec<ScopeDiagnostic>,
}
