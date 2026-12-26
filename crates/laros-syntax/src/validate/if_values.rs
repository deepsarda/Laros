//! An `if` used as a value has an `else` (`S094`; Language specification → Expressions → Grammar).

use laros_base::TextRange;
use laros_diagnostics::messages::S094;

use crate::ast::{self, AstNode, MissingElses};
use crate::validate::Errors;
use crate::{SyntaxKind, SyntaxNode};

/// Reports the `else` that the `if` value `if_expr` lacks, at the last `if` of its chain of `else if`s. Each
/// chain is checked once, from its first `if`. `missing` is the tree's.
///
/// What was meant depends on the place. In page text it's an `@if`. Behind the arrow of a lambda it's a
/// statement, which needs braces there.
pub(super) fn validate_if_value(
    if_expr: &SyntaxNode,
    missing: &mut MissingElses,
    errors: &mut Errors<'_>,
) {
    let Some(parent) = if_expr.parent() else {
        return;
    };
    let kind_around = parent.parent().map(|around| around.kind());
    match (parent.kind(), kind_around) {
        // It can't stand there at all, which is the one error.
        (SyntaxKind::ERROR, _) => return,
        // It continues a chain.
        (SyntaxKind::ELSE_BRANCH, Some(SyntaxKind::IF_EXPR)) => return,
        _ => {}
    }
    let first = ast::IfExpr::cast(if_expr.clone());
    let chain: Vec<ast::IfExpr> = std::iter::successors(first, ast::IfExpr::else_if).collect();
    let Some(last) = chain.last().filter(|last| missing.lacks_else(last)) else {
        return;
    };
    let Some(word) = last.syntax().first_token() else {
        return;
    };
    let word = word.text_range();
    match (parent.kind(), kind_around) {
        (SyntaxKind::LAMBDA_EXPR, _) => {
            let braces = in_braces(&chain).unwrap_or_default();
            errors.push_with_guess(S094::IfInALambda {}, word, braces);
        }
        _ if is_in_page_text(if_expr) => errors.push(S094::IfInPageText {}, word),
        _ => errors.push(S094::If {}, word),
    }
}

/// Whether `if_expr` is what an `@{ }` in page text shows.
fn is_in_page_text(if_expr: &SyntaxNode) -> bool {
    let mut around = if_expr.ancestors().skip(1).map(|node| node.kind());
    let hole = around.find(|&kind| kind != SyntaxKind::EXPR_STMT);
    hole == Some(SyntaxKind::INSERTION_EXPR) && around.next() == Some(SyntaxKind::CONTENT)
}

/// Braces around the `if`s of the `chain`, a lambda's body, which make them a statement. `None` where a
/// branch has none of its own, which a statement needs too.
fn in_braces(chain: &[ast::IfExpr]) -> Option<Vec<(TextRange, &'static str)>> {
    let whole = chain.first()?.syntax().text_range();
    let around = [(whole.start(), "{ "), (whole.end(), " }")];
    chain
        .iter()
        .all(|link| link.then_block().is_some())
        .then(|| {
            around
                .map(|(at, brace)| (TextRange::empty(at), brace))
                .to_vec()
        })
}
