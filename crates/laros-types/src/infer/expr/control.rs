//! Value `if` and value `match` typing.

use laros_diagnostics::messages::{T010, T011};
use laros_diagnostics::{Arg, Message};
use laros_hir::{BlockId, BlockRole, Expr, ExprId, MatchArm, MatchArmBody};

use crate::fits::{FitSite, peel_pii, std_adt_named};
use crate::ty::Ty;

use super::super::InferCtx;

impl InferCtx<'_> {
    /// Types what decides whether code runs, which is a `boolean`.
    pub(in crate::infer) fn type_condition(&mut self, cond: ExprId) {
        if let Some(found) = self.type_boolean(cond) {
            self.emit_no_boolean(cond, &found, |found| {
                T011::ConditionNotBool { found }.into()
            });
        }
    }

    /// Types `expr` where a `boolean` is expected, which may have a label (Types → Labels, rule 6). Gives its type if
    /// that's another one.
    pub(in crate::infer::expr) fn type_boolean(&mut self, expr: ExprId) -> Option<Ty> {
        let ty = self.type_expr(expr, Some(&Ty::BOOLEAN));
        let resolved = self.unifier.resolve_deep(&ty);
        let (found, _) = peel_pii(&resolved);
        let is_wrong = !found.contains_unknown() && *found != Ty::BOOLEAN;
        is_wrong.then(|| found.clone())
    }

    pub(in crate::infer::expr) fn emit_no_boolean(
        &mut self,
        expr: ExprId,
        found: &Ty,
        otherwise: impl FnOnce(Arg) -> Message,
    ) {
        let otherwise = otherwise(Arg::Ty(self.print_ty(found)));
        // What a `Result` or an `Async` holds can be tested, whatever it is, and it can't be itself.
        let does =
            |_: &Self, value: &Ty| *value == Ty::BOOLEAN || !matches!(found, Ty::Nullable(_));
        self.emit_unless_inside(expr, found, does, otherwise);
    }

    pub(in crate::infer::expr) fn type_if_expr(
        &mut self,
        expr_id: ExprId,
        cond: ExprId,
        then_expr: ExprId,
        else_expr: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        self.type_condition(cond);
        let narrowing = self
            .types
            .narrowings
            .get(&cond)
            .cloned()
            .unwrap_or_default();

        let branches = [then_expr, else_expr].map(MatchArmBody::Expr);
        let holds = [narrowing.if_true, narrowing.if_false];
        self.type_branches(
            expr_id,
            &branches,
            BlockRole::Value,
            expected,
            |this, at| {
                this.narrow_by(&holds[at]);
            },
        )
    }

    pub(in crate::infer::expr) fn type_match_expr(
        &mut self,
        expr_id: ExprId,
        value: ExprId,
        arms: &[MatchArm],
        role: BlockRole,
        expected: Option<&Ty>,
    ) -> Ty {
        let scrut_ty = self.type_expr(value, None);
        // What reaches each arm: behind one that takes `null`, the value isn't `null` any more.
        let mut left = self.unifier.resolve_deep(&scrut_ty);
        let mut reaches = Vec::with_capacity(arms.len());
        for arm in arms {
            reaches.push(left.clone());
            if let Ty::Nullable(inner) = &left
                && self.takes_null(arm.pat)
            {
                left = inner.as_ref().clone();
            }
        }
        let bodies: Vec<MatchArmBody> = arms.iter().map(|arm| arm.body.clone()).collect();
        let in_failed_arm = self.scope.in_failed_arm;
        let ty = self.type_branches(expr_id, &bodies, role, expected, |this, at| {
            let is_failed_arm = this.check_arm_pat(arms[at].pat, value, &scrut_ty, &reaches[at]);
            this.scope.in_failed_arm = in_failed_arm || is_failed_arm;
        });
        self.scope.in_failed_arm = in_failed_arm;
        ty
    }

    /// Types the branches of an `if` or the arms of a `match`, each as if no other had run. `enter` sets what holds
    /// in one.
    fn type_branches(
        &mut self,
        expr_id: ExprId,
        bodies: &[MatchArmBody],
        role: BlockRole,
        expected: Option<&Ty>,
        mut enter: impl FnMut(&mut Self, usize),
    ) -> Ty {
        let of_role = match role {
            BlockRole::Markup => Some(std_adt_named("Markup", [])),
            BlockRole::Unused => Some(Ty::Void),
            BlockRole::Value | BlockRole::Lambda => None,
        };
        let expected = of_role.as_ref().or(expected);
        let saved = self.narrow.clone();
        let assigned_before = std::mem::take(&mut self.assigned);
        let mut left = Vec::with_capacity(bodies.len());
        let values = bodies.iter().map(|body| match *body {
            MatchArmBody::Expr(body) => Some(body),
            MatchArmBody::Block(block) => self.last_stmt_expr(block),
        });
        let values: Vec<Option<ExprId>> = values.collect();
        let joined = self.type_as_one(
            bodies.len(),
            expected,
            |at| values[at],
            |this, at, expected| {
                this.narrow = saved.clone();
                enter(this, at);
                let ty = match bodies[at] {
                    MatchArmBody::Expr(body) => this.type_branch(body, role, expected),
                    MatchArmBody::Block(block) => this.check_arm_block(expr_id, block, expected),
                };
                left.push((std::mem::take(&mut this.assigned), matches!(ty, Ty::Never)));
                ty
            },
        );
        self.narrow = saved;
        self.assigned = assigned_before;
        let none_goes_on = !left.is_empty() && left.iter().all(|(_, diverges)| *diverges);
        for (assigned, diverges) in left {
            self.leave_branch(assigned, diverges);
        }
        match joined {
            Ok(_) if none_goes_on => Ty::Never,
            Ok(joined) => joined,
            Err((first, second)) => {
                let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                self.emit_expr(expr_id, T010::BranchJoinMismatch { first, second });
                Ty::Unknown
            }
        }
    }

    /// Whether a `{}` where an expression or a block may stand is an empty block: unless a map is expected
    /// (Language specification → Expressions → Literals).
    pub(in crate::infer) fn is_empty_block(&self, expr: ExprId, expected: Option<&Ty>) -> bool {
        matches!(self.body.exprs[expr], Expr::EmptyBraces)
            && !expected.is_some_and(|expected| self.takes_braces(expected))
    }

    fn type_branch(&mut self, branch: ExprId, role: BlockRole, expected: Option<&Ty>) -> Ty {
        if self.is_empty_block(branch, expected) {
            let shows_nothing = expected.filter(|_| role == BlockRole::Markup);
            let ty = shows_nothing.unwrap_or(&Ty::Void);
            if let Some(expected) = expected {
                self.check_fit_and_record(branch, ty, expected, FitSite::Normal);
            }
            return self.record_expr_ty(branch, ty.clone());
        }
        // An arm without braces shows what it would show on a line of its own.
        if role == BlockRole::Markup {
            return self.type_line_of_markup(branch);
        }
        if matches!(expected, Some(Ty::Void)) {
            return self.type_unused(branch);
        }
        self.type_or_check(branch, expected)
    }

    fn check_arm_block(&mut self, expr_id: ExprId, block: BlockId, expected: Option<&Ty>) -> Ty {
        let outer = std::mem::replace(&mut self.scope.of_lambda.is_in_an_arm, true);
        let ty = self.check_block(block, expected);
        self.scope.of_lambda.is_in_an_arm = outer;
        if let Some(expected) = expected.filter(|expected| **expected != Ty::Never)
            && !self.check_end(block, &ty, expected)
        {
            self.check_fit_and_record(expr_id, &ty, expected, FitSite::Normal);
        }
        ty
    }
}
