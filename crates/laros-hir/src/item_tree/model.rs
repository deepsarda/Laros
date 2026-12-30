//! Position-free data structures for [`ItemTree`].

use std::collections::{BTreeMap, BTreeSet};

use laros_base::{FilePath, ImportKey, Name};
use laros_diagnostics::NoteId;

use super::signature::{CollectionSig, RecordSig, Signature};
pub use laros_base::{Container, ImplKey, ItemKey, ItemKind, ItemName};

/// Sharing modifier on a declaration (Compiler → 10. The front end → Name resolution → A file's items, exports and kind).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Shared {
    None,
    Export,
    Expose,
}

/// One named specifier inside `import { ... } from "..."`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImportSpec {
    /// Exported name in the target module (identifier or string literal like `"$t"`).
    pub imported: Name,
    /// Local binding name in this file (defaults to `imported` when no `as` alias is written).
    pub local: Name,
}

impl ImportSpec {
    /// A name error recovery lost: it stands in the list, and nothing says what it is.
    #[must_use]
    pub(super) fn missing() -> Self {
        Self {
            imported: Name::missing(),
            local: Name::missing(),
        }
    }
}

/// Form of an `import` declaration (Language specification → Modules → Imports).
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
    /// The path as written, which may be the empty one of `import { a } from ""`. `None` when
    /// the import has none, or one with an `@{…}` in it: the syntax error is the one, and its
    /// names import nothing.
    pub path: Option<String>,
    /// How many of the file's top-level declarations ([`ItemTree::items`]) are written before
    /// it: where its names bind among theirs, so of an import and a declaration of one name,
    /// the later is the one redeclared (Language specification → Declarations → Scope, rule 3).
    pub items_before: u32,
}

/// One position-free declaration in an [`ItemTree`].
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Item {
    /// Its id's key, which holds its kind ([`Item::kind`]).
    pub key: ItemKey,
    /// The name this declaration declares in its file's scope; [`Name::missing`] when it
    /// declares none ([`ItemKind::has_file_scope_name`]) or error recovery lost it.
    pub name: Name,
    pub shared: Shared,
    /// Attribute names only (attribute arguments are code, lowered in `signature_body`).
    pub attrs: Vec<Name>,
    /// Its signature as written, of its own kind.
    pub signature: Signature,
    /// Whether a syntax error stands in what others read of it: the head of a function or a component, and all of
    /// a record, a union, an interface, an `impl` or a store but what its functions do. A field, a case or a
    /// parameter that isn't there may be a lost one, so type checking has no error for it.
    pub has_lost_part: bool,
    /// Nested methods inside an `impl` or `interface`.
    pub inner: Vec<Item>,
}

impl Import {
    /// The path its id's key holds: the one written, or an empty one for an import without.
    fn key_path(&self) -> &str {
        self.path.as_deref().unwrap_or_default()
    }
}

impl Item {
    /// Its kind, which its key holds.
    #[must_use]
    pub fn kind(&self) -> ItemKind {
        self.key.kind
    }
}

/// Position-free summary of a file's imports, top-level declarations, and setup statements.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ItemTree {
    pub imports: Vec<Import>,
    pub items: Vec<Item>,
    /// The names of declarations written at the top level in a way the grammar refuses, like
    /// the `Color` of `enum Color { … }`. Nothing declares them, and their syntax error is the
    /// one, so a use of one in this file, or an import of it, is no second error.
    pub refused_names: BTreeSet<Name>,
    /// The names that a line at the top level gives a value to, like `retries = 4`, each with the number
    /// of the first such setup statement. One that nothing declares is a variable whose type is missing.
    pub assigned_names: BTreeMap<Name, u32>,
    pub setup_count: u32,
}

impl ItemTree {
    /// Iterates over all items including nested `impl`/`interface` methods in deterministic written order.
    pub fn all_items(&self) -> impl Iterator<Item = &Item> {
        self.items
            .iter()
            .flat_map(|item| std::iter::once(item).chain(item.inner.iter()))
    }

    /// The key of the `index`th import of the tree of `file`: its path, and how many imports of
    /// the same path come before it.
    #[must_use]
    pub fn import_key(&self, file: &FilePath, index: usize) -> Option<ImportKey> {
        self.import_keys(file).nth(index)
    }

    /// The key of each import of the tree of `file` ([`Self::import_key`]), in written order.
    pub fn import_keys(&self, file: &FilePath) -> impl Iterator<Item = ImportKey> {
        let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
        self.imports.iter().map(move |import| {
            let path = import.key_path();
            let seen = seen.entry(path).or_default();
            let nth = *seen;
            *seen += 1;
            ImportKey {
                file: file.clone(),
                path: path.into(),
                nth,
            }
        })
    }

    /// What `self` has in an `impl` for the type `ty` of this file, each with what it is: the type's fields, and
    /// the functions of its `impl`s.
    #[must_use]
    pub fn members_of(&self, ty: &str) -> BTreeMap<Name, NoteId> {
        let mut members = BTreeMap::new();
        for item in &self.items {
            if let ItemName::Impl(key) = &item.key.name
                && key.type_name() == ty
            {
                let functions = item.inner.iter().map(|function| &function.name);
                members.extend(functions.map(|name| (name.clone(), NoteId::AFunction)));
            } else if let Signature::Record(RecordSig { fields, .. })
            | Signature::Collection(CollectionSig { fields, .. }) = &item.signature
                && item.name.as_str() == ty
            {
                members.extend(
                    fields
                        .iter()
                        .map(|field| (field.name.clone(), NoteId::AField)),
                );
            }
        }
        members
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
