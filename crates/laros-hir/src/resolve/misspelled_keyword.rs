//! A keyword misspelled where it stands alone, like `braek`, or before parentheses, like `retrun (a)`.
//! It reads as a value's name, so only name lookup can tell, and it offers the keyword as the parser does
//! for one with something else after it (Language specification → Statements → Statements of other languages).

use laros_base::Name;
use laros_diagnostics::nearest_name;

use crate::body::{
    BlockId, Body, CallArg, Expr, ExprId, InnerBodyId, InnerBodyOrigin, Pat, PatId, Stmt,
};

use super::ResolveAnchor;
use super::ctx::ResolveCtx;

/// What a keyword standing alone could leave from the code being resolved.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Leaves {
    /// A loop that `break` and `continue` work in (Statements → break and continue).
    in_loop: bool,
    /// A function, a lambda with a block or a timer's block, which `return` leaves (Statements →
    /// return).
    in_function: bool,
    /// A `Failed` arm, whose failure a bare `raise` passes on (Patterns → raise inside an arm).
    in_failed_arm: bool,
}

/// How a value stands on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Alone {
    /// As a statement.
    Statement,
    /// As a `match` arm without braces, which takes an expression: `raise` is one, and the other
    /// keywords aren't.
    Arm,
}

impl Leaves {
    /// Nothing: every keyword there needs something the code doesn't have.
    pub(super) const fn nothing() -> Self {
        Self {
            in_loop: false,
            in_function: false,
            in_failed_arm: false,
        }
    }

    /// What the block of a function, a lambda or a timer can leave: that block alone, whatever
    /// stands around it.
    pub(super) const fn function() -> Self {
        Self {
            in_function: true,
            ..Self::nothing()
        }
    }

    /// Inside a loop around the code. One that produces markup can't be left.
    pub(super) const fn in_loop(self, produces_markup: bool) -> Self {
        Self {
            in_loop: !produces_markup,
            ..self
        }
    }

    /// The keywords that may stand alone here, as `alone` says a value does.
    fn keywords(self, alone: Alone) -> impl Iterator<Item = &'static str> {
        let statement = alone == Alone::Statement;
        [
            ("break", statement && self.in_loop),
            ("continue", statement && self.in_loop),
            ("return", statement && self.in_function),
            ("raise", self.in_failed_arm),
        ]
        .into_iter()
        .filter_map(|(keyword, may_stand)| may_stand.then_some(keyword))
    }
}

impl ResolveCtx<'_> {
    /// Resolves a value that stands on its own, where a name nothing declares may be a keyword
    /// misspelled.
    pub(super) fn resolve_alone(&mut self, expr: ExprId, alone: Alone) {
        self.standing_alone = Some((expr, alone));
        self.resolve_expr(expr);
    }

    /// The keyword nearest to `name`, a name at `at` that nothing declares, when it stands where
    /// that keyword could. `retrun (a)` reads as a call, and could only be one that takes a value.
    pub(super) fn nearest_keyword(&self, name: &Name, at: ResolveAnchor) -> Option<Name> {
        let (expr, alone) = self.standing_alone?;
        let is_called = if let Expr::Call { callee, args, .. } = &self.body.exprs[expr] {
            let has_one_value = matches!(args[..], [CallArg { name: None, .. }]);
            has_one_value && at == ResolveAnchor::Expr(*callee)
        } else {
            false
        };
        if !is_called && at != ResolveAnchor::Expr(expr) {
            return None;
        }
        let keywords = self.enclosing.leaves.keywords(alone);
        let keywords = keywords.filter(|&word| !is_called || matches!(word, "return" | "raise"));
        nearest_name(name.as_str(), keywords).map(Name::new)
    }

    /// What code in the arm of `pat` can leave: what the code around the `match` can, and the
    /// failure the arm matched when it's a `Failed` arm.
    pub(super) fn leaves_in_arm(&self, pat: PatId) -> Leaves {
        let around = self.enclosing.leaves;
        Leaves {
            in_failed_arm: around.in_failed_arm || is_failed(self.body, pat),
            ..around
        }
    }

    /// Resolves the block of `inner`, a function or a lambda inside the body.
    pub(super) fn resolve_function_block(&mut self, inner: InnerBodyId) {
        let inner = &self.body.inner[inner];
        let is_lambda = match inner.origin {
            InnerBodyOrigin::Lambda | InnerBodyOrigin::EventHandlerLambda => true,
            InnerBodyOrigin::NestedFunction { .. } => false,
        };
        // A lambda whose whole body is one name gives it as its value, with braces or without.
        if is_lambda && is_one_name(self.body, inner.block) {
            self.resolve_value_body(inner.block);
        } else {
            self.leaving(Leaves::function(), |ctx| {
                ctx.resolve_nested_block(inner.block)
            });
        }
    }

    /// Resolves the block of a body that is one value, like a constant's. The value isn't a statement,
    /// so a name there reads neither as `return` misspelled nor as Python's `pass`.
    pub(super) fn resolve_value_body(&mut self, block: BlockId) {
        self.resolve_block_with(block, |ctx, stmt| {
            if let Stmt::Expr(value) = &ctx.body.stmts[stmt] {
                ctx.resolve_expr(*value);
            } else {
                ctx.resolve_stmt(stmt);
            }
        });
    }
}

fn is_one_name(body: &Body, block: BlockId) -> bool {
    let [stmt] = body.blocks[block].stmts[..] else {
        return false;
    };
    matches!(body.stmts[stmt], Stmt::Expr(expr) if matches!(body.exprs[expr], Expr::Path(_)))
}

/// Whether `pat` matches the platform's `Failed` only. A union's own case of that name is written
/// with its union (Errors → The ? operator).
fn is_failed(body: &Body, pat: PatId) -> bool {
    match &body.pats[pat] {
        Pat::Case { path, .. } => {
            matches!(&path.segments[..], [name] if name.as_str() == "Failed")
        }
        Pat::Or(alternatives) => {
            !alternatives.is_empty() && alternatives.iter().all(|&pat| is_failed(body, pat))
        }
        Pat::Missing
        | Pat::Wildcard
        | Pat::Bind(_)
        | Pat::Typed { .. }
        | Pat::Lit(_)
        | Pat::Null => false,
    }
}
