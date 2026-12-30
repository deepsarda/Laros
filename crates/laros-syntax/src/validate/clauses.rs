//! The clauses of a declaration that are wrong wherever their types come from (Language specification → Effects
//! and contexts → Clauses).

use laros_diagnostics::{
    Arg,
    messages::{S207, S209},
};

use super::Errors;
use crate::ast::{self, AstNode, ClauseKeyword};
use crate::lexer::syntax_anchor;
use crate::{SyntaxKind, SyntaxNode};

/// Only what a request comes in by has a `requires` or a `uses`. A component has no `requires` (requires, rule 4),
/// and none has a `?` (uses, rule 2). What stands in front of a function's clauses says whether it may have any, so
/// that's read for the first one, and `asked` keeps the answer for the others.
pub(super) fn validate_clause(
    node: &SyntaxNode,
    asked: &mut Option<(ast::FunctionDecl, bool)>,
    errors: &mut Errors<'_>,
) {
    let Some(clause) = ast::Clause::cast(node.clone()) else {
        return;
    };
    if let Some(keyword @ (ClauseKeyword::Requires | ClauseKeyword::Uses)) = clause.keyword()
        && let Some(function) = node.parent().and_then(ast::FunctionDecl::cast)
        && !may_have_a_clause(function, asked)
    {
        let clause = keyword.as_str();
        errors.push(S209::ClauseNotHere { clause }, node.text_range());
        return;
    }
    let word = clause.keyword_token();
    let Some(word) = word.filter(|_| clause.keyword() == Some(ClauseKeyword::Requires)) else {
        return;
    };
    let owner = node.parent().map(|it| it.kind());
    let types: Vec<ast::Type> = clause.types().collect();
    let value_of = |ty: &ast::Type| {
        let named = ty.syntax().first_child().filter(|_| is_nullable(ty));
        let range = named.map_or_else(|| ty.syntax().text_range(), |it| it.text_range());
        Arg::Quote(syntax_anchor(errors.file, range))
    };
    if owner == Some(SyntaxKind::COMPONENT_DECL) {
        if let Some(first) = types.first() {
            let value = value_of(first);
            errors.push(S207::RequiresOnAComponent { value }, node.text_range());
        }
        return;
    }
    for ty in types.iter().filter(|ty| is_nullable(ty)) {
        let (value, at) = (value_of(ty), ty.syntax().text_range());
        if owner != Some(SyntaxKind::FUNCTION_DECL) {
            errors.push(S207::RequiresMaybeOnAPage { value }, at);
        } else {
            // The word is that of every type behind it.
            let is_alone = types.len() == 1;
            let written = is_alone.then(|| (word.text_range(), "uses"));
            errors.push_with_guess(
                S207::RequiresMaybe { value },
                at,
                written.into_iter().collect(),
            );
        }
    }
}

fn may_have_a_clause(
    function: ast::FunctionDecl,
    asked: &mut Option<(ast::FunctionDecl, bool)>,
) -> bool {
    if let Some((last, answer)) = asked
        && *last == function
    {
        return *answer;
    }
    let answer = function.may_have_a_clause();
    *asked = Some((function, answer));
    answer
}

fn is_nullable(ty: &ast::Type) -> bool {
    ty.syntax().kind() == SyntaxKind::NULLABLE_TYPE
}
