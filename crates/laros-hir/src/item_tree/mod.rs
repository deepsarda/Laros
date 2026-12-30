//! Position-free `ItemTree`, separate `ItemSourceMap`, and `docs` extraction
//! (Compiler → 10. The front end → Name resolution → A file's items, exports and kind).

mod config;
mod decl;
mod docs;
mod lost_parts;
mod lower;
mod model;
mod param_places;
mod parts;
mod signature;
mod source_map;

use laros_base::Name;
use laros_syntax::{SyntaxElement, SyntaxKind, SyntaxNode, ast::AstNode};

use crate::literal::with_line_feeds;

pub(crate) use config::{ConfigPart, config_parts, env_decls};
use decl::sharing_word;
pub use docs::docs_for_item;
pub use lost_parts::mark_lost_parts;
pub use lower::lower_item_tree;
pub use model::{
    Container, ImplKey, Import, ImportKind, ImportSpec, Item, ItemKey, ItemKind, ItemName,
    ItemTree, Shared,
};
pub(crate) use param_places::{ParamPlace, param_places};
pub use parts::PartRanges;
pub use signature::{
    CallableSig, CollectionSig, ConfigItem, EnvEntry, Field, FunctionSig, Member, Param, RecordSig,
    Setting, SettingKey, Signature, TokenEntry, TokenGroup, UnionSig,
};
pub(crate) use signature::{constraints, has_token, setting_key, standard_error_written_bare};
pub use source_map::{ImportSource, ItemSourceMap, SpecSource};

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

/// The names the error node `error` holds of its own: what the declarations in it would have
/// declared, where the node stands, had the grammar a place for them. `Color` in
/// `enum Color { … }`, or `R` in a `record R { … }` inside a function.
pub(crate) fn refused_names(error: &SyntaxNode) -> impl Iterator<Item = Name> {
    error
        .children()
        .filter(|child| child.kind() == SyntaxKind::NAME_DEF)
        .filter_map(|name| decl::spelled(&name))
}

/// Whether the error node `error` holds nothing but `,`s too many, as in `save(1,, 2)`. Nothing was lost
/// there, so it takes up no place among the parts of its list. It asks for the text, because a `,` in a tag,
/// as in `<Row a="1", b="2" />`, is no token of its own kind.
pub(crate) fn is_extra_comma(error: &SyntaxNode) -> bool {
    error.children_with_tokens().all(|part| {
        part.as_token()
            .is_some_and(|it| it.kind().is_trivia() || it.text().bytes().all(|byte| byte == b','))
    })
}

pub(crate) fn extract_plain_string_text(node: &SyntaxNode) -> String {
    node.descendants()
        .find_map(laros_syntax::ast::StringExpr::cast)
        .map(|string| string.value().plain_text())
        .unwrap_or_default()
}

/// The tokens of `node` with a space between each two: a type, or a design token's string, however
/// its lines are laid out.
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
        out.push_str(&with_line_feeds(tok.text()));
    }
    out
}
