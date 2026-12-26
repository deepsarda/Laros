//! A keyword misspelled where it stands alone, like `braek`, or before parentheses, like `retrun (a)`.
//! It reads as a value's name, so only name lookup can tell, and it offers the keyword as the parser does
//! for one with something else after it (Language specification → Statements → Statements of other languages).

use laros_base::Name;
use laros_diagnostics::nearest_name;

use crate::body::{BlockId, CallArg, Expr, ExprId, Stmt};

use super::ResolveAnchor;
use super::ctx::ResolveCtx;

impl ResolveCtx<'_> {
    /// Resolves a value that stands on its own, as a statement or as all that an arm does, where a
    /// name nothing declares may be a keyword misspelled.
    pub(super) fn resolve_alone(&mut self, expr: ExprId) {
        self.standing_alone = Some(expr);
        self.resolve_expr(expr);
    }

    /// Whether the name at `at` stands on its own.
    pub(super) fn stands_alone(&self, at: ResolveAnchor) -> bool {
        self.standing_alone
            .is_some_and(|name| at == ResolveAnchor::Expr(name))
    }

    /// The keyword nearest to `name`, a name at `at` that nothing declares, when it stands on its own or in
    /// front of one value in parentheses: `retrun (a)` reads as a call.
    pub(super) fn nearest_keyword(&self, name: &Name, at: ResolveAnchor) -> Option<Name> {
        let keywords: &[&str] = if self.stands_alone(at) {
            &["return", "raise", "break", "continue"]
        } else if self.is_called_alone_with_one_value(at) {
            &["return", "raise"]
        } else {
            return None;
        };
        nearest_name(name.as_str(), keywords.iter().copied()).map(Name::new)
    }

    fn is_called_alone_with_one_value(&self, at: ResolveAnchor) -> bool {
        self.standing_alone.is_some_and(|expr| {
            if let Expr::Call { callee, args, .. } = &self.body.exprs[expr] {
                at == ResolveAnchor::Expr(*callee)
                    && matches!(args[..], [CallArg { name: None, .. }])
            } else {
                false
            }
        })
    }

    /// Resolves the block of a body that is one value, like a constant's. The value isn't a statement,
    /// so a name there reads neither as `return` misspelled nor as Python's `pass`.
    pub(super) fn resolve_value_body(&mut self, block: BlockId) {
        self.resolve_block_with(block, |ctx, stmt| {
            if let Stmt::Expr(value) = &ctx.body.stmts[stmt] {
                ctx.resolve_whole(*value);
            } else {
                ctx.resolve_stmt(stmt);
            }
        });
    }
}
