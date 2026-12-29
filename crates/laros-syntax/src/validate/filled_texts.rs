//! A brace that lacks its `@` in a [text that Laros fills in](crate::filled_text): "a bare brace is an error, as in
//! text" (Language specification → Markup, rule 5).

use laros_base::{TextRange, TextSize};
use laros_diagnostics::messages::S191;

use super::Errors;
use crate::ast::{self, AstNode};
use crate::filled_text::values_of_check;
use crate::parser::name_in_braces;
use crate::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

/// Checks the texts of `runtimeText`, if that's what the config's setting `entry` is.
pub(super) fn validate_runtime_text(entry: &SyntaxNode, errors: &mut Errors<'_>) {
    let is_setting = entry
        .parent()
        .is_some_and(|it| it.kind() == SyntaxKind::CONFIG_DECL);
    let is_runtime_text = || {
        let key = ast::ConfigEntry::cast(entry.clone())?.config_key()?;
        Some(key.syntax().first_token()?.text() == "runtimeText")
    };
    if is_setting && is_runtime_text() == Some(true) {
        let texts = entry.descendants();
        for text in texts.filter(|it| it.kind() == SyntaxKind::STRING_EXPR) {
            validate_text(&text, errors);
        }
    }
}

/// Checks the `message:` of `attribute`, if that's a built-in check.
pub(super) fn validate_message(attribute: &SyntaxNode, errors: &mut Errors<'_>) {
    let name_of = |name: Option<ast::NameRef>| name?.syntax().first_token();
    let Some(attribute) = ast::Attribute::cast(attribute.clone()) else {
        return;
    };
    let is_check = |name: SyntaxToken| values_of_check(name.text()).is_some();
    if !name_of(attribute.name_ref()).is_some_and(is_check) {
        return;
    }
    let args = attribute.attr_arg_list();
    for arg in args.iter().flat_map(ast::AttrArgList::args) {
        if name_of(arg.name_ref()).is_some_and(|name| name.text() == "message")
            && let Some(ast::Expr::StringExpr(text)) = arg.expr()
        {
            validate_text(text.syntax(), errors);
        }
    }
}

/// Reports each name in braces in the string `text`, and the first of its other braces.
fn validate_text(text: &SyntaxNode, errors: &mut Errors<'_>) {
    let mut is_told = false;
    let tokens = text
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token);
    for token in tokens.filter(|it| it.kind() == SyntaxKind::STRING_TEXT) {
        let text = token.text();
        let mut at = 0;
        while let Some(brace) = text[at..].find(['{', '}']) {
            at += brace;
            let name = name_in_braces(&text[at..]);
            let len = name.map_or(1, |(_, len)| len);
            let start = token.text_range().start() + TextSize::of(&text[..at]);
            let range = TextRange::at(start, TextSize::of(&text[at..at + len]));
            at += len;
            if let Some((name, _)) = name {
                let right = format!("@{{{name}}}");
                errors.push_with_guess(S191::Name { name }, range, vec![(range, &right)]);
            } else if !is_told {
                is_told = true;
                // A `}` is most likely one too many, as in `@{min}}`.
                let is_left_over = token.text()[..at].ends_with('}');
                let changes = is_left_over.then_some((range, "")).into_iter().collect();
                errors.push_with_guess(S191::OneBrace {}, range, changes);
            }
        }
    }
}
