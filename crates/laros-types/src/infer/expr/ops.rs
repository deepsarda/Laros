//! What the operators give: `!`, `-` and `await` in front of a value, and `&&`, `||` and `??` between two.
//! Comparing is in [`super::compare`], and arithmetic in [`super::units`].

use std::slice::from_ref;

use laros_diagnostics::messages::{T010, T011, T018};
use laros_diagnostics::{Arg, Message};
use laros_hir::{BinaryOp, Expr, ExprId, UnaryOp};

use crate::fits::{FitSite, apply_pii, as_async_ty, as_stream_ty, fits, is_std_named, peel_pii};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::narrow::Narrowing;
use super::said_by;
use super::units::has_negative;

impl InferCtx<'_> {
    pub(in crate::infer::expr) fn type_unary(
        &mut self,
        expr_id: ExprId,
        op: UnaryOp,
        operand: ExprId,
    ) -> Ty {
        match op {
            UnaryOp::Not => {
                if let Some(found) = self.type_boolean(operand) {
                    let no_boolean = |found| T011::NotOfNoBool { found }.into();
                    self.emit_no_boolean(operand, &found, no_boolean);
                }
                if let Some(n) = self.types.narrowings.get(&operand).cloned() {
                    self.types.narrowings.insert(expr_id, n.negate());
                }
                Ty::BOOLEAN
            }
            UnaryOp::Neg => {
                let op_ty = self.type_expr(operand, Some(&Ty::NUMBER));
                let op_r = self.unifier.resolve_deep(&op_ty);
                let (peeled, is_pii) = peel_pii(&op_r);
                if peeled.contains_unknown() {
                    return Ty::Unknown;
                }
                if !has_negative(peeled) {
                    self.emit_no_quantity(operand, "-", peeled);
                    return Ty::Unknown;
                }
                apply_pii(op_ty, is_pii)
            }
            UnaryOp::Await => {
                let op_ty = self.type_expr(operand, None);
                let resolved = self.unifier.resolve_deep(&op_ty);
                if resolved.contains_unknown() {
                    return Ty::Unknown;
                }
                if let Some(done_ty) = as_async_ty(&resolved) {
                    return done_ty.clone();
                }
                // One outside of a `derived` has its error from the tree.
                if !self.scope.in_derived_init {
                    return op_ty;
                }
                if as_stream_ty(&resolved).is_some() {
                    self.emit_expr(operand, T018::AwaitStream {});
                    return Ty::Unknown;
                }
                self.emit_expr(
                    operand,
                    T018::AwaitNotAsync {
                        found: Arg::Ty(self.print_ty(&resolved)),
                    },
                );
                Ty::Unknown
            }
            UnaryOp::Invalid => {
                let _ = self.type_expr(operand, None);
                Ty::Unknown
            }
        }
    }

    pub(in crate::infer::expr) fn type_binary(
        &mut self,
        expr_id: ExprId,
        op: BinaryOp,
        lhs: ExprId,
        rhs: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        match op {
            BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Rem => {
                let left = self.type_expr(lhs, None);
                let right = self.type_expr(rhs, None);
                let result = self.type_arithmetic(op, (lhs, &left), (rhs, &right));
                result.unwrap_or_else(|message| {
                    self.emit_expr(expr_id, message);
                    Ty::Unknown
                })
            }
            BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                let left = self.type_expr(lhs, None);
                let right = self.type_expr(rhs, None);
                self.type_comparison(expr_id, op, (lhs, &left), (rhs, &right))
            }
            BinaryOp::Eq | BinaryOp::Ne => self.type_equality(expr_id, op, lhs, rhs),
            BinaryOp::And | BinaryOp::Or => self.type_logic(expr_id, op, lhs, rhs, expected),
            BinaryOp::Nullish => self.type_nullish(expr_id, lhs, rhs, expected),
            BinaryOp::Invalid => {
                let _ = self.type_expr(lhs, None);
                let _ = self.type_expr(rhs, None);
                Ty::Unknown
            }
        }
    }

    /// Types `&&` and `||`, whose right side is read with what the left one says about its places.
    fn type_logic(
        &mut self,
        expr_id: ExprId,
        op: BinaryOp,
        lhs: ExprId,
        rhs: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        let no_boolean = |found| {
            T011::LogicNotBool {
                op: op.text(),
                found,
            }
            .into()
        };
        let wrong_left = self.type_boolean(lhs);
        // Where a `boolean` goes, `name || title` asks whether there is one, and `??` wouldn't help.
        if op == BinaryOp::Or
            && expected != Some(&Ty::BOOLEAN)
            && let Some(found @ Ty::Nullable(held)) = &wrong_left
        {
            self.emit_or_for_null(expr_id, lhs, found);
            let _ = self.type_expr(rhs, Some(held));
            return Ty::Unknown;
        }
        let mut lhs_narrow = self.types.narrowings.get(&lhs).cloned().unwrap_or_default();
        let holds = if op == BinaryOp::And {
            lhs_narrow.if_true.clone()
        } else {
            lhs_narrow.if_false.clone()
        };
        let mut wrong_right = None;
        self.read_maybe(&holds, |this| {
            wrong_right = this.type_boolean(rhs);
            // The left side was tested before.
            lhs_narrow.forget(&this.assigned);
            wrong_right.clone().unwrap_or(Ty::BOOLEAN)
        });
        let is_markup = |ty: &Ty| is_std_named(ty, "Markup");
        if op == BinaryOp::And && wrong_right.as_ref().is_some_and(is_markup) {
            self.emit_expr(rhs, T011::AndForIf {});
            return Ty::Unknown;
        }
        for (side, wrong) in [(lhs, wrong_left), (rhs, wrong_right)] {
            if let Some(found) = wrong {
                self.emit_no_boolean(side, &found, no_boolean);
            }
        }
        let rhs_narrow = self.types.narrowings.get(&rhs).cloned().unwrap_or_default();
        let combined = if op == BinaryOp::And {
            Narrowing::and(self.db, &self.tested_as, lhs_narrow, rhs_narrow)
        } else {
            Narrowing::or(self.db, &self.tested_as, lhs_narrow, rhs_narrow)
        };
        self.types.narrowings.insert(expr_id, combined);
        Ty::BOOLEAN
    }

    /// Types `??`, whose left side may be `null`, and gives what's behind it.
    fn type_nullish(
        &mut self,
        expr_id: ExprId,
        lhs: ExprId,
        rhs: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        let sides = [lhs, rhs];
        let joined = self.type_as_one(
            sides.len(),
            expected,
            |at| from_ref(&sides[at]),
            |this, at, expected| {
                if at == 1 {
                    return this.read_maybe(&[], |this| this.type_or_check(rhs, expected));
                }
                let or_null = said_by(expected).map(|ty| Ty::nullable(ty.clone()));
                let left = this.type_left_of_nullish(expr_id, lhs, or_null.as_ref().or(expected));
                let left = this.unifier.resolve_deep(&left);
                this.check_left_of_nullish(expr_id, lhs, &left);
                left.behind_null().clone()
            },
        );
        let joined = joined.map(|ty| self.with_own_label(ty, &sides));
        joined.unwrap_or_else(|(first, second)| {
            let left = self.types.expr_ty.get(lhs).cloned().unwrap_or(Ty::Unknown);
            let left = self.unifier.resolve_deep(&left);
            if let Some(mistake) = self.still_closed(&left, |_, _| true) {
                self.emit_expr(lhs, mistake);
            } else {
                let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                self.emit_expr(expr_id, T010::BranchJoinMismatch { first, second });
            }
            Ty::Unknown
        })
    }

    /// Types the left side of a `??`, where an `expected` is wanted. A `Result` is no `null`, so one that doesn't fit has
    /// the error that says so, whatever it holds.
    fn type_left_of_nullish(&mut self, whole: ExprId, left: ExprId, expected: Option<&Ty>) -> Ty {
        let Some(expected) = said_by(expected) else {
            return self.type_expr(left, expected);
        };
        let expected = self.unifier.resolve_deep(expected);
        let ty = self.type_expr(left, Some(&expected));
        let found = self.unifier.resolve_deep(&ty);
        let expected = self.asked_of(left, &found, expected);
        let is_known = !found.contains_unknown() && !found.contains_var();
        if is_known
            && !fits(self.db, &found, &expected, FitSite::Normal).is_ok()
            && let Some(mistake) = self.still_closed(&found, |_, _| true)
        {
            self.emit_expr(left, mistake);
        } else if is_known
            && matches!(found, Ty::Nullable(_))
            && !self.is_taken(left, &found, &expected, FitSite::Normal)
            && !self.is_other_address(&found, &expected)
            && self.one_step_away(left, &found, &expected).is_none()
        {
            // The `?` on either side is from the `??`: nobody wrote it.
            let (found, expected) = (found.behind_null(), expected.behind_null());
            let is_only_labeled =
                (self.mistake_of_label(found, expected, FitSite::Normal)).is_some();
            let message: Message =
                if let Some(mistake) = self.mistake_of_owner(left, found, expected) {
                    mistake
                } else if let Ty::Pii(inner) = found
                    && is_only_labeled
                {
                    let inner = Arg::Ty(self.print_ty(inner));
                    T010::LabelBeforeFallback { inner }.into()
                } else if *found == Ty::NUMBER
                && *expected == Ty::STRING
                // Only where the other side is written out: a `??` in a chain may still give `null`.
                && let Expr::Binary { rhs, .. } = self.body.exprs[whole]
                && matches!(self.body.exprs[rhs], Expr::Lit(_))
                {
                    let value = self.quote(whole);
                    T010::NumberForTextFallback { value }.into()
                } else {
                    let [found, expected] = [found, expected].map(|ty| Arg::Ty(self.print_ty(ty)));
                    T010::Mismatch { found, expected }.into()
                };
            self.emit_expr(left, message);
        } else {
            self.check_fit_and_record(left, &ty, &expected, FitSite::Normal);
        }
        ty
    }
}
