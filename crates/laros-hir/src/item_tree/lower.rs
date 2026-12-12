//! CST-to-[`ItemTree`] lowering for top-level declarations and imports.

use std::collections::BTreeMap;

use laros_base::{FilePath, Name};
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxNodePtr};

use super::model::{
    ImplKey, Import, ImportKind, ImportSource, ImportSpec, Item, ItemKey, ItemKind, ItemSourceMap,
    ItemTree, Shared, SignatureText,
};
use super::signature::{
    extract_attr_names, extract_decl_name, extract_impl_key, extract_shared, extract_signature,
};
use super::{extract_plain_string_text, first_identifier_text};

/// Lowers a parsed `SOURCE_FILE` CST into a position-free [`ItemTree`] and its [`ItemSourceMap`].
#[must_use]
pub fn lower_item_tree(file: &FilePath, root: &SyntaxNode) -> (ItemTree, ItemSourceMap) {
    let mut imports = Vec::new();
    let mut items = Vec::new();
    let mut setup_count = 0u32;

    let mut item_ptrs: BTreeMap<ItemKey, SyntaxNodePtr> = BTreeMap::new();
    let mut import_sources: Vec<ImportSource> = Vec::new();
    let mut seen_counts: BTreeMap<(ItemKind, Name, Option<ImplKey>), u32> = BTreeMap::new();

    // Walk direct children (and descend transparently through top-level ERROR nodes).
    let mut stack: Vec<SyntaxNode> = root.children().collect();
    stack.reverse();

    while let Some(node) = stack.pop() {
        match node.kind() {
            SyntaxKind::ERROR => {
                let mut inner_children: Vec<SyntaxNode> = node.children().collect();
                inner_children.reverse();
                stack.extend(inner_children);
            }
            SyntaxKind::IMPORT_DECL => {
                let (import, src) = lower_import(&node);
                imports.push(import);
                import_sources.push(src);
            }
            SyntaxKind::SETUP_STMT => {
                let name = Name::from(format!("<setup#{setup_count}>"));
                let key = ItemKey {
                    file: file.clone(),
                    kind: ItemKind::Setup,
                    name: name.clone(),
                    nth: 0,
                    container: None,
                };
                item_ptrs.insert(key.clone(), SyntaxNodePtr::new(&node));
                items.push(Item {
                    key,
                    kind: ItemKind::Setup,
                    name,
                    shared: Shared::None,
                    attrs: Vec::new(),
                    signature: SignatureText {
                        canonical: String::new(),
                        is_void_return: false,
                        param_names: Vec::new(),
                        field_names: Vec::new(),
                        env_decls: Vec::new(),
                    },
                    inner: Vec::new(),
                });
                setup_count += 1;
            }
            other => {
                if let Some(kind) = syntax_kind_to_item_kind(other) {
                    let item =
                        lower_decl_item(file, &node, kind, None, &mut seen_counts, &mut item_ptrs);
                    items.push(item);
                }
            }
        }
    }

    (
        ItemTree {
            imports,
            items,
            setup_count,
        },
        ItemSourceMap {
            item_ptrs,
            import_sources,
        },
    )
}

fn syntax_kind_to_item_kind(kind: SyntaxKind) -> Option<ItemKind> {
    match kind {
        SyntaxKind::FUNCTION_DECL => Some(ItemKind::Function),
        SyntaxKind::COMPONENT_DECL => Some(ItemKind::Component),
        SyntaxKind::PAGE_DECL => Some(ItemKind::Page),
        SyntaxKind::LAYOUT_DECL => Some(ItemKind::Layout),
        SyntaxKind::STORE_DECL => Some(ItemKind::Store),
        SyntaxKind::RECORD_DECL => Some(ItemKind::Record),
        SyntaxKind::UNION_DECL => Some(ItemKind::Union),
        SyntaxKind::NEWTYPE_DECL => Some(ItemKind::Newtype),
        SyntaxKind::INTERFACE_DECL => Some(ItemKind::Interface),
        SyntaxKind::IMPL_DECL => Some(ItemKind::Impl),
        SyntaxKind::COLLECTION_DECL => Some(ItemKind::Collection),
        SyntaxKind::TAG_DECL => Some(ItemKind::Tag),
        SyntaxKind::SESSION_DECL => Some(ItemKind::Session),
        SyntaxKind::COOKIE_DECL => Some(ItemKind::Cookie),
        SyntaxKind::METRIC_DECL => Some(ItemKind::Metric),
        SyntaxKind::CONFIG_DECL => Some(ItemKind::Config),
        SyntaxKind::TOKENS_DECL => Some(ItemKind::Tokens),
        SyntaxKind::THEME_DECL => Some(ItemKind::Theme),
        SyntaxKind::TEST_DECL => Some(ItemKind::Test),
        SyntaxKind::CONST_DECL => Some(ItemKind::Constant),
        _ => None,
    }
}

fn lower_import(node: &SyntaxNode) -> (Import, ImportSource) {
    let decl_ptr = SyntaxNodePtr::new(node);
    let path_node = node
        .children()
        .find(|c| c.kind() == SyntaxKind::STRING_EXPR);
    let path_range = path_node.as_ref().map(SyntaxNode::text_range);
    let path = path_node
        .as_ref()
        .map(extract_plain_string_text)
        .unwrap_or_default();

    let mut spec_ptrs = Vec::new();
    let kind = if let Some(list) = node
        .children()
        .find(|c| c.kind() == SyntaxKind::IMPORT_LIST)
    {
        let mut specs = Vec::new();
        for spec_node in list
            .children()
            .filter(|c| c.kind() == SyntaxKind::IMPORT_SPEC)
        {
            spec_ptrs.push(SyntaxNodePtr::new(&spec_node));
            specs.push(lower_import_spec(&spec_node));
        }
        ImportKind::Named(specs)
    } else if let Some(spec_node) = node
        .children()
        .find(|c| c.kind() == SyntaxKind::IMPORT_SPEC)
    {
        spec_ptrs.push(SyntaxNodePtr::new(&spec_node));
        let has_star = node
            .children_with_tokens()
            .filter_map(SyntaxElement::into_token)
            .any(|t| t.kind() == SyntaxKind::STAR);
        let spec = lower_import_spec(&spec_node);
        if has_star {
            ImportKind::Namespace(spec.local)
        } else {
            ImportKind::Default(spec.local)
        }
    } else {
        ImportKind::SideEffect
    };

    (
        Import { kind, path },
        ImportSource {
            decl_ptr,
            path_range,
            spec_ptrs,
        },
    )
}

fn lower_import_spec(spec_node: &SyntaxNode) -> ImportSpec {
    let str_node = spec_node
        .children()
        .find(|c| c.kind() == SyntaxKind::STRING_EXPR);
    let name_defs: Vec<Name> = spec_node
        .children()
        .filter(|c| c.kind() == SyntaxKind::NAME_DEF)
        .map(|n| Name::from(first_identifier_text(&n)))
        .collect();

    if let Some(s) = str_node {
        let imported = Name::from(extract_plain_string_text(&s));
        let (local, has_alias) = match name_defs.first() {
            Some(alias) => (alias.clone(), true),
            None => (imported.clone(), false),
        };
        ImportSpec {
            imported,
            local,
            is_string_name: true,
            has_alias,
        }
    } else {
        let imported = name_defs
            .first()
            .cloned()
            .unwrap_or_else(|| Name::new("<missing>"));
        let (local, has_alias) = match name_defs.get(1) {
            Some(alias) => (alias.clone(), true),
            None => (imported.clone(), false),
        };
        ImportSpec {
            imported,
            local,
            is_string_name: false,
            has_alias,
        }
    }
}

fn lower_decl_item(
    file: &FilePath,
    node: &SyntaxNode,
    kind: ItemKind,
    container: Option<ImplKey>,
    seen_counts: &mut BTreeMap<(ItemKind, Name, Option<ImplKey>), u32>,
    item_ptrs: &mut BTreeMap<ItemKey, SyntaxNodePtr>,
) -> Item {
    let shared = extract_shared(node);
    let attrs = extract_attr_names(node);
    let name = extract_decl_name(node, kind);

    let count_key = (kind, name.clone(), container.clone());
    let nth = *seen_counts.get(&count_key).unwrap_or(&0);
    seen_counts.insert(count_key, nth + 1);

    let key = ItemKey {
        file: file.clone(),
        kind,
        name: name.clone(),
        nth,
        container,
    };
    item_ptrs.insert(key.clone(), SyntaxNodePtr::new(node));

    let signature = extract_signature(node, kind);

    let mut inner = Vec::new();
    if kind == ItemKind::Impl {
        let impl_key = extract_impl_key(node);
        for fn_node in node
            .children()
            .filter(|c| c.kind() == SyntaxKind::FUNCTION_DECL)
        {
            inner.push(lower_decl_item(
                file,
                &fn_node,
                ItemKind::Function,
                Some(impl_key.clone()),
                seen_counts,
                item_ptrs,
            ));
        }
    } else if kind == ItemKind::Interface {
        let iface_container = ImplKey {
            target_type: name.clone(),
            interface_name: Some(name.clone()),
        };
        for fn_node in node
            .children()
            .filter(|c| c.kind() == SyntaxKind::FUNCTION_DECL)
        {
            inner.push(lower_decl_item(
                file,
                &fn_node,
                ItemKind::Function,
                Some(iface_container.clone()),
                seen_counts,
                item_ptrs,
            ));
        }
    }

    Item {
        key,
        kind,
        name,
        shared,
        attrs,
        signature,
        inner,
    }
}
