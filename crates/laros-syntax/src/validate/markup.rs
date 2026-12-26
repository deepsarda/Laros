//! Markup's rules that the tree shows and the parser accepts (Language specification → Markup →
//! Attributes, and → @catch; Language specification → Statements → for).

use std::collections::BTreeSet;

use laros_base::TextRange;
use laros_diagnostics::messages::{S065, S126, S127, S128, S129};

use super::Errors;
use crate::ast::{self, AstNode};
use crate::parser::{CATCH_NAMES, is_boundary};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

/// Checks `node`, if it's one of markup's: a tag's attributes (`S129`), an insertion (`S065`), an
/// `@for` (`S126`) and a `@catch` (`S127`, `S128`).
pub(super) fn validate_markup(node: &SyntaxNode, errors: &mut Errors<'_>) {
    if let Some(tag) = ast::StartTag::cast(node.clone()) {
        validate_attributes(&tag, errors);
    } else if let Some(insertion) = ast::InsertionExpr::cast(node.clone()) {
        validate_insertion_value(&insertion, errors);
    } else if let Some(markup_for) = ast::MarkupFor::cast(node.clone()) {
        validate_for_key(&markup_for, errors);
    } else if let Some(catch) = ast::MarkupCatch::cast(node.clone()) {
        validate_catch(&catch, errors);
    }
}

/// A tag has each attribute once: every other one of a name is an error at that name. One that
/// never ends has had its error, and what it holds may be the code below it.
fn validate_attributes(tag: &ast::StartTag, errors: &mut Errors<'_>) {
    let end = tag.syntax().last_child_or_token().map(|end| end.kind());
    if !matches!(end, Some(SyntaxKind::GT | SyntaxKind::SLASH_GT)) {
        return;
    }
    let on_component = tag
        .name_token()
        .is_some_and(|name| name.text().starts_with(|c: char| c.is_ascii_uppercase()));
    let mut seen = BTreeSet::new();
    for attribute in tag.tag_attributes() {
        let Some(name) = attribute.name_token() else {
            continue;
        };
        let same_as = if on_component {
            name.text().to_owned()
        } else {
            html_name(name.text())
        };
        if !seen.insert(same_as) {
            if name.text() == "class" {
                errors.push(S129::Class {}, name.text_range());
            } else {
                errors.push(S129::AnyOther { name: name.text() }, name.text_range());
            }
        }
    }
}

/// `name` as an element tells its attributes apart: whatever the letter case, as HTML does. What
/// follows a `:` is a name its author chose, a class's or an event's, where the case counts.
fn html_name(name: &str) -> String {
    let end = name.find(':').unwrap_or(name.len());
    name[..end].to_ascii_lowercase() + &name[end..]
}

/// An `@{ }` in markup holds a value. One left open, or whose code broke, has had its error. In one that
/// starts with JavaScript's `${`, the sign is told first.
fn validate_insertion_value(insertion: &ast::InsertionExpr, errors: &mut Errors<'_>) {
    let node = insertion.syntax();
    let in_markup = node.parent().is_some_and(|parent| {
        matches!(
            parent.kind(),
            SyntaxKind::CONTENT | SyntaxKind::ATTR_VALUE_HOLE | SyntaxKind::ATTR_VALUE_STR
        )
    });
    if in_markup
        && node.children().next().is_none()
        && token_of(node, SyntaxKind::R_BRACE).is_some()
    {
        let range = node.text_range();
        // An attribute without its value isn't right either.
        let is_attribute = node
            .parent()
            .is_some_and(|parent| parent.kind() == SyntaxKind::ATTR_VALUE_HOLE);
        let without = if is_attribute {
            Vec::new()
        } else {
            vec![(range, "")]
        };
        errors.push_with_guess(S065::ValueInPage {}, range, without);
        if token_of(node, SyntaxKind::AT_BRACE).is_some_and(|sign| sign.text() == "${") {
            errors.repeat_last();
        }
    }
}

/// An `@for` has a `key`. One whose header broke, or that has no block, has had its error, and may
/// have lost the `key` to it.
fn validate_for_key(markup_for: &ast::MarkupFor, errors: &mut Errors<'_>) {
    let node = markup_for.syntax();
    let whole = token_of(node, SyntaxKind::R_PAREN).is_some()
        && has_block(node)
        && node
            .children()
            .all(|child| child.kind() != SyntaxKind::ERROR);
    let Some(keyword) = token_of(node, SyntaxKind::AT_FOR) else {
        return;
    };
    // The error of a `@foreach` has shown a `key`.
    let is_said = keyword.text() == "@foreach";
    let has_list = markup_for.ty().is_some() && markup_for.iterable().is_some();
    if whole && !is_said && has_list && markup_for.for_key().is_none() {
        errors.push(S126 {}, keyword.text_range());
    }
}

/// A `@catch` stands only as the last child of a `<Boundary>`, and names the failure and its
/// context: one error at it before another child, or one over its parentheses when they hold
/// anything but two names. Outside a `<Boundary>` it has had its one error.
fn validate_catch(catch: &ast::MarkupCatch, errors: &mut Errors<'_>) {
    let node = catch.syntax();
    if !is_in_boundary(node) {
        return;
    }
    if is_last_child(node) {
        validate_catch_names(node, errors);
    } else if let Some(keyword) = token_of(node, SyntaxKind::AT_CATCH) {
        errors.push(S128 {}, keyword.text_range());
    }
}

/// Whether the `@catch` at `node` is a child of a `<Boundary>`, as the parser decides it: by the
/// name that was meant, when the tag's is written wrong.
fn is_in_boundary(node: &SyntaxNode) -> bool {
    let tag = node
        .parent()
        .and_then(ast::Content::cast)
        .and_then(|content| content.syntax().parent())
        .and_then(ast::Element::cast)
        .and_then(|element| element.start_tag());
    let name = tag.and_then(|tag| {
        let mut tokens = tag.syntax().descendants_with_tokens();
        tokens.find(|token| token.kind() == SyntaxKind::TAG_NAME)
    });
    name.and_then(SyntaxElement::into_token)
        .is_some_and(|name| is_boundary(name.text()))
}

/// Whether the `@catch` at `node` is the last child of its element. What broke after it is its own
/// error, and no child. After one with no parentheses or no block, which has had its error, it may
/// be what the `@catch` should hold.
fn is_last_child(node: &SyntaxNode) -> bool {
    let mut after = std::iter::successors(
        node.next_sibling_or_token(),
        SyntaxElement::next_sibling_or_token,
    );
    token_of(node, SyntaxKind::L_PAREN).is_none()
        || !has_block(node)
        || after.all(|after| match &after {
            SyntaxElement::Node(child) => child.kind() == SyntaxKind::ERROR,
            SyntaxElement::Token(token) => {
                token.kind().is_trivia() || token.text().trim().is_empty()
            }
        })
}

/// `(err, ctx)`: two names with a `,` between, and nothing else. Without its `)`, or without both
/// parentheses, it has had its error.
fn validate_catch_names(catch: &SyntaxNode, errors: &mut Errors<'_>) {
    let (Some(open), Some(close)) = (
        token_of(catch, SyntaxKind::L_PAREN),
        token_of(catch, SyntaxKind::R_PAREN),
    ) else {
        return;
    };
    let written = open.text_range().cover(close.text_range());
    let inside = TextRange::new(open.text_range().end(), close.text_range().start());
    let parts = catch
        .children_with_tokens()
        .filter(|part| inside.contains_range(part.text_range()) && !part.kind().is_trivia());
    let kinds: Vec<_> = parts
        .map(|part| match part {
            // It has its own error.
            SyntaxElement::Node(name) if is_keyword_as_name(&name) => SyntaxKind::NAME_DEF,
            other => other.kind(),
        })
        .collect();
    if kinds == CATCH_NAMES {
        return;
    }
    errors.push(S127 {}, written);
    let names: Vec<_> = catch
        .children()
        .filter(|part| part.kind() == SyntaxKind::NAME_DEF)
        .map(|name| name.text().to_string())
        .collect();
    let (name, ctx) = match names.as_slice() {
        [] => ("error", "ctx"),
        [name] => (name.as_str(), "ctx"),
        [name, ctx, ..] => (name.as_str(), ctx.as_str()),
    };
    if name != ctx {
        errors.mend_last(written, &format!("({name}, {ctx})"));
    }
}

/// Whether `node` is a keyword of the language written where a name goes (`S095`).
fn is_keyword_as_name(node: &SyntaxNode) -> bool {
    let mut parts = node.children_with_tokens();
    let word = parts.next();
    node.kind() == SyntaxKind::ERROR
        && word.is_some_and(|word| word.kind().is_reserved_keyword())
        && parts.next().is_none()
}

/// Whether the construct at `node` has its block.
fn has_block(node: &SyntaxNode) -> bool {
    node.children().any(|part| part.kind() == SyntaxKind::BLOCK)
}

/// The first token of `kind` directly in `node`.
fn token_of(node: &SyntaxNode, kind: SyntaxKind) -> Option<SyntaxToken> {
    node.children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .find(|token| token.kind() == kind)
}
