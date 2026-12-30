//! Comparing two values: `==`, `!=`, `<` and the like, and the test for `null`, which narrows a place.

use laros_diagnostics::messages::{T010, T011};
use laros_diagnostics::{Arg, Message};
use laros_hir::{BinaryOp, Expr, ExprId, Literal, StdId};

use crate::fits::{Part, apply_pii, fit_each_other, holds_label, no_equality, one_of};
use crate::ty::{Ty, TypeDefId};

use super::super::InferCtx;
use super::super::narrow::{NarrowEnv, Narrowed, Narrowing};
use super::units::error_of_currencies;

impl InferCtx<'_> {
    /// Types `==` and `!=`. A side that can't say its own type takes the other one's.
    pub(super) fn type_equality(
        &mut self,
        expr_id: ExprId,
        op: BinaryOp,
        lhs: ExprId,
        rhs: ExprId,
    ) -> Ty {
        let is_null = |side: ExprId| matches!(self.body.exprs[side], Expr::Null);
        match (is_null(lhs), is_null(rhs)) {
            (true, true) => {
                self.emit_expr(lhs, T010::UnreadableNull {});
                Ty::BOOLEAN
            }
            (true, false) => self.type_null_test(expr_id, op, lhs, rhs),
            (false, true) => self.type_null_test(expr_id, op, rhs, lhs),
            (false, false) => {
                let (left, right) =
                    if self.is_read_by_other_side(lhs) && !self.is_read_by_other_side(rhs) {
                        let right = self.type_expr(rhs, None);
                        (self.type_expr(lhs, Some(&right)), right)
                    } else {
                        let left = self.type_expr(lhs, None);
                        let right = self.type_expr(rhs, Some(&left));
                        (left, right)
                    };
                self.type_comparison(expr_id, op, (lhs, &left), (rhs, &right))
            }
        }
    }

    /// Whether a side of `==` is read by the type of the other one: `"2026-10-03" == due` compares two dates.
    fn is_read_by_other_side(&self, side: ExprId) -> bool {
        let is_text = matches!(
            self.body.exprs[side],
            Expr::Lit(Literal::String(_)) | Expr::Str { .. }
        );
        is_text || !self.is_read_alone(side)
    }

    /// Types a test of `other` for `null`, and notes what it says about a place. It gives a plain `boolean`, since
    /// the `null` stands outside a label (Types → Labels, rule 7).
    fn type_null_test(&mut self, expr_id: ExprId, op: BinaryOp, null: ExprId, other: ExprId) -> Ty {
        let ty = self.type_expr(other, None);
        let ty = self.unifier.resolve_deep(&ty);
        self.record_expr_ty(null, ty.clone());
        if ty.contains_unknown() {
            return Ty::Unknown;
        }
        if let Ty::Nullable(value) = ty {
            if let Some(place) = NarrowEnv::expr_place(self.body, self.res, other) {
                let ty = value.as_ref().clone();
                let is_there = Narrowing {
                    if_true: vec![(place, Narrowed { ty, case: None })],
                    if_false: Vec::new(),
                };
                let narrowing = if op == BinaryOp::Ne {
                    is_there
                } else {
                    is_there.negate()
                };
                self.types.narrowings.insert(expr_id, narrowing);
            }
        } else if !ty.contains_var() {
            let may_be_null = |_: &Self, value: &Ty| matches!(value, Ty::Nullable(_));
            if let Some(message) = self.held_inside(&ty, may_be_null) {
                self.emit_expr(other, message);
            } else {
                let expected = Arg::Ty(self.print_ty(&ty));
                self.emit_expr(null, T010::NullNotTaken { expected });
            }
        }
        Ty::BOOLEAN
    }

    /// The type of `left op right`, whose sides have these types: a `boolean`, with a label if one of them holds one.
    /// Gives two that can't be compared their error.
    pub(super) fn type_comparison(
        &mut self,
        expr_id: ExprId,
        op: BinaryOp,
        left: (ExprId, &Ty),
        right: (ExprId, &Ty),
    ) -> Ty {
        let (lhs, left) = (left.0, self.unifier.resolve_deep(left.1));
        let (rhs, right) = (right.0, self.unifier.resolve_deep(right.1));
        if left.contains_unknown() || right.contains_unknown() {
            return Ty::Unknown;
        }
        let tests_equality = matches!(op, BinaryOp::Eq | BinaryOp::Ne);
        let compares = |this: &Self, left: &Ty, right: &Ty| {
            let has_order = |ty| {
                let order = this.impl_of(ty, &TypeDefId::Std(StdId::COMPARABLE));
                order.is_some()
            };
            (tests_equality || (has_order(left) && has_order(right)))
                && fit_each_other(this.db, left, right)
        };
        if let Some(message) = error_of_currencies(op, &left, &right) {
            self.emit_expr(expr_id, message);
        } else if !compares(self, &left, &right) {
            self.emit_comparison(expr_id, op, (lhs, &left), (rhs, &right), compares);
        } else if tests_equality && let Some(message) = self.error_of_equality(op, &left, &right) {
            self.emit_expr(expr_id, message);
        }
        let is_labeled = holds_label(self.db, &left) || holds_label(self.db, &right);
        apply_pii(Ty::BOOLEAN, is_labeled)
    }

    /// The error for `==` or `!=` between a `left` and a `right` where a part of one can't be compared.
    fn error_of_equality(&self, op: BinaryOp, left: &Ty, right: &Ty) -> Option<Message> {
        let mut sides = [left, right].into_iter();
        let op = op.text();
        let print = |ty: &Ty| self.print_ty(ty);
        let found = sides.find_map(|ty| no_equality(self.db, ty))?;
        let message = match &found {
            Part::Param(param) => T011::EqualsTypeParam {
                op,
                param: Arg::Ty(print(param)),
            }
            .into(),
            Part::Whole(_) => T011::EqualsNever {
                op,
                what: found.what(print),
            }
            .into(),
            Part::Field { of, field, holds } => T011::EqualsInside {
                op,
                ty: Arg::Ty(print(of)),
                field: field.clone(),
                inner: one_of(holds, print),
            }
            .into(),
        };
        Some(message)
    }
}
