//! [`ItemSourceMap`]: where each declaration and import of an [`ItemTree`](super::ItemTree) is
//! in its file.
//!
//! Kept apart from the tree, so an edit that only moves code changes the map and leaves the
//! tree, and every query built from it, as it was. Placing a diagnostic's item or import anchor
//! reads it (Compiler → 12. Diagnostics → Anchors: where a diagnostic points).

use std::collections::BTreeMap;
use std::sync::Arc;

use laros_base::{ImportKey, Name, TextRange};
use laros_diagnostics::{ImportPart, ItemPart};
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxNode, SyntaxNodePtr};

use super::{ConfigPart, ItemKey, config_parts, env_decls};

/// Where an import declaration and its parts are.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ImportSource {
    pub decl_ptr: SyntaxNodePtr,
    /// The path's string; `None` when the import has none.
    pub path_ptr: Option<SyntaxNodePtr>,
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

    /// The names refused in what the function `key` names stands in; none for any other
    /// declaration.
    #[must_use]
    pub fn refused_around(&self, key: &ItemKey) -> &[Name] {
        self.refused_around.get(key).map_or(&[], |names| names)
    }

    /// The range of `part` of the declaration `key` names, in the file whose tree is `root`. A
    /// declaration whose name recovery lost places its name at the whole declaration; a part it
    /// doesn't have places nowhere.
    #[must_use]
    pub fn item_range(
        &self,
        root: &SyntaxNode,
        key: &ItemKey,
        part: ItemPart,
    ) -> Option<TextRange> {
        let ptr = self.item_ptr(key)?;
        let decl = ptr.to_node(root);
        match part {
            ItemPart::Whole => Some(ptr.text_range()),
            ItemPart::Name => {
                let name = child::<ast::NameDef>(&decl);
                Some(name.map_or_else(|| ptr.text_range(), |name| range_of(&name)))
            }
            ItemPart::Param(n) => {
                let list = child::<ast::ParamList>(&decl)?;
                Some(range_of(&nth(list.params(), n)?))
            }
            ItemPart::Field(n) => {
                let fields = decl.children().filter_map(ast::FieldDecl::cast);
                Some(range_of(&nth(fields, n)?))
            }
            ItemPart::Attr(n) => {
                let attributes = decl.children().filter_map(ast::Attribute::cast);
                Some(range_of(&nth(attributes, n)?))
            }
            ItemPart::TypeParam(n) => {
                let list = child::<ast::TypeParamList>(&decl)?;
                Some(range_of(&nth(list.type_params(), n)?.name_def()?))
            }
            ItemPart::Member(n) => {
                let union = ast::UnionDecl::cast(decl)?;
                Some(range_of(&nth(union.union_members(), n)?.name_def()?))
            }
            ItemPart::MemberField { member, field } => {
                let union = ast::UnionDecl::cast(decl)?;
                let list = nth(union.union_members(), member)?.param_list()?;
                Some(range_of(&nth(list.params(), field)?.name_def()?))
            }
            ItemPart::Setting(n) => {
                let config = ast::ConfigDecl::cast(decl)?;
                let settings = config_parts(&config)
                    .into_iter()
                    .filter_map(|part| match part {
                        ConfigPart::Setting(entry) => Some(entry),
                        ConfigPart::Env(_) => None,
                    });
                Some(range_of(&nth(settings, n)?.config_key()?))
            }
            ItemPart::Env(n) => {
                let config = ast::ConfigDecl::cast(decl)?;
                Some(range_of(&nth(env_decls(&config), n)?.name_def()?))
            }
            ItemPart::TokenGroup(n) => {
                let groups = decl.children().filter_map(ast::TokenGroup::cast);
                Some(range_of(&nth(groups, n)?.name_def()?))
            }
            ItemPart::Token { group, token } => {
                let groups = decl.children().filter_map(ast::TokenGroup::cast);
                let tokens = nth(groups, group)?.token_entries();
                Some(range_of(&nth(tokens, token)?.name_def()?))
            }
        }
    }

    /// The range of `part` of the import `key` names: its path (the whole import when the path
    /// is missing), one of its names (the whole import when it has fewer), or what one of them
    /// imports (all of that name when it has no such part).
    #[must_use]
    pub fn import_range(&self, key: &ImportKey, part: ImportPart) -> Option<TextRange> {
        let src = self.import_sources.get(key)?;
        let whole = src.decl_ptr.text_range();
        let spec = |n| usize::try_from(n).ok().and_then(|n| src.specs.get(n));
        Some(match part {
            ImportPart::Whole => whole,
            ImportPart::Path => src.path_ptr.map_or(whole, |ptr| ptr.text_range()),
            ImportPart::Specifier(n) => spec(n).map_or(whole, |spec| spec.ptr.text_range()),
            ImportPart::Imported(n) => spec(n).map_or(whole, |spec| {
                spec.imported_ptr.unwrap_or(spec.ptr).text_range()
            }),
        })
    }
}

/// The first `N` directly in `node`.
fn child<N: AstNode>(node: &SyntaxNode) -> Option<N> {
    node.children().find_map(N::cast)
}

/// The `n`th of `parts`, counted from `0`.
fn nth<N>(parts: impl IntoIterator<Item = N>, n: u32) -> Option<N> {
    parts.into_iter().nth(usize::try_from(n).ok()?)
}

fn range_of(node: &impl AstNode) -> TextRange {
    node.syntax().text_range()
}
