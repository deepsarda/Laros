//! Declarations' rules that the tree shows and the parser accepts.

use laros_base::TextRange;
use laros_diagnostics::{Arg, messages::S113};

use super::Errors;
use crate::lexer::{range_usize, syntax_anchor};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

/// A record literal names its record alone (Language specification → Types → Generics, rule 5):
/// in `Page<Todo> { … }` the type arguments are an error (`S113`).
pub(super) fn validate_record_literal(record: &SyntaxNode, errors: &mut Errors<'_>) {
    let Some(ty) = record
        .children()
        .find(|child| child.kind() == SyntaxKind::NAME_TYPE)
    else {
        return;
    };
    let Some(args) = ty
        .children()
        .find(|child| child.kind() == SyntaxKind::TYPE_ARG_LIST)
    else {
        return;
    };
    if !is_whole(&args) {
        return; // the parser reported it
    }
    let (Some(name), Some(args)) = (text_before(&ty, &args), code_range(&args)) else {
        return;
    };
    let [written, name] = [args, name].map(|range| Arg::Quote(syntax_anchor(errors.file, range)));
    errors.push(
        S113 {
            types: written,
            name,
        },
        args,
    );
}

/// Whether the list of type arguments `args` holds a type, and its `>` closes it.
fn is_whole(args: &SyntaxNode) -> bool {
    let closed = args
        .children_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .any(|token| token.kind() == SyntaxKind::GT);
    closed && args.children().next().is_some()
}

/// The code of `node`, without the blanks and comments at its ends.
fn code_range(node: &SyntaxNode) -> Option<TextRange> {
    range_of(node, |_| true)
}

/// The code of `node` before its child `end`.
fn text_before(node: &SyntaxNode, end: &SyntaxNode) -> Option<TextRange> {
    let end = end.text_range().start();
    range_of(node, |token| token.end() <= end)
}

/// The range from the first to the last token of `node` that isn't trivia and that `takes`.
fn range_of(node: &SyntaxNode, takes: impl Fn(TextRange) -> bool) -> Option<TextRange> {
    let mut tokens = node
        .descendants_with_tokens()
        .filter_map(SyntaxElement::into_token)
        .filter(|token| !token.kind().is_trivia())
        .map(|token| token.text_range())
        .take_while(|&range| takes(range));
    let first = tokens.next()?;
    let last = tokens.last().unwrap_or(first);
    Some(range_usize(
        usize::from(first.start()),
        usize::from(last.end()),
    ))
}
