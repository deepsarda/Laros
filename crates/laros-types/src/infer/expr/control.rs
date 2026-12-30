//! Value `if` and value `match` typing.

use std::collections::BTreeMap;

use laros_diagnostics::messages::{T010, T011};
use laros_diagnostics::{Arg, Message};
use laros_hir::{BlockId, BlockRole, Expr, ExprId, MatchArm, MatchArmBody};

use crate::fits::{FitSite, peel_pii, std_adt_named};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::cases_left::Narrowed;
use super::super::narrow::{Place, one_of_lists};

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
            &holds,
            |_, _| {},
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
        let scrut_ty = self.read_for(None, |this| this.type_expr(value, None));
        let are_failed_arms = self.check_arm_pats(value, &scrut_ty, arms);
        let said = self.said_by_arms(value, arms);
        let by_arm = arms.iter().map(|arm| arm.pat).zip(said.iter().cloned());
        let by_arm = by_arm.filter(|(_, says)| !says.is_empty());
        self.types.arm_narrowings.extend(by_arm);
        let bodies: Vec<MatchArmBody> = arms.iter().map(|arm| arm.body.clone()).collect();
        let in_failed_arm = self.scope.in_failed_arm;
        let ty = self.type_branches(expr_id, &bodies, role, expected, &said, |this, at| {
            this.scope.in_failed_arm = in_failed_arm || are_failed_arms[at];
        });
        self.scope.in_failed_arm = in_failed_arm;
        ty
    }

    /// Types the branches of an `if` or the arms of a `match`, each as if no other had run, with what a test says that
    /// `holds` in it. Where one of them always leaves, what holds in each of the others does behind them too. `enter`
    /// sets what else is so in one.
    fn type_branches(
        &mut self,
        expr_id: ExprId,
        bodies: &[MatchArmBody],
        role: BlockRole,
        expected: Option<&Ty>,
        holds: &[Vec<(Place, Narrowed)>],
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
        // By branch, since they aren't read in their order.
        let mut left = BTreeMap::new();
        let values = bodies.iter().map(|body| match *body {
            MatchArmBody::Expr(body) => vec![body],
            MatchArmBody::Block(block) => self.body.given_by_block(block),
        });
        let values: Vec<Vec<ExprId>> = values.collect();
        let joined = self.type_as_one(
            bodies.len(),
            expected,
            |at| &values[at],
            |this, at, expected| {
                this.narrow = saved.clone();
                this.narrow_by(&holds[at]);
                enter(this, at);
                let ty = match bodies[at] {
                    MatchArmBody::Expr(body) => this.type_branch(body, role, expected),
                    MatchArmBody::Block(block) => this.check_arm_block(expr_id, block, expected),
                };
                let assigned = std::mem::take(&mut this.assigned);
                left.insert(at, (assigned, matches!(ty, Ty::Never)));
                ty
            },
        );
        self.narrow = saved;
        self.assigned = assigned_before;
        let go_on = left.iter().filter(|(_, (_, diverges))| !diverges);
        let go_on: Vec<_> = go_on.map(|(at, _)| holds[*at].clone()).collect();
        let none_goes_on = !left.is_empty() && go_on.is_empty();
        if go_on.len() < left.len() {
            let one_of =
                |one: Vec<_>, other: Vec<_>| one_of_lists(self.db, &self.tested_as, &one, &other);
            let one = go_on.into_iter().reduce(one_of).unwrap_or_default();
            self.narrow_by(&one);
        }
        for (assigned, diverges) in left.into_values() {
            self.leave_branch(assigned, diverges);
        }
        match joined {
            Ok(_) if none_goes_on => Ty::Never,
            Ok(joined) => self.with_own_label(joined, &values.concat()),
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
