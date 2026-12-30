//! Where an `await` stands (Language specification → Expressions → await, rule 1).

use laros_base::TextRange;
use laros_diagnostics::{Arg, messages::S205};

use super::Errors;
use super::places::{Body, Places};
use crate::ast::support::token_of;
use crate::ast::{AstNode, ValueModifier};
use crate::lexer::syntax_anchor;
use crate::{SyntaxKind, SyntaxNode};

impl Places {
    /// Checks `node`, if it's an `await`. That of a `derived` is right. In a branch or a function it's the `derived` that
    /// can't be there, which has its own error.
    pub(super) fn check_await(&self, node: &SyntaxNode, errors: &mut Errors<'_>) {
        let Some(word) = token_of(node, SyntaxKind::KW_AWAIT) else {
            return;
        };
        let at = word.text_range();
        // What a variable holds doesn't wait for a lambda in it, which runs later.
        let runs_later = matches!(self.here.body, Body::Function | Body::Effect);
        let variable = self.variable.as_ref().filter(|it| {
            let value = it.decl.syntax().text_range();
            !runs_later && value.contains_range(at)
        });
        let modifier = variable.and_then(|it| it.decl.modifier());
        let is_derived = modifier == Some(ValueModifier::Derived);
        let is_in_a_store = variable.is_some_and(|it| it.is_in_a_store);
        if is_in_a_store && (is_derived || modifier.is_none()) {
            errors.push(S205::InAStore {}, at);
            return;
        }
        if is_derived || self.derived_in_a_function.contains_range(at) {
            return;
        }
        let constant = variable.filter(|it| modifier.is_none() && !it.is_in_a_branch);
        if self.here.waits_by_itself {
            let blank = word
                .next_token()
                .filter(|next| next.kind() == SyntaxKind::WHITESPACE);
            let end = blank.map_or(at.end(), |blank| blank.text_range().end());
            errors.push(S205::NotNeeded {}, at);
            errors.mend_last(TextRange::new(at.start(), end), "");
        } else if let Some((constant, ty)) = constant.and_then(|it| Some((it, it.decl.ty()?))) {
            let start = ty.syntax().text_range().start();
            let line = TextRange::new(start, constant.decl.syntax().text_range().end());
            let line = Arg::Quote(syntax_anchor(errors.file, line));
            let before = TextRange::empty(start);
            errors.push_with_guess(S205::Variable { line }, at, vec![(before, "derived ")]);
        } else {
            errors.push(S205::AnywhereElse {}, at);
        }
    }
}
