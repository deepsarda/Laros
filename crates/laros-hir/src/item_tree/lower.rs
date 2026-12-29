//! CST-to-[`ItemTree`] lowering for top-level declarations and imports.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use laros_base::{FilePath, Name};
use laros_syntax::{
    SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr,
    ast::{self, AstNode},
};

use crate::body::names_refused_in;

use super::decl::{attr_names, extract_decl_name, extract_impl_key, extract_shared, spelled};
use super::model::{
    Container, Import, ImportKind, ImportSpec, Item, ItemKey, ItemKind, ItemName, ItemTree, Shared,
};
use super::signature::{Signature, lower_signature};
use super::source_map::{ImportSource, ItemSourceMap, SpecSource};
use super::{PartRanges, refused_names};

/// Lowers a parsed `SOURCE_FILE` CST into a position-free [`ItemTree`] and its [`ItemSourceMap`].
#[must_use]
pub fn lower_item_tree(file: &FilePath, root: &SyntaxNode) -> (ItemTree, ItemSourceMap) {
    let mut imports = Vec::new();
    let mut items = Vec::new();
    let mut refused = BTreeSet::new();
    let mut assigned = BTreeMap::new();
    let mut setup_count = 0u32;

    let mut import_sources: Vec<ImportSource> = Vec::new();
    let mut decls = DeclLowering::new(file);

    // Walk direct children (and descend transparently through top-level ERROR nodes).
    let mut stack: Vec<SyntaxNode> = root.children().collect();
    stack.reverse();

    while let Some(node) = stack.pop() {
        if node.kind() == SyntaxKind::ERROR {
            refused.extend(refused_names(&node));
            let mut inner_children: Vec<SyntaxNode> = node.children().collect();
            inner_children.reverse();
            stack.extend(inner_children);
            continue;
        }
        if let Some(decl) = ast::ImportDecl::cast(node.clone()) {
            let items_before = u32::try_from(items.len()).unwrap_or(u32::MAX);
            let (import, src) = lower_import(&decl, items_before);
            imports.push(import);
            import_sources.push(src);
            continue;
        }
        let Some(ast_item) = ast::Item::cast(node.clone()) else {
            continue;
        };
        if let ast::Item::SetupStmt(setup) = &ast_item {
            if let Some(name) = assigned_name(setup) {
                assigned.entry(name).or_insert(setup_count);
            }
            let key = ItemKey {
                file: file.clone(),
                kind: ItemKind::Setup,
                name: ItemName::Setup(setup_count),
                nth: 0,
                container: None,
            };
            decls
                .item_ptrs
                .insert(key.clone(), SyntaxNodePtr::new(&node));
            items.push(Item {
                key,
                name: Name::missing(),
                shared: Shared::None,
                attrs: Vec::new(),
                signature: Signature::Setup,
                has_lost_part: false,
                inner: Vec::new(),
            });
            setup_count += 1;
        } else {
            // The words that a `-` joins to its name.
            let mut behind = node.children();
            if behind.any(|child| child.kind() == SyntaxKind::NAME_DEF)
                && let Some(words) = behind.next().filter(|n| n.kind() == SyntaxKind::ERROR)
            {
                refused.extend(refused_names(&words));
            }
            items.push(decls.lower(&ast_item, None));
        }
    }

    let tree = ItemTree {
        imports,
        items,
        refused_names: refused,
        assigned_names: assigned,
        setup_count,
    };
    let map = ItemSourceMap {
        item_ptrs: decls.item_ptrs,
        item_parts: decls.item_parts,
        refused_around: decls.refused_around,
        import_sources: tree.import_keys(file).zip(import_sources).collect(),
    };
    (tree, map)
}

/// Whether `part` is an error node with more in it than signs, like the `||` between two cases.
fn loses_word(part: &SyntaxNode) -> bool {
    part.kind() == SyntaxKind::ERROR && part.text().to_string().contains(char::is_alphanumeric)
}

/// The name that `setup` gives a value to, when that's all there is before its `=`.
fn assigned_name(setup: &ast::SetupStmt) -> Option<Name> {
    setup.assign_op()?;
    let target = setup.exprs().next()?;
    let mut tokens = target
        .syntax()
        .descendants_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter(|token| !token.kind().is_trivia());
    let name = tokens.next().filter(|_| tokens.next().is_none())?;
    (name.kind() == SyntaxKind::NAME).then(|| Name::new(name.text()))
}

fn ast_item_to_kind(item: &ast::Item) -> ItemKind {
    match item {
        ast::Item::FunctionDecl(_) => ItemKind::Function,
        ast::Item::ComponentDecl(_) => ItemKind::Component,
        ast::Item::PageDecl(_) => ItemKind::Page,
        ast::Item::LayoutDecl(_) => ItemKind::Layout,
        ast::Item::StoreDecl(_) => ItemKind::Store,
        ast::Item::RecordDecl(_) => ItemKind::Record,
        ast::Item::UnionDecl(_) => ItemKind::Union,
        ast::Item::NewtypeDecl(_) => ItemKind::Newtype,
        ast::Item::InterfaceDecl(_) => ItemKind::Interface,
        ast::Item::ImplDecl(_) => ItemKind::Impl,
        ast::Item::CollectionDecl(_) => ItemKind::Collection,
        ast::Item::TagDecl(_) => ItemKind::Tag,
        ast::Item::SessionDecl(_) => ItemKind::Session,
        ast::Item::CookieDecl(_) => ItemKind::Cookie,
        ast::Item::MetricDecl(_) => ItemKind::Metric,
        ast::Item::ConfigDecl(_) => ItemKind::Config,
        ast::Item::TokensDecl(_) => ItemKind::Tokens,
        ast::Item::ThemeDecl(_) => ItemKind::Theme,
        ast::Item::TestDecl(_) => ItemKind::Test,
        ast::Item::ValueDecl(_) => ItemKind::Constant,
        ast::Item::SetupStmt(_) => ItemKind::Setup,
    }
}

fn lower_import(decl: &ast::ImportDecl, items_before: u32) -> (Import, ImportSource) {
    let decl_ptr = SyntaxNodePtr::new(decl.syntax());
    let path_node = decl.string_expr();
    let path_ptr = path_node
        .as_ref()
        .map(|path| SyntaxNodePtr::new(path.syntax()));
    let path = path_node.as_ref().and_then(plain_text);
    let list = decl
        .import_list()
        .map(|list| SyntaxNodePtr::new(list.syntax()));
    let one = || Some(SyntaxNodePtr::new(decl.import_spec()?.syntax()));

    let (kind, specs) = lower_import_names(decl);
    (
        Import {
            kind,
            path,
            items_before,
        },
        ImportSource {
            decl_ptr,
            path_ptr,
            names_ptr: list.or_else(one),
            specs,
        },
    )
}

/// The text `string` spells where an import takes plain text: its path, or a name written as a
/// string. `None` for one with a syntax error that leaves nothing to import by: an `@{…}`, which
/// has no value before the code runs, or a string that breaks off at its opening quote.
fn plain_text(string: &ast::StringExpr) -> Option<String> {
    let last = string.syntax().last_token()?;
    let value = string.value();
    let is_broken = last.kind() == SyntaxKind::STRING_OPEN || value.has_holes();
    (!is_broken).then(|| value.plain_text())
}

/// What an import names, and where each name is, in written order.
fn lower_import_names(decl: &ast::ImportDecl) -> (ImportKind, Vec<SpecSource>) {
    let spec = decl.import_spec();
    if let Some(list) = decl.import_list() {
        let (mut specs, mut sources): (Vec<_>, Vec<_>) =
            lower_import_list(&list).into_iter().unzip();
        // JavaScript's `import Chart, { Line } from "chart.js"`, an error at its `,`: the name
        // before it binds like a failed import, so its uses are no second error.
        if let Some(before) = spec {
            let bound = ImportSpec {
                local: lower_import_spec(&before).local,
                ..ImportSpec::missing()
            };
            specs.insert(0, bound);
            sources.insert(0, SpecSource::of(&before));
        }
        return (ImportKind::Named(specs), sources);
    }
    if let Some(spec) = spec {
        let local = one_name(decl, &spec);
        let kind = if spec.star_token().is_some() {
            ImportKind::Namespace(local)
        } else {
            ImportKind::Default(local)
        };
        return (kind, vec![SpecSource::of(&spec)]);
    }
    // With no name, only `import "pkg/file.css"` is whole. In `import from "./card"` or a lone
    // `import`, the import brings in something, and nothing says what.
    let kind = if decl.string_expr().is_some() && !has_from(decl) {
        ImportKind::SideEffect
    } else {
        ImportKind::Default(Name::missing())
    };
    (kind, Vec::new())
}

/// The names in an import's braces, in written order, each with where it is. A place where one
/// should stand and none does, as in `{ }`, `{ , User }` or `{ 5 }`, holds a missing one: the
/// syntax error there is the only one.
fn lower_import_list(list: &ast::ImportList) -> Vec<(ImportSpec, SpecSource)> {
    let lost = || {
        let at = SpecSource::missing(SyntaxNodePtr::new(list.syntax()));
        (ImportSpec::missing(), at)
    };
    let mut specs: Vec<(ImportSpec, SpecSource)> = Vec::new();
    // Whether something stands in front of the next `,`.
    let mut is_filled = false;
    for element in list.syntax().children_with_tokens() {
        match element {
            SyntaxElement::Node(node) => {
                let at = SpecSource::missing(SyntaxNodePtr::new(&node));
                specs.push(ast::ImportSpec::cast(node).map_or_else(
                    || (ImportSpec::missing(), at),
                    |spec| (lower_import_spec(&spec), SpecSource::of(&spec)),
                ));
                is_filled = true;
            }
            SyntaxElement::Token(token) if token.kind() == SyntaxKind::COMMA => {
                if !is_filled {
                    specs.push(lost());
                }
                is_filled = false;
            }
            SyntaxElement::Token(_) => {}
        }
    }
    if specs.is_empty() {
        specs.push(lost());
    }
    specs
}

/// The name an import with one name binds, missing where what the parser read isn't the name
/// that was meant. With no `from` after it, that's the word `from` itself, in
/// `import * as from "./card"`, and the word before the import broke off, in
/// `import type { User } from "./user"`.
fn one_name(decl: &ast::ImportDecl, spec: &ast::ImportSpec) -> Name {
    let local = lower_import_spec(spec).local;
    let broke_off = decl.string_expr().is_none() && spec.star_token().is_none();
    if !has_from(decl) && (broke_off || local.as_str() == "from") {
        Name::missing()
    } else {
        local
    }
}

/// Whether the import has its `from`.
fn has_from(decl: &ast::ImportDecl) -> bool {
    decl.syntax()
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .any(|token| token.kind() == SyntaxKind::NAME && token.text() == "from")
}

/// One name of an import, read by its parts (Modules → Imports: `( identifier | string_lit )
/// [ "as" identifier ]`). The name it imports is the string or the name before `as`, missing
/// where a keyword stands, which the parser already reported. The name it binds is the alias's,
/// missing where `as` has none (or a keyword), and with no alias it's the imported name itself,
/// which a string can't be.
fn lower_import_spec(spec: &ast::ImportSpec) -> ImportSpec {
    let spelled_or_missing =
        |def: ast::NameDef| spelled(def.syntax()).unwrap_or_else(Name::missing);
    let string = spec.string_expr();
    let string_name = string.as_ref().and_then(plain_text);
    let imported = match (string_name, &string) {
        (Some(text), _) => Name::from(text),
        (None, Some(_)) => Name::missing(),
        (None, None) => spec
            .name_def()
            .map_or_else(Name::missing, spelled_or_missing),
    };
    let alias = spec.import_alias();
    let local = match &alias {
        Some(alias) => alias
            .name_def()
            .map_or_else(Name::missing, spelled_or_missing),
        None if string.is_some() => Name::missing(),
        None => imported.clone(),
    };
    ImportSpec { imported, local }
}

/// What the declarations of a file lowered so far add up to, beside their items.
struct DeclLowering<'a> {
    file: &'a FilePath,
    /// How many of each kind, name and container came before: the next one's `nth`.
    seen_counts: BTreeMap<(ItemKind, ItemName, Option<Container>), u32>,
    item_ptrs: BTreeMap<ItemKey, SyntaxNodePtr>,
    item_parts: BTreeMap<ItemKey, PartRanges>,
    refused_around: BTreeMap<ItemKey, Arc<[Name]>>,
}

impl<'a> DeclLowering<'a> {
    const fn new(file: &'a FilePath) -> Self {
        Self {
            file,
            seen_counts: BTreeMap::new(),
            item_ptrs: BTreeMap::new(),
            item_parts: BTreeMap::new(),
            refused_around: BTreeMap::new(),
        }
    }

    fn lower(&mut self, item: &ast::Item, container: Option<Container>) -> Item {
        use ItemKind::{Collection, Impl, Interface, Record, Union};
        let node = item.syntax();
        let kind = ast_item_to_kind(item);
        let shared = extract_shared(node);
        let attrs = attr_names(node.children().filter_map(ast::Attribute::cast));
        let item_name = extract_decl_name(item);
        let ident = item_name.ident().cloned().unwrap_or_else(Name::missing);
        let name = if kind.has_file_scope_name() {
            ident.clone()
        } else {
            Name::missing()
        };

        let count_key = (kind, item_name.clone(), container.clone());
        let seen = self.seen_counts.entry(count_key).or_default();
        let nth = *seen;
        *seen += 1;

        let key = ItemKey {
            file: self.file.clone(),
            kind,
            name: item_name,
            nth,
            container,
        };
        self.item_ptrs.insert(key.clone(), SyntaxNodePtr::new(node));
        self.item_parts
            .insert(key.clone(), PartRanges::of(kind, node));

        let signature = lower_signature(item);
        debug_assert_eq!(signature.kind(), kind, "a signature is of its item's kind");

        // An impl's functions belong to its key; an interface's signatures, to the interface.
        let inner = if let ast::Item::ImplDecl(decl) = item {
            let container = Container::Impl(extract_impl_key(decl));
            self.lower_functions(node, decl.function_decls(), &container)
        } else if let ast::Item::InterfaceDecl(decl) = item {
            self.lower_functions(node, decl.function_decls(), &Container::Interface(ident))
        } else {
            Vec::new()
        };

        let has_lost_part = matches!(kind, Record | Collection | Union | Interface | Impl)
            && (node.children().any(|part| loses_word(&part))
                || signature.has_part_without_name()
                || inner.iter().any(|function| function.name.is_missing()));

        Item {
            key,
            name,
            shared,
            attrs,
            signature,
            has_lost_part,
            inner,
        }
    }

    /// The functions of the `impl` or the `interface` at `node`.
    fn lower_functions(
        &mut self,
        node: &SyntaxNode,
        functions: impl Iterator<Item = ast::FunctionDecl>,
        container: &Container,
    ) -> Vec<Item> {
        let refused: Arc<[Name]> = names_refused_in(node).into();
        functions
            .map(|function| {
                let item = self.lower(&ast::Item::FunctionDecl(function), Some(container.clone()));
                if !refused.is_empty() {
                    self.refused_around
                        .insert(item.key.clone(), Arc::clone(&refused));
                }
                item
            })
            .collect()
    }
}
