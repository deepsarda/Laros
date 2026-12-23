//! An `if` used as a value has an `else` (`S094`; Language specification → Expressions → Grammar).

use laros_base::{FilePath, TextRange};
use laros_diagnostics::{Arg, Code, NoteId};

use crate::ast::{self, AstNode, MissingElses};
use crate::lexer::syntax_anchor;
use crate::validate::Errors;
use crate::{SyntaxElement, SyntaxKind, SyntaxNode};

/// The width of a line of formatted code (Compiler → 19. The tools built on the compiler → The
/// formatter: `laros fmt` → The printing engine, and its settings).
const LINE_WIDTH: usize = 100;

/// Reports the `else` that the `if` value `if_expr` lacks. `missing` is the tree's.
pub(super) fn validate_if_value(
    if_expr: &SyntaxNode,
    missing: &mut MissingElses,
    errors: &mut Errors<'_>,
) {
    if let Some((branch, fix)) = missing_else(if_expr, missing, errors.file) {
        errors.push(Code::S094, branch, [fix]);
    }
}

/// Where the `else` an `if` used as a value lacks goes, and the fix line's note: the range is
/// the branch of the last `if` of its chain of `else if`s, which the `else` follows. Each chain
/// is checked once, from its first `if`.
fn missing_else(
    if_expr: &SyntaxNode,
    missing: &mut MissingElses,
    file: &FilePath,
) -> Option<(TextRange, Arg)> {
    let parent = if_expr.parent()?;
    if parent.kind() == SyntaxKind::ERROR {
        // It can't stand there at all, which is the one error.
        return None;
    }
    let continues_a_chain = parent.kind() == SyntaxKind::ELSE_BRANCH
        && parent
            .parent()
            .is_some_and(|p| p.kind() == SyntaxKind::IF_EXPR);
    if continues_a_chain {
        return None;
    }
    let first = ast::IfExpr::cast(if_expr.clone())?;
    let chain: Vec<ast::IfExpr> =
        std::iter::successors(Some(first), ast::IfExpr::else_if).collect();
    let last = chain.last()?;
    if !missing.lacks_else(last) {
        return None;
    }
    let branch = last
        .then_block()
        .map(|block| block.syntax().text_range())
        .or_else(|| last.then_value().map(|value| value.syntax().text_range()))?;
    let fix = ast::LambdaExpr::cast(parent)
        .and_then(|lambda| braces_fix(&lambda, &chain, file))
        .unwrap_or_else(|| Arg::Note(NoteId::LikeAnEmptyElse, [].into()));
    Some((branch, fix))
}

/// The fix line's note for an `if` that is a lambda's body: besides the `else`, the braces form
/// that makes it a statement, written out from the lambda's own code, as the spec's handlers
/// write it (`() => { if (...) { ... } }`). A statement `if` takes only blocks, so a chain whose
/// every branch is one goes in braces as it is, and a lone `if` with a value has its branch put
/// in braces too. A quote prints its code on one line, so the form is offered only for a
/// lambda written on one line (a break after its `=>` aside) with nothing broken in it: then
/// the printed line is its code as written, in braces, and parses. It's no help either in a lambda
/// longer than a line of code gets, [`LINE_WIDTH`], as one that holds others by the hundred is.
/// `None` otherwise, and for a chain with a value branch, whose rewrite is more than a line.
fn braces_fix(lambda: &ast::LambdaExpr, chain: &[ast::IfExpr], file: &FilePath) -> Option<Arg> {
    let is_short = usize::from(lambda.syntax().text_range().len()) <= LINE_WIDTH;
    if !is_short || !written_whole_on_one_line(lambda.syntax()) {
        return None;
    }
    let quote = |range| Arg::Quote(syntax_anchor(file, range));
    let arrow = lambda
        .syntax()
        .children_with_tokens()
        .find(|element| element.kind() == SyntaxKind::FAT_ARROW)?;
    let head = quote(TextRange::new(
        lambda.syntax().text_range().start(),
        arrow.text_range().end(),
    ));
    if chain.iter().all(|link| link.then_block().is_some()) {
        let whole = quote(chain.first()?.syntax().text_range());
        return Some(Arg::Note(NoteId::IfInBraces, [head, whole].into()));
    }
    let [lone] = chain else {
        return None;
    };
    let condition = quote(lone.condition()?.syntax().text_range());
    let value = quote(lone.then_value()?.syntax().text_range());
    Some(Arg::Note(
        NoteId::IfValueInBraces,
        [head, condition, value].into(),
    ))
}

/// Whether `node`, quoted on one line, is its code as written and still parses: no error
/// node in it, and no line break, which would end a statement or an arm, or stand in a
/// string. A break right after a `=>` ends nothing, so it may stand there.
fn written_whole_on_one_line(node: &SyntaxNode) -> bool {
    let mut after_arrow = false;
    node.descendants_with_tokens().all(|element| match element {
        SyntaxElement::Node(inner) => inner.kind() != SyntaxKind::ERROR,
        SyntaxElement::Token(token) => {
            let breaks = token.text().contains(['\n', '\r']);
            if token.kind().is_trivia() {
                return !breaks || after_arrow;
            }
            after_arrow = token.kind() == SyntaxKind::FAT_ARROW;
            !breaks
        }
    })
}
