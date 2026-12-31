//! What becomes of a failure of the platform behind each call: a database that's down, or a service that doesn't answer
//! (Language specification → Errors → The ? operator, rule 4).

use laros_base::ArenaMap;
use laros_hir::visit::{BodyVisitor, walk_body, walk_expr, walk_stmt};
use laros_hir::{Body, Expr, ExprId, InnerBodyId, MatchArmBody, Stmt, StmtId};
use laros_types::Ty;

use super::super::model::OnFailure;
use super::TypedBody;

/// What the code does with a failure in each value that's behind a `?`, that a `match` is about or that an
/// `Async.settled` holds, and in what's in front of it in its chain. A `?` in the lambda of an `Async.all` leaves the
/// function around, so that call passes it on.
pub(super) fn on_failure_in(of: TypedBody<'_>) -> ArenaMap<ExprId, OnFailure> {
    let body = of.body;
    let mut found = ArenaMap::new();
    let mut note = |value: ExprId, on_failure| {
        for link in body.chain_of(value) {
            found.insert(link, on_failure);
        }
    };
    for &held in &of.types.held_failures {
        note(held, OnFailure::Handled);
    }
    for (_, expr) in body.exprs.iter() {
        if let &Expr::Try(value) = expr {
            note(value, OnFailure::Passed);
        } else if let Expr::Match { value, arms, .. } = expr {
            let mut raises = Raises(false);
            for arm in arms {
                match arm.body {
                    MatchArmBody::Expr(value) => raises.visit_expr(body, value),
                    MatchArmBody::Block(block) => raises.visit_block(body, block),
                }
            }
            let on_failure = if raises.0 {
                OnFailure::Passed
            } else {
                OnFailure::Handled
            };
            note(*value, on_failure);
        }
    }
    for (call, expr) in body.exprs.iter() {
        if takes_a_failing_lambda(of, expr) && !of.types.may_fail.contains(&call) {
            found.insert(call, OnFailure::Passed);
        }
    }
    found
}

/// Whether `call` is one that's given a lambda with a `?` in it.
pub(super) fn takes_a_failing_lambda(of: TypedBody<'_>, call: &Expr) -> bool {
    if let Expr::Call { args, .. } = call {
        let mut args = args.iter();
        args.any(|arg| of.types.may_fail.contains(&arg.value))
    } else {
        false
    }
}

/// Whether there's a `raise` in what it visits. One of a `match` inside counts too: the body fails then as well.
struct Raises(bool);

impl BodyVisitor for Raises {
    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        self.0 |= matches!(body.exprs[expr], Expr::Raise(_));
        walk_expr(self, body, expr);
    }

    fn visit_inner_body(&mut self, _: &Body, _: InnerBodyId) {}
}

/// Whether anything in the block has a type that isn't known. In a `@catch` that says nothing: what an `App(…)` holds there
/// is never known here.
pub(super) fn is_unfinished(of: TypedBody<'_>) -> bool {
    let mut unknown = FindsUnknown {
        of,
        has_found: false,
    };
    walk_body(&mut unknown, of.body);
    unknown.has_found
}

struct FindsUnknown<'a> {
    of: TypedBody<'a>,
    has_found: bool,
}

impl BodyVisitor for FindsUnknown<'_> {
    fn visit_stmt(&mut self, body: &Body, stmt: StmtId) {
        if !matches!(body.stmts[stmt], Stmt::Catch { .. }) {
            walk_stmt(self, body, stmt);
        }
    }

    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        let ty = self.of.types.expr_ty.get(expr);
        self.has_found |= ty.is_some_and(Ty::contains_unknown);
        walk_expr(self, body, expr);
    }
}
