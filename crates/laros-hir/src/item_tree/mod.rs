//! Position-free `ItemTree`, separate `ItemSourceMap`, and `docs` extraction
//! (`docs/design.md:28645-28675, 28961, 28967`).

#![allow(clippy::wildcard_enum_match_arm)]

mod docs;
mod lower;
mod model;
mod signature;

use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, ast::AstNode};

pub use docs::docs_for_item;
pub use lower::lower_item_tree;
pub use model::{
    EnvDeclSummary, ImplKey, Import, ImportKind, ImportSource, ImportSpec, Item, ItemKey, ItemKind,
    ItemSourceMap, ItemTree, Shared, SignatureText,
};

pub(crate) fn is_type_node(kind: SyntaxKind) -> bool {
    laros_syntax::ast::Type::can_cast(kind)
}

pub(crate) fn first_identifier_text(node: &SyntaxNode) -> String {
    for tok in node
        .descendants_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        if !tok.kind().is_trivia() {
            return tok.text().to_owned();
        }
    }
    String::new()
}

pub(crate) fn extract_plain_string_text(node: &SyntaxNode) -> String {
    let mut out = String::new();
    for tok in node
        .descendants_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        match tok.kind() {
            SyntaxKind::STRING_TEXT => out.push_str(tok.text()),
            SyntaxKind::STRING_ESCAPE => out.push_str(&crate::literal::decode_escape(tok.text())),
            SyntaxKind::BAD_STRING => {
                let text = tok.text();
                let inner = text
                    .strip_prefix('\'')
                    .and_then(|s| s.strip_suffix('\''))
                    .or_else(|| text.strip_prefix('`').and_then(|s| s.strip_suffix('`')))
                    .unwrap_or(text);
                out.push_str(inner);
            }
            _ => {}
        }
    }
    out
}

pub(crate) fn canonical_tokens(node: &SyntaxNode) -> String {
    let mut out = String::new();
    for tok in node
        .descendants_with_tokens()
        .filter_map(SyntaxElement::into_token)
    {
        if tok.kind().is_trivia() {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(tok.text());
    }
    out
}
