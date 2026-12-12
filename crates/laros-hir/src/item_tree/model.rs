//! Position-free data structures for [`ItemTree`] and [`ItemSourceMap`].

use std::collections::BTreeMap;

use laros_base::{FilePath, Name, TextRange};
use laros_syntax::SyntaxNodePtr;

/// The kind of a top-level (or `impl`-nested) declaration in an [`ItemTree`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ItemKind {
    Function,
    Component,
    Page,
    Layout,
    Store,
    Record,
    Union,
    Newtype,
    Interface,
    Impl,
    Collection,
    Tag,
    Session,
    Cookie,
    Metric,
    Config,
    Tokens,
    Theme,
    Test,
    Constant,
    Setup,
}

impl ItemKind {
    /// Returns `true` if this declaration introduces a type name (`record`, `union`, `newtype`, `interface`, `collection`).
    #[must_use]
    pub const fn is_type(self) -> bool {
        matches!(
            self,
            Self::Record | Self::Union | Self::Newtype | Self::Interface | Self::Collection
        )
    }

    /// Returns `true` if this declaration introduces a top-level name in file scope.
    ///
    /// `session SessionData` configures the session using an existing record type and does
    /// NOT declare a new top-level name.
    #[must_use]
    pub const fn has_file_scope_name(self) -> bool {
        !matches!(
            self,
            Self::Impl
                | Self::Session
                | Self::Config
                | Self::Tokens
                | Self::Theme
                | Self::Test
                | Self::Setup
        )
    }
}

/// Sharing modifier on a declaration (`docs/design.md:28665`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Shared {
    None,
    Export,
    Expose,
}

/// Identifies the enclosing `impl` block for a method item (`docs/design.md:28671`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ImplKey {
    pub target_type: Name,
    pub interface_name: Option<Name>,
}

/// Stable, position-free identity of a declaration within a file (`docs/design.md:28670-28674`).
///
/// In a valid file `nth` is always `0`. When a file contains duplicate declarations of
/// the same `(kind, name, container)`, `nth` disambiguates them in written order (`0, 1, ...`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ItemKey {
    pub file: FilePath,
    pub kind: ItemKind,
    pub name: Name,
    pub nth: u32,
    pub container: Option<ImplKey>,
}

/// One named specifier inside `import { ... } from "..."`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImportSpec {
    /// Exported name in the target module (identifier or string literal like `"$t"`).
    pub imported: Name,
    /// Local binding name in this file (defaults to `imported` when no `as` alias is written).
    pub local: Name,
    /// `true` if the imported name was written as a string literal (`"$t"`).
    pub is_string_name: bool,
    /// `true` if an explicit `as <local>` alias was written.
    pub has_alias: bool,
}

/// Form of an `import` declaration (`docs/design.md:11980-11998`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ImportKind {
    /// `import { a, b as c } from "..."`
    Named(Vec<ImportSpec>),
    /// `import Stripe from "stripe"` or `import hero from "./hero.png"`
    Default(Name),
    /// `import * as d3 from "d3"`
    Namespace(Name),
    /// `import "leaflet/dist/leaflet.css"`
    SideEffect,
}

/// One position-free `import` declaration as written in a file.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Import {
    pub kind: ImportKind,
    pub path: String,
}

/// Canonical, position-free signature representation (no bodies, no comments, no byte offsets).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SignatureText {
    /// Canonical space-separated non-trivia signature tokens.
    pub canonical: String,
    /// Whether this item has an explicit `return_type` of `void` (for functions).
    pub is_void_return: bool,
    /// Parameter names in written order (for functions, components, pages, layouts, tags).
    pub param_names: Vec<Name>,
    /// Field names in written order (for records and collections).
    pub field_names: Vec<Name>,
    /// `env` declaration entries extracted from a `config` block (for `project_modules`).
    pub env_decls: Vec<EnvDeclSummary>,
}

/// Position-free summary of an `env` declaration inside `app.config.lr`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnvDeclSummary {
    pub name: Name,
    pub is_public: bool,
    pub has_default: bool,
    pub attrs: Vec<Name>,
}

/// One position-free declaration in an [`ItemTree`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Item {
    pub key: ItemKey,
    pub kind: ItemKind,
    pub name: Name,
    pub shared: Shared,
    /// Attribute names only (attribute arguments are code, lowered in `signature_body`).
    pub attrs: Vec<Name>,
    pub signature: SignatureText,
    /// Nested methods inside an `impl` or `interface`.
    pub inner: Vec<Item>,
}

/// Position-free summary of a file's imports, top-level declarations, and setup statements.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ItemTree {
    pub imports: Vec<Import>,
    pub items: Vec<Item>,
    pub setup_count: u32,
}

impl ItemTree {
    /// Iterates over all items including nested `impl`/`interface` methods in deterministic written order.
    pub fn all_items(&self) -> impl Iterator<Item = &Item> {
        self.items
            .iter()
            .flat_map(|item| std::iter::once(item).chain(item.inner.iter()))
    }

    /// Finds an item by its [`ItemKey`].
    #[must_use]
    pub fn find_item(&self, key: &ItemKey) -> Option<&Item> {
        for item in &self.items {
            if &item.key == key {
                return Some(item);
            }
            for inner in &item.inner {
                if &inner.key == key {
                    return Some(inner);
                }
            }
        }
        None
    }
}

/// Source locations for an import declaration (stored outside [`ItemTree`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImportSource {
    pub decl_ptr: SyntaxNodePtr,
    pub path_range: Option<TextRange>,
    pub spec_ptrs: Vec<SyntaxNodePtr>,
}

/// Side table mapping [`ItemTree`] entries to CST [`SyntaxNodePtr`]s.
///
/// Kept separate from [`ItemTree`] so whitespace/comment edits backdate `file_items`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSourceMap {
    pub item_ptrs: BTreeMap<ItemKey, SyntaxNodePtr>,
    pub import_sources: Vec<ImportSource>,
}

impl ItemSourceMap {
    /// Returns the CST pointer for `key`, if present.
    #[must_use]
    pub fn item_ptr(&self, key: &ItemKey) -> Option<SyntaxNodePtr> {
        self.item_ptrs.get(key).copied()
    }
}
