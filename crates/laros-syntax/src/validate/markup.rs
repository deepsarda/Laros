//! Markup's rules that the tree shows and the parser accepts (Language specification → Markup →
//! Attributes, and → @catch; Language specification → Statements → for).

use std::collections::BTreeSet;

use laros_base::TextRange;
use laros_diagnostics::messages::{S020, S065, S126, S127, S128, S129};

use super::Errors;
use crate::ast::support::token_of;
use crate::ast::{self, AstNode};
use crate::name_case::starts_uppercase;
use crate::parser::{CATCH_NAMES, is_boundary};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

/// Checks `node`, if it's one of markup's: a tag's attributes (`S020`, `S129`), an insertion (`S065`), a
/// `for` that shows markup (`S126`) and a `@catch` (`S127`, `S128`).
pub(super) fn validate_markup(node: &SyntaxNode, errors: &mut Errors<'_>) {
    if let Some(tag) = ast::StartTag::cast(node.clone()) {
        validate_attributes(&tag, errors);
    } else if let Some(insertion) = ast::InsertionExpr::cast(node.clone()) {
        validate_insertion_value(&insertion, errors);
    } else if let Some(it) = ast::MarkupFor::cast(node.clone()) {
        if it.ty().is_some() && it.iterable().is_some() && it.for_key().is_none() {
            report_missing_key(node, SyntaxKind::AT_FOR, errors);
        }
    } else if let Some(it) = ast::ForStmt::cast(node.clone()) {
        let lacks_key = it.ty().is_some() && it.iterable().is_some() && it.for_key().is_none();
        if lacks_key && shows_markup(node) {
            report_missing_key(node, SyntaxKind::KW_FOR, errors);
        }
    } else if let Some(catch) = ast::MarkupCatch::cast(node.clone()) {
        validate_catch(&catch, errors);
    }
}

/// A tag has each attribute once: every other one of a name is an error at that name. So is one that has only a
/// prefix, like `on:`, where its name is missing. A tag that never ends has had its error, and what it holds may be
/// the code below it.
fn validate_attributes(tag: &ast::StartTag, errors: &mut Errors<'_>) {
    let end = tag.syntax().last_child_or_token().map(|end| end.kind());
    if !matches!(end, Some(SyntaxKind::GT | SyntaxKind::SLASH_GT)) {
        return;
    }
    let on_component = tag
        .name_token()
        .is_some_and(|name| starts_uppercase(name.text()));
    let mut seen = BTreeSet::new();
    for attribute in tag.tag_attributes() {
        let Some(name) = attribute.name_token() else {
            continue;
        };
        if let Some(example) = ast::AttrPrefix::example_for(name.text()) {
            let kind = name.text();
            let behind = TextRange::empty(name.text_range().end());
            errors.push(S020::Name { kind, example }, behind);
            continue;
        }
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
        let is_text = node.parent().map(|it| it.kind()) != Some(SyntaxKind::ATTR_VALUE_HOLE);
        let without = is_text.then_some((range, ""));
        errors.push_with_guess(S065::ValueInPage {}, range, without.into_iter().collect());
        if token_of(node, SyntaxKind::AT_BRACE).is_some_and(|sign| sign.text() == "${") {
            errors.repeat_last();
        }
    }
}

/// Whether the statement `node` stands directly in a block that produces markup: "Where a block sits decides it,
/// never what it holds" (Language specification → Markup → Markup statements).
fn shows_markup(node: &SyntaxNode) -> bool {
    let mut around = node.ancestors().skip(1).map(|node| node.kind());
    let shows = around.find(|kind| {
        !matches!(
            kind,
            SyntaxKind::BLOCK
                | SyntaxKind::EXPR_STMT
                | SyntaxKind::IF_STMT
                | SyntaxKind::ELSE_BRANCH
                | SyntaxKind::FOR_STMT
                | SyntaxKind::MATCH_EXPR
                | SyntaxKind::MATCH_ARM
        )
    });
    matches!(
        shows,
        Some(
            SyntaxKind::COMPONENT_DECL
                | SyntaxKind::PAGE_DECL
                | SyntaxKind::LAYOUT_DECL
                | SyntaxKind::MARKUP_IF
                | SyntaxKind::MARKUP_FOR
                | SyntaxKind::MARKUP_MATCH
                | SyntaxKind::MARKUP_CATCH
        )
    )
}

/// Reports the `for` at `node`, which shows markup, starts with a `word` and has no `key`. One whose header broke, or
/// that has no block, has had its error, and may have lost the `key` to it.
fn report_missing_key(node: &SyntaxNode, word: SyntaxKind, errors: &mut Errors<'_>) {
    let is_whole = token_of(node, SyntaxKind::R_PAREN).is_some()
        && has_block(node)
        && node
            .children()
            .all(|child| child.kind() != SyntaxKind::ERROR);
    // The error of a `@foreach` has shown a `key`.
    let keyword = token_of(node, word).filter(|word| !word.text().ends_with("foreach"));
    if is_whole && let Some(keyword) = keyword {
        let word = keyword.text();
        errors.push(S126 { word }, keyword.text_range());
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
    let kinds: Vec<_> = parts.map(|part| part.kind()).collect();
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

/// Whether the construct at `node` has its block.
fn has_block(node: &SyntaxNode) -> bool {
    node.children().any(|part| part.kind() == SyntaxKind::BLOCK)
}
