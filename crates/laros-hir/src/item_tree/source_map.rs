//! [`ItemSourceMap`]: where each declaration and import of an [`ItemTree`](super::ItemTree) is
//! in its file.
//!
//! Kept apart from the tree, so an edit that only moves code changes the map and leaves the
//! tree, and every query built from it, as it was. Placing a diagnostic's item or import anchor
//! reads it (Compiler → 12. Diagnostics → Anchors: where a diagnostic points).

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use laros_base::{ImportKey, Name, TextRange, TextSize};
use laros_diagnostics::{ImportPart, ItemPart};
use laros_syntax::SyntaxNodePtr;
use laros_syntax::ast::{self, AstNode};

use super::{ItemKey, PartRanges};

/// Where an import declaration and its parts are.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImportSource {
    pub decl_ptr: SyntaxNodePtr,
    /// The path's string; `None` when the import has none.
    pub path_ptr: Option<SyntaxNodePtr>,
    /// All that it names, with its braces; `None` when it names nothing.
    pub names_ptr: Option<SyntaxNodePtr>,
    /// Each name it brings in, in written order.
    pub specs: Vec<SpecSource>,
}

/// Where one name an import brings in is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpecSource {
    /// All of it, with its `as`; the list it's missing from when none stands there.
    pub ptr: SyntaxNodePtr,
    /// The name it imports, before its `as`; `None` when it has none, as in `* as d3`.
    pub imported_ptr: Option<SyntaxNodePtr>,
}

impl SpecSource {
    pub(super) fn of(spec: &ast::ImportSpec) -> Self {
        let string = spec
            .string_expr()
            .map(|string| SyntaxNodePtr::new(string.syntax()));
        let name = || {
            spec.name_def()
                .map(|name| SyntaxNodePtr::new(name.syntax()))
        };
        Self {
            ptr: SyntaxNodePtr::new(spec.syntax()),
            imported_ptr: string.or_else(name),
        }
    }

    /// Where a name should stand and none does: at `ptr`.
    pub(super) const fn missing(ptr: SyntaxNodePtr) -> Self {
        Self {
            ptr,
            imported_ptr: None,
        }
    }
}

/// Side table mapping the entries of an [`ItemTree`](super::ItemTree) to CST
/// [`SyntaxNodePtr`]s.
///
/// Kept separate from it so whitespace/comment edits backdate `file_items`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemSourceMap {
    pub item_ptrs: BTreeMap<ItemKey, SyntaxNodePtr>,
    /// Where the parts of each declaration are, to place an error at one of them.
    pub item_parts: BTreeMap<ItemKey, PartRanges>,
    /// The names a syntax error refuses to declare in the `impl` or the `interface` around each
    /// of its functions, like the `T` of `impl<T> Page<T>`; no entry where it refuses none.
    /// Worked out once for all of them, and kept beside the pointers because what lowers a
    /// function's body starts here.
    pub refused_around: BTreeMap<ItemKey, Arc<[Name]>>,
    pub import_sources: BTreeMap<ImportKey, ImportSource>,
}

impl ItemSourceMap {
    /// Returns the CST pointer for `key`, if present.
    #[must_use]
    pub fn item_ptr(&self, key: &ItemKey) -> Option<SyntaxNodePtr> {
        self.item_ptrs.get(key).copied()
    }

    /// The declarations in whose text one of `errors` starts. An `impl` or an interface has those of its functions too.
    #[must_use]
    pub fn items_around(&self, errors: &[TextRange]) -> HashSet<&ItemKey> {
        let mut places: Vec<TextSize> = errors.iter().map(|error| error.start()).collect();
        places.sort_unstable();
        let has_one = |text: TextRange| {
            let next = places.partition_point(|&at| at < text.start());
            places.get(next).is_some_and(|&at| at <= text.end())
        };
        let items = self.item_ptrs.iter();
        let around = items.filter(|(_, item)| has_one(item.text_range()));
        around.map(|(key, _)| key).collect()
    }

    /// The names refused in what the function `key` names stands in; none for any other
    /// declaration.
    #[must_use]
    pub fn refused_around(&self, key: &ItemKey) -> &[Name] {
        self.refused_around.get(key).map_or(&[], |names| names)
    }

    /// The range of `part` of the declaration `key` names. A declaration whose name recovery lost
    /// places its name at the whole declaration, and one with no word of its kind that word at its
    /// name; any other part it doesn't have places nowhere.
    #[must_use]
    pub fn item_range(&self, key: &ItemKey, part: ItemPart) -> Option<TextRange> {
        let whole = self.item_ptr(key)?.text_range();
        let found = self.item_parts.get(key).and_then(|parts| parts.get(part));
        match part {
            ItemPart::Whole => Some(whole),
            ItemPart::Name => Some(found.unwrap_or(whole)),
            ItemPart::Word => found.or_else(|| self.item_range(key, ItemPart::Name)),
            ItemPart::Sharing
            | ItemPart::SharingAndSpace
            | ItemPart::Param(_)
            | ItemPart::Field(_)
            | ItemPart::Attr(_)
            | ItemPart::TypeParam(_)
            | ItemPart::Member(_)
            | ItemPart::MemberField { .. }
            | ItemPart::Setting(_)
            | ItemPart::SettingColon(_)
            | ItemPart::EnvBlockOf(_)
            | ItemPart::Env(_)
            | ItemPart::EnvType(_)
            | ItemPart::TokenGroup(_)
            | ItemPart::Token { .. } => found,
        }
    }

    /// The range of `part` of the import `key` names: its path (the whole import when the path
    /// is missing), all of its names (the whole import when it has none), one of its names (the whole import when it has fewer), or what one of them
    /// imports (all of that name when it has no such part).
    #[must_use]
    pub fn import_range(&self, key: &ImportKey, part: ImportPart) -> Option<TextRange> {
        let src = self.import_sources.get(key)?;
        let whole = src.decl_ptr.text_range();
        let spec = |n| usize::try_from(n).ok().and_then(|n| src.specs.get(n));
        Some(match part {
            ImportPart::Whole => whole,
            ImportPart::Path => src.path_ptr.map_or(whole, |ptr| ptr.text_range()),
            ImportPart::Names => src.names_ptr.map_or(whole, |ptr| ptr.text_range()),
            ImportPart::Specifier(n) => spec(n).map_or(whole, |spec| spec.ptr.text_range()),
            ImportPart::Imported(n) => spec(n).map_or(whole, |spec| {
                spec.imported_ptr.unwrap_or(spec.ptr).text_range()
            }),
        })
    }
}
