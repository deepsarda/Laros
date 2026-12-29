//! Declarations' rules that the tree shows and the parser accepts.

use laros_base::TextRange;
use laros_diagnostics::{
    Arg,
    messages::{S113, S206},
    nearest_name,
};

use super::Errors;
use crate::lexer::{range_usize, syntax_anchor};
use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

/// Every attribute there is, a line for each table of the spec, those that ship later included (Language
/// specification → Attributes → The attributes).
const ATTRIBUTES: &str = "email uuid length validate field maxSize accept named status keepAtSignOut \
    public get post put patch delete rateLimit cors maxBody actsFor deadline schedule pushDevice queue \
    provides identity maxAge sameSite eventId \
    reads writes owner fresh device clock masked \
    shared client confidential \
    trace allow deprecated";

/// The name after an attribute's `@` is one of [`ATTRIBUTES`] (Language specification → Attributes → Syntax,
/// rule 3).
pub(super) fn validate_attribute(attribute: &SyntaxNode, errors: &mut Errors<'_>) {
    let name = attribute
        .children()
        .find(|it| it.kind() == SyntaxKind::NAME_REF);
    let Some(name) = name.and_then(|name| name.first_token()) else {
        return;
    };
    let (text, at) = (name.text(), name.text_range());
    let mut all = ATTRIBUTES.split(' ');
    if all.clone().any(|attribute| attribute == text) {
        return;
    }
    if let Some(near) = nearest_name(text, &mut all) {
        errors.push_with_guess(S206::Near { name: text, near }, at, vec![(at, near)]);
    } else {
        errors.push(S206::Unknown { name: text }, at);
    }
}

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
    let name = Arg::Quote(syntax_anchor(errors.file, name));
    errors.push(S113 { name }, args);
    errors.mend_last(args, "");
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
