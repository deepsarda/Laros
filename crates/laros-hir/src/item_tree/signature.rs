//! Position-free signature, attribute, and `env` declaration extraction for [`ItemTree`].

use laros_base::Name;
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode};

use super::model::{EnvDeclSummary, ImplKey, ItemKind, Shared, SignatureText};
use super::{canonical_tokens, extract_plain_string_text, first_identifier_text, is_type_node};

pub(super) fn extract_shared(node: &SyntaxNode) -> Shared {
    for tok in node
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        if tok.kind() == SyntaxKind::KW_EXPORT {
            return Shared::Export;
        }
        if tok.kind() == SyntaxKind::KW_EXPOSE {
            return Shared::Expose;
        }
    }
    Shared::None
}

pub(super) fn extract_attr_names(node: &SyntaxNode) -> Vec<Name> {
    node.children()
        .filter(|c| c.kind() == SyntaxKind::ATTRIBUTE)
        .filter_map(|attr| {
            let name_ref = attr.children().find(|c| c.kind() == SyntaxKind::NAME_REF)?;
            let text = first_identifier_text(&name_ref);
            if text.is_empty() {
                None
            } else {
                Some(Name::from(text))
            }
        })
        .collect()
}

pub(super) fn extract_decl_name(node: &SyntaxNode, kind: ItemKind) -> Name {
    match kind {
        ItemKind::Config => Name::new("config"),
        ItemKind::Tokens => Name::new("tokens"),
        ItemKind::Session => {
            // `session SessionData` names its type in the first Type child.
            let ty_name = node
                .children()
                .find(|c| is_type_node(c.kind()))
                .map(|t| canonical_tokens(&t))
                .unwrap_or_else(|| String::from("<session>"));
            Name::from(ty_name)
        }
        ItemKind::Impl => {
            let impl_key = extract_impl_key(node);
            match impl_key.interface_name {
                Some(iface) => Name::from(format!("{iface} for {}", impl_key.target_type)),
                None => impl_key.target_type,
            }
        }
        ItemKind::Test => {
            let title = node
                .children()
                .find(|c| c.kind() == SyntaxKind::STRING_EXPR)
                .map(|s| extract_plain_string_text(&s))
                .unwrap_or_else(|| String::from("<test>"));
            Name::from(title)
        }
        _ => {
            if let Some(name_def) = node.children().find(|c| c.kind() == SyntaxKind::NAME_DEF) {
                let text = first_identifier_text(&name_def);
                if !text.is_empty() {
                    return Name::from(text);
                }
            }
            Name::new("<missing>")
        }
    }
}

pub(super) fn extract_impl_key(node: &SyntaxNode) -> ImplKey {
    let types: Vec<Name> = node
        .children()
        .filter(|c| is_type_node(c.kind()))
        .map(|t| Name::from(canonical_tokens(&t)))
        .collect();
    if types.len() >= 2 {
        ImplKey {
            interface_name: Some(types[0].clone()),
            target_type: types[1].clone(),
        }
    } else if let Some(first) = types.into_iter().next() {
        ImplKey {
            interface_name: None,
            target_type: first,
        }
    } else {
        ImplKey {
            interface_name: None,
            target_type: Name::new("<missing>"),
        }
    }
}

pub(super) fn extract_signature(node: &SyntaxNode, kind: ItemKind) -> SignatureText {
    let mut parts: Vec<String> = Vec::new();
    let mut is_void_return = false;
    let mut param_names: Vec<Name> = Vec::new();
    let mut field_names: Vec<Name> = Vec::new();
    let mut env_decls: Vec<EnvDeclSummary> = Vec::new();

    // Check void return on functions.
    if kind == ItemKind::Function
        && let Some(ret_ty) = node.children().find(|c| is_type_node(c.kind()))
        && canonical_tokens(&ret_ty) == "void"
    {
        is_void_return = true;
    }

    // Collect parameter names (for callable/component/page/layout/tag items).
    if let Some(param_list) = node.children().find(|c| c.kind() == SyntaxKind::PARAM_LIST) {
        for p in param_list
            .children()
            .filter(|c| c.kind() == SyntaxKind::PARAM)
        {
            if let Some(nd) = p.children().find(|c| c.kind() == SyntaxKind::NAME_DEF) {
                let text = first_identifier_text(&nd);
                if !text.is_empty() {
                    param_names.push(Name::from(text));
                }
            }
        }
    }

    // Collect field names (for records and collections).
    if matches!(kind, ItemKind::Record | ItemKind::Collection) {
        for f in node
            .children()
            .filter(|c| c.kind() == SyntaxKind::FIELD_DECL)
        {
            if let Some(nd) = f.children().find(|c| c.kind() == SyntaxKind::NAME_DEF) {
                let text = first_identifier_text(&nd);
                if !text.is_empty() {
                    field_names.push(Name::from(text));
                }
            }
        }
    }

    // Collect `env` declarations inside `config { ... }`.
    if kind == ItemKind::Config {
        collect_env_decls(node, &mut env_decls);
    }

    // Build canonical position-free signature string excluding bodies, attribute arg expressions,
    // default initializers, and constant initializers so editing code inside a body/default
    // backdates `file_items` cleanly!
    match kind {
        ItemKind::Constant => {
            // `T name = <body expr>`: keep only the written type and name.
            for child in node.children() {
                if is_type_node(child.kind()) || child.kind() == SyntaxKind::NAME_DEF {
                    parts.push(canonical_tokens(&child));
                }
            }
        }
        ItemKind::Config | ItemKind::Test | ItemKind::Setup => {
            // Config/test/setup code lives in `body(item)`; `ItemTree` only tracks env summaries for config.
            for env in &env_decls {
                parts.push(format!(
                    "env:{}:{}:{}",
                    if env.is_public { "pub" } else { "priv" },
                    env.name,
                    env.has_default
                ));
            }
        }
        ItemKind::Record | ItemKind::Collection => {
            for child in node.children() {
                match child.kind() {
                    SyntaxKind::ATTRIBUTE => {}
                    SyntaxKind::FIELD_DECL => {
                        // Keep field attribute names, type, and field name (not default expr or attr args).
                        let f_attrs = extract_attr_names(&child);
                        for a in f_attrs {
                            parts.push(format!("@{a}"));
                        }
                        for fc in child.children() {
                            if is_type_node(fc.kind()) || fc.kind() == SyntaxKind::NAME_DEF {
                                parts.push(canonical_tokens(&fc));
                            }
                        }
                        if child
                            .children_with_tokens()
                            .filter_map(SyntaxElement::into_token)
                            .any(|t| t.kind() == SyntaxKind::EQ)
                        {
                            parts.push(String::from("= _"));
                        }
                        parts.push(String::from(";"));
                    }
                    _ => {
                        parts.push(canonical_tokens(&child));
                    }
                }
            }
        }
        _ => {
            // Functions, components, pages, layouts, stores, unions, newtypes, interfaces, impls, tags, sessions, cookies, metrics, tokens, themes:
            // Skip `BLOCK` (body), `ATTRIBUTE` (names already recorded in `attrs`, args in `signature_body`),
            // and inside `PARAM` skip default `Expr` (lives in `signature_body`).
            for child in node.children() {
                match child.kind() {
                    SyntaxKind::BLOCK | SyntaxKind::ATTRIBUTE | SyntaxKind::FUNCTION_DECL => {}
                    SyntaxKind::PARAM_LIST => {
                        parts.push(String::from("("));
                        for p in child.children().filter(|c| c.kind() == SyntaxKind::PARAM) {
                            for a in extract_attr_names(&p) {
                                parts.push(format!("@{a}"));
                            }
                            for pc in p.children() {
                                if is_type_node(pc.kind())
                                    || matches!(
                                        pc.kind(),
                                        SyntaxKind::NAME_DEF | SyntaxKind::PARAM_LIST
                                    )
                                {
                                    parts.push(canonical_tokens(&pc));
                                }
                            }
                            if p.children_with_tokens()
                                .filter_map(SyntaxElement::into_token)
                                .any(|t| t.kind() == SyntaxKind::EQ)
                            {
                                parts.push(String::from("= _"));
                            }
                            parts.push(String::from(","));
                        }
                        parts.push(String::from(")"));
                    }
                    _ => {
                        parts.push(canonical_tokens(&child));
                    }
                }
            }
        }
    }

    SignatureText {
        canonical: parts.join(" "),
        is_void_return,
        param_names,
        field_names,
        env_decls,
    }
}

fn collect_env_decls(node: &SyntaxNode, out: &mut Vec<EnvDeclSummary>) {
    for child in node.children() {
        match child.kind() {
            SyntaxKind::ENV_BLOCK => {
                for env_decl in child
                    .children()
                    .filter(|c| c.kind() == SyntaxKind::ENV_DECL)
                {
                    let is_public = env_decl
                        .children_with_tokens()
                        .filter_map(SyntaxElement::into_token)
                        .any(|t| t.kind() == SyntaxKind::NAME && t.text() == "public");
                    let name = env_decl
                        .children()
                        .find(|c| c.kind() == SyntaxKind::NAME_DEF)
                        .map(|n| Name::from(first_identifier_text(&n)))
                        .unwrap_or_else(|| Name::new("<missing>"));
                    let has_default = env_decl
                        .children_with_tokens()
                        .filter_map(SyntaxElement::into_token)
                        .any(|t| t.kind() == SyntaxKind::EQ);
                    let attrs = extract_attr_names(&env_decl);
                    out.push(EnvDeclSummary {
                        name,
                        is_public,
                        has_default,
                        attrs,
                    });
                }
            }
            SyntaxKind::CONFIG_ENTRY => collect_env_decls(&child, out),
            _ => {}
        }
    }
}
