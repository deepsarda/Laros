//! What the item tree reads from a declaration's head: `export` or `expose`, its attributes'
//! names, and the name its key holds.

use laros_base::Name;
use laros_syntax::ast::{self, AstNode};
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

use super::model::{ImplKey, ItemName, Shared};
use super::{canonical_tokens, extract_plain_string_text, first_identifier_text};

/// Whether the declaration `node` is written `export` or `expose`.
pub(super) fn extract_shared(node: &SyntaxNode) -> Shared {
    match sharing_word(node) {
        Some(word) if word.kind() == SyntaxKind::KW_EXPORT => Shared::Export,
        Some(_) => Shared::Expose,
        None => Shared::None,
    }
}

/// The `export` or the `expose` of the declaration `node`. The grammar names these keywords
/// without a typed accessor, so the declaration's own tokens are read.
///
/// Another language's `export` may stand before several names, as in `export number a = 1, b = 2`.
/// That's an error node around a declaration of each, with the word before them all.
pub(super) fn sharing_word(node: &SyntaxNode) -> Option<SyntaxToken> {
    sharing_word_of(node.children_with_tokens()).or_else(|| {
        let around = node.parent().filter(|it| it.kind() == SyntaxKind::ERROR)?;
        let elements = around.children_with_tokens();
        sharing_word_of(elements.take_while(|it| !ast::Item::can_cast(it.kind())))
    })
}

/// The first `export` or `expose` among `elements`.
fn sharing_word_of(elements: impl Iterator<Item = SyntaxElement>) -> Option<SyntaxToken> {
    elements
        .filter_map(SyntaxElement::into_token)
        .find(|token| matches!(token.kind(), SyntaxKind::KW_EXPORT | SyntaxKind::KW_EXPOSE))
}

/// The names of `attrs`, in written order; one whose name recovery lost is [`Name::missing`].
/// Their arguments are code, in the signature body.
pub(super) fn attr_names(attrs: impl Iterator<Item = ast::Attribute>) -> Vec<Name> {
    let name = |attr: ast::Attribute| spelled(attr.name_ref()?.syntax());
    attrs
        .map(|attr| name(attr).unwrap_or_else(Name::missing))
        .collect()
}

/// The name `node` (a name definition or reference) spells, or `None` when recovery left it
/// empty.
pub(super) fn spelled(node: &SyntaxNode) -> Option<Name> {
    let text = first_identifier_text(node);
    (!text.is_empty()).then(|| Name::from(text))
}

/// The name `item`'s key holds: the sole config or tokens, a session's type, an impl's
/// interface and target, a test's title, or the name it declares.
pub(super) fn extract_decl_name(item: &ast::Item) -> ItemName {
    let declared = match item {
        ast::Item::ConfigDecl(_) | ast::Item::TokensDecl(_) => return ItemName::Sole,
        ast::Item::SessionDecl(decl) => {
            return decl.ty().map_or(ItemName::Missing, |ty| {
                ItemName::Session(canonical_tokens(ty.syntax()).into())
            });
        }
        ast::Item::ImplDecl(decl) => return ItemName::Impl(extract_impl_key(decl)),
        ast::Item::TestDecl(decl) => {
            return decl.string_expr().map_or(ItemName::Missing, |title| {
                ItemName::Test(extract_plain_string_text(title.syntax()).into())
            });
        }
        ast::Item::SetupStmt(_) => return ItemName::Missing,
        ast::Item::FunctionDecl(decl) => decl.name_def(),
        ast::Item::ComponentDecl(decl) => decl.name_def(),
        ast::Item::PageDecl(decl) => decl.name_def(),
        ast::Item::LayoutDecl(decl) => decl.name_def(),
        ast::Item::StoreDecl(decl) => decl.name_def(),
        ast::Item::RecordDecl(decl) => decl.name_def(),
        ast::Item::UnionDecl(decl) => decl.name_def(),
        ast::Item::NewtypeDecl(decl) => decl.name_def(),
        ast::Item::InterfaceDecl(decl) => decl.name_def(),
        ast::Item::CollectionDecl(decl) => decl.name_def(),
        ast::Item::TagDecl(decl) => decl.name_def(),
        ast::Item::CookieDecl(decl) => decl.name_def(),
        ast::Item::MetricDecl(decl) => decl.name_def(),
        ast::Item::ThemeDecl(decl) => decl.name_def(),
        ast::Item::ValueDecl(decl) => decl.name_def(),
    };
    declared
        .and_then(|name| spelled(name.syntax()))
        .map_or(ItemName::Missing, ItemName::Ident)
}

/// The key name of an `impl`: its interface, if it names one, and its target type.
pub(super) fn extract_impl_key(decl: &ast::ImplDecl) -> ImplKey {
    let type_name = |ty: Option<ast::Type>| ty.map(|ty| Name::from(canonical_tokens(ty.syntax())));
    ImplKey {
        interface_name: type_name(decl.interface()),
        target_type: type_name(decl.target()).unwrap_or_else(Name::missing),
    }
}
