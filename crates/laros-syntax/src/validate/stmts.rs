//! Statements' rules that the tree shows and the parser accepts.

use laros_base::TextRange;
use laros_diagnostics::{Arg, Code};

use super::Errors;
use crate::lexer::{range_usize, syntax_anchor};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode, SyntaxToken};

/// The target of `assign`, a statement's or a lambda's body: a name, then its fields and items,
/// `Target = identifier { "." identifier | "[" Expression "]" }` (Language specification →
/// Statements → Grammar). Any other value is an error (`S154`), and so is a `?.` on the way
/// (`S155`): a target can't step through a nullable (Statements → Assignment, rule 6).
///
/// The parser reads any expression before the `=`, so what stands in one still resolves.
pub(super) fn validate_assignment(assign: &SyntaxNode, errors: &mut Errors<'_>) {
    // An assignment in an `@{ }` has its own error (`S031`).
    if assign
        .parent()
        .is_some_and(|parent| parent.kind() == SyntaxKind::INSERTION_EXPR)
    {
        return;
    }
    let Some(target) = assign.children().next() else {
        return;
    };
    if is_broken(&target) {
        return; // the parser reported it
    }
    let Some(whole) = code_range(&target) else {
        return;
    };
    let mut part = target;
    loop {
        match part.kind() {
            SyntaxKind::FIELD_EXPR => {
                let Some(owner) = part.children().next() else {
                    return;
                };
                if tokens(&part).any(|token| token.kind() == SyntaxKind::QUESTION_DOT) {
                    if let Some(owner) = code_range(&owner) {
                        let args = [quote(errors, whole), quote(errors, owner)];
                        errors.push(Code::S155, whole, args);
                    }
                    return;
                }
                part = owner;
            }
            SyntaxKind::INDEX_EXPR => {
                let Some(owner) = part.children().next() else {
                    return;
                };
                part = owner;
            }
            // `...` stands for the code an example leaves out.
            SyntaxKind::PATH_EXPR | SyntaxKind::LITERAL_EXPR
                if tokens(&part).any(|token| {
                    matches!(token.kind(), SyntaxKind::NAME | SyntaxKind::PLACEHOLDER)
                }) =>
            {
                return;
            }
            _ => {
                let args = [quote(errors, whole)];
                errors.push(Code::S154, whole, args);
                return;
            }
        }
    }
}

/// Whether the parser found a mistake in `value` and reported it: it holds an error node, or an
/// operand or a closing bracket is missing.
fn is_broken(value: &SyntaxNode) -> bool {
    value.descendants().any(|node| {
        let last = || tokens(&node).last().map(|token| token.kind());
        match node.kind() {
            SyntaxKind::ERROR => true,
            SyntaxKind::BIN_EXPR => node.children().count() < 2,
            SyntaxKind::PREFIX_EXPR => node.children().next().is_none(),
            SyntaxKind::ARG_LIST | SyntaxKind::PAREN_EXPR => last() != Some(SyntaxKind::R_PAREN),
            SyntaxKind::LIST_EXPR | SyntaxKind::INDEX_EXPR => last() != Some(SyntaxKind::R_BRACKET),
            _ => false,
        }
    })
}

/// The tokens directly in `node`, blanks and comments left out.
fn tokens(node: &SyntaxNode) -> impl Iterator<Item = SyntaxToken> + use<> {
    node.children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter(|token| !token.kind().is_trivia())
}

/// The code of `node`, without the blanks and comments at its ends.
fn code_range(node: &SyntaxNode) -> Option<TextRange> {
    let mut tokens = node
        .descendants_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter(|token| !token.kind().is_trivia())
        .map(|token| token.text_range());
    let first = tokens.next()?;
    let last = tokens.last().unwrap_or(first);
    Some(range_usize(
        usize::from(first.start()),
        usize::from(last.end()),
    ))
}

fn quote(errors: &Errors<'_>, range: TextRange) -> Arg {
    Arg::Quote(syntax_anchor(errors.file, range))
}
