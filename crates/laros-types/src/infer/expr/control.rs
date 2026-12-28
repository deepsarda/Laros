//! Value `if`, value `match`, and lambda typing.

use std::collections::BTreeSet;

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T011, T019};
use laros_hir::{BlockRole, ExprId, InnerBodyId, MatchArm, MatchArmBody};

use crate::fits::{FitSite, as_result_ty, is_result_ty, peel_pii, std_adt_named};
use crate::ty::{Prim, Ty};

use super::super::InferCtx;
use super::super::narrow::{
    NarrowLifetime, collect_assigned_expr_resolved, collect_assigned_locals_resolved,
};

impl InferCtx<'_> {
    pub(in crate::infer::expr) fn type_if_expr(
        &mut self,
        expr_id: ExprId,
        cond: ExprId,
        then_expr: ExprId,
        else_expr: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        let cond_ty = self.type_expr(cond, Some(&Ty::Prim(Prim::Boolean)));
        let cond_r = self.unifier.resolve_deep(&cond_ty);
        let (cp, _) = peel_pii(&cond_r);
        if !cp.contains_unknown() && !matches!(cp, Ty::Prim(Prim::Boolean)) {
            self.emit_expr(
                cond,
                T011::ConditionNotBool {
                    found: Arg::Ty(self.print_ty(cp)),
                },
            );
        }
        let narrowing = self.narrowings.get(&cond).cloned().unwrap_or_default();

        let saved = self.narrow.clone();
        let mut invalidated = BTreeSet::new();
        self.narrow.apply(&narrowing.if_true);
        let then_ty = if let Some(exp) = expected {
            self.check_expr(then_expr, exp, FitSite::Normal)
        } else {
            self.type_expr(then_expr, None)
        };
        if !matches!(then_ty, Ty::Never) {
            collect_assigned_expr_resolved(self.body, self.res, then_expr, &mut invalidated);
        }
        self.narrow = saved.clone();
        self.narrow.apply(&narrowing.if_false);
        let else_ty = if let Some(exp) = expected {
            self.check_expr(else_expr, exp, FitSite::Normal)
        } else {
            self.type_expr(else_expr, None)
        };
        if !matches!(else_ty, Ty::Never) {
            collect_assigned_expr_resolved(self.body, self.res, else_expr, &mut invalidated);
        }
        self.narrow = saved;
        self.narrow.invalidate_locals(&invalidated);

        if let Some(exp) = expected {
            return exp.clone();
        }
        match self.join_with_unify(&[then_ty, else_ty], FitSite::Normal) {
            Ok(joined) => joined,
            Err((first, second)) => {
                self.emit_expr(
                    expr_id,
                    T010::BranchJoinMismatch {
                        first: Arg::Ty(self.print_ty(&first)),
                        second: Arg::Ty(self.print_ty(&second)),
                    },
                );
                Ty::Unknown
            }
        }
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
        let arm_expected = if role == BlockRole::Markup {
            Some(std_adt_named("Markup", []))
        } else {
            expected.cloned()
        };

        let saved = self.narrow.clone();
        let mut invalidated = BTreeSet::new();
        let mut arm_tys = Vec::with_capacity(arms.len());
        for arm in arms {
            self.narrow = saved.clone();
            self.check_pat(arm.pat, &scrut_ty);
            let aty = match arm.body {
                MatchArmBody::Expr(e) => {
                    let t = if let Some(exp) = &arm_expected {
                        self.check_expr(e, exp, FitSite::Normal)
                    } else {
                        self.type_expr(e, None)
                    };
                    if !matches!(t, Ty::Never) {
                        collect_assigned_expr_resolved(self.body, self.res, e, &mut invalidated);
                    }
                    t
                }
                MatchArmBody::Block(b) => {
                    let t = self.check_block(b, arm_expected.as_ref());
                    if let Some(exp) = &arm_expected
                        && !matches!(exp, Ty::Void | Ty::Unknown | Ty::Never)
                        && !matches!(t, Ty::Never | Ty::Unknown)
                    {
                        if let Some(last_e) = self.last_stmt_expr(b) {
                            self.check_fit_and_record(last_e, &t, exp, FitSite::Normal);
                        } else {
                            self.check_fit_and_record(expr_id, &t, exp, FitSite::Normal);
                        }
                    }
                    if !matches!(t, Ty::Never) {
                        collect_assigned_locals_resolved(self.body, self.res, b, &mut invalidated);
                    }
                    t
                }
            };
            arm_tys.push(aty);
        }
        self.narrow = saved;
        self.narrow.invalidate_locals(&invalidated);

        if let Some(exp) = arm_expected {
            return exp;
        }
        match self.join_with_unify(&arm_tys, FitSite::Normal) {
            Ok(joined) => joined,
            Err((first, second)) => {
                self.emit_expr(
                    expr_id,
                    T010::BranchJoinMismatch {
                        first: Arg::Ty(self.print_ty(&first)),
                        second: Arg::Ty(self.print_ty(&second)),
                    },
                );
                Ty::Unknown
            }
        }
    }

    pub(in crate::infer) fn type_lambda(
        &mut self,
        expr_id: ExprId,
        ib_id: InnerBodyId,
        expected: Option<&Ty>,
    ) -> Ty {
        let inner = self.body.inner[ib_id].clone();
        let expected_fn = expected.and_then(|e| {
            if let Ty::Fn(f) = self.unifier.resolve_deep(e) {
                Some(f)
            } else {
                None
            }
        });

        let mut param_tys = Vec::with_capacity(inner.params.len());
        for (idx, (local_id, ty_ref)) in inner.params.iter().enumerate() {
            let lowered = self.lower_type_ref(*ty_ref);
            let pty = if lowered.is_unknown()
                && let Some(ef) = &expected_fn
                && let Some(ep) = ef.params.get(idx)
            {
                ep.clone()
            } else {
                lowered
            };
            self.local_ty.insert(*local_id, pty.clone());
            self.local_lifetime
                .insert(*local_id, NarrowLifetime::Immutable);
            param_tys.push(pty);
        }

        let expected_ret = expected_fn
            .as_ref()
            .map(|f| f.ret.clone())
            .filter(|r| !r.contains_var() && !r.is_unknown());

        let (body_ty, inner_scope) =
            self.with_closure_scope(expected_ret.clone(), true, false, |this| {
                this.check_block(inner.block, expected_ret.as_ref())
            });

        let ret_ty = if let Some(exp_ret) = expected_ret {
            if !matches!(exp_ret, Ty::Void | Ty::Unknown)
                && !matches!(body_ty, Ty::Never | Ty::Unknown)
                && let Some(last_e) = self.last_stmt_expr(inner.block)
            {
                self.check_fit_and_record(last_e, &body_ty, &exp_ret, FitSite::Normal);
            }
            exp_ret
        } else {
            let mut all_rets = inner_scope.lambda_return_tys;
            all_rets.push(body_ty.clone());
            let joined = self
                .join_with_unify(&all_rets, FitSite::Normal)
                .unwrap_or(body_ty);
            let joined_r = self.unifier.resolve_deep(&joined);
            if let Some(try_err) = inner_scope.lambda_result_err {
                if !joined_r.contains_unknown() && !is_result_ty(&joined_r) {
                    self.emit_expr(
                        expr_id,
                        T019::LambdaMixedResult {
                            ok: Arg::Ty(self.print_ty(&joined_r)),
                        },
                    );
                } else if let Some((_, ret_err)) = as_result_ty(&joined_r) {
                    // Unify the `?` error type with the lambda's inferred `Result<B, ?v0>`.
                    self.unifier.solve_vars(&try_err, ret_err);
                }
            }
            self.unifier.resolve_deep(&joined_r)
        };

        let lambda_ty = Ty::func(param_tys, ret_ty);
        if let Some(exp) = expected {
            self.unifier.solve_vars(&lambda_ty, exp);
        }
        lambda_ty
    }
}
