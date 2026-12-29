//! Where an `await` stands (Language specification → Expressions → await, rule 1).
//!
//! What's around one is kept on the walk through the tree, so a text of nothing but `await await await …`
//! takes no longer than any other.

use laros_base::{TextRange, TextSize};
use laros_diagnostics::{Arg, messages::S205};

use super::{Errors, is_direct_body_stmt};
use crate::ast::support::token_of;
use crate::ast::{self, AstNode, ValueModifier};
use crate::lexer::syntax_anchor;
use crate::{SyntaxKind, SyntaxNode};

/// What stands around the node that the walk has reached.
#[derive(Default)]
pub(super) struct Around {
    /// Whether each call is waited for on its line, as in a function or a test (Language specification →
    /// Expressions → Calls, rule 6).
    waits_by_itself: bool,
    /// The last variable directly in the body of a component, a page, a layout or a store.
    variable: Option<ast::ValueDecl>,
    /// Where the last lambda ends that stands in no other.
    lambda_end: TextSize,
}

impl Around {
    /// Goes on to `node`, and checks it if it's an `await`.
    pub(super) fn enter(&mut self, node: &SyntaxNode, errors: &mut Errors<'_>) {
        let kind = node.kind();
        if node.parent().is_some_and(|it| it.parent().is_none()) {
            self.waits_by_itself = matches!(
                kind,
                SyntaxKind::FUNCTION_DECL | SyntaxKind::IMPL_DECL | SyntaxKind::TEST_DECL
            );
        } else if kind == SyntaxKind::VALUE_DECL && is_direct_body_stmt(node, holds_state) {
            self.variable = ast::ValueDecl::cast(node.clone());
        } else if kind == SyntaxKind::LAMBDA_EXPR {
            self.lambda_end = self.lambda_end.max(node.text_range().end());
        } else if kind == SyntaxKind::PREFIX_EXPR {
            self.check(node, errors);
        }
    }

    /// The `await` of a `derived` is right, in a store too as far as this goes: type checking says that a
    /// store can't wait. So no other variable of a store is told to become a `derived`.
    fn check(&self, node: &SyntaxNode, errors: &mut Errors<'_>) {
        let Some(word) = token_of(node, SyntaxKind::KW_AWAIT) else {
            return;
        };
        let at = word.text_range();
        let is_its_value = |variable: &&ast::ValueDecl| {
            at.start() >= self.lambda_end && variable.syntax().text_range().contains_range(at)
        };
        let variable = self.variable.as_ref().filter(is_its_value);
        let modifier = variable.and_then(ast::ValueDecl::modifier);
        if modifier == Some(ValueModifier::Derived) {
            return;
        }
        let is_in_no_store = |variable: &&ast::ValueDecl| {
            is_direct_body_stmt(variable.syntax(), |kind| kind != SyntaxKind::STORE_DECL)
        };
        let constant = variable.filter(|it| modifier.is_none() && is_in_no_store(it));
        if self.waits_by_itself {
            let blank = word
                .next_token()
                .filter(|next| next.kind() == SyntaxKind::WHITESPACE);
            let end = blank.map_or(at.end(), |blank| blank.text_range().end());
            errors.push(S205::NotNeeded {}, at);
            errors.mend_last(TextRange::new(at.start(), end), "");
        } else if let Some((constant, ty)) = constant.and_then(|it| Some((it, it.ty()?))) {
            let start = ty.syntax().text_range().start();
            let line = TextRange::new(start, constant.syntax().text_range().end());
            let line = Arg::Quote(syntax_anchor(errors.file, line));
            let before = TextRange::empty(start);
            errors.push_with_guess(S205::Variable { line }, at, vec![(before, "derived ")]);
        } else {
            errors.push(S205::AnywhereElse {}, at);
        }
    }
}

/// Whether the body of a declaration of `kind` holds state: a component's, a page's, a layout's or a store's.
fn holds_state(kind: SyntaxKind) -> bool {
    matches!(
        kind,
        SyntaxKind::COMPONENT_DECL
            | SyntaxKind::PAGE_DECL
            | SyntaxKind::LAYOUT_DECL
            | SyntaxKind::STORE_DECL
    )
}
