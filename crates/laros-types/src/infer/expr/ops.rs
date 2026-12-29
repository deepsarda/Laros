//! Unary and binary operator typing & narrowing generation for `==`, `!=`, `!`, `&&`, `||`, `??`.

use laros_diagnostics::messages::{T010, T011, T018};
use laros_diagnostics::{Arg, Message};
use laros_hir::{BinaryOp, Expr, ExprId, Literal, StdId, UnaryOp};

use crate::fits::{
    FitSite, NoEquality, apply_pii, as_async_ty, as_stream_ty, fit_each_other, holds_label,
    is_std_named, no_equality, peel_pii,
};
use crate::ty::{Prim, Ty, TypeDefId};

use super::super::InferCtx;
use super::super::narrow::{NarrowEnv, Narrowed, Narrowing};
use super::said_by;
use super::units::{error_of_currencies, has_negative};

impl InferCtx<'_> {
    pub(in crate::infer::expr) fn type_unary(
        &mut self,
        expr_id: ExprId,
        op: UnaryOp,
        operand: ExprId,
        _expected: Option<&Ty>,
    ) -> Ty {
        match op {
            UnaryOp::Not => {
                let op_ty = self.type_expr(operand, Some(&Ty::Prim(Prim::Boolean)));
                let op_r = self.unifier.resolve_deep(&op_ty);
                let (peeled, is_pii) = peel_pii(&op_r);
                if !peeled.contains_unknown() && !matches!(peeled, Ty::Prim(Prim::Boolean)) {
                    self.emit_expr(
                        operand,
                        T011::LogicNotBool {
                            op: "!",
                            found: Arg::Ty(self.print_ty(peeled)),
                        },
                    );
                }
                if let Some(n) = self.narrowings.get(&operand).cloned() {
                    self.narrowings.insert(expr_id, n.negate());
                }
                apply_pii(Ty::Prim(Prim::Boolean), is_pii)
            }
            UnaryOp::Neg => {
                let op_ty = self.type_expr(operand, Some(&Ty::Prim(Prim::Number)));
                let op_r = self.unifier.resolve_deep(&op_ty);
                let (peeled, is_pii) = peel_pii(&op_r);
                if peeled.contains_unknown() {
                    return Ty::Unknown;
                }
                if !has_negative(peeled) {
                    self.emit_expr(
                        operand,
                        T011::Arithmetic {
                            op: "-",
                            found: Arg::Ty(self.print_ty(peeled)),
                        },
                    );
                    return Ty::Unknown;
                }
                apply_pii(op_ty, is_pii)
            }
            UnaryOp::Await => {
                if !self.scope.in_derived_init {
                    self.emit_expr(expr_id, T018::AwaitNotInDerived {});
                }
                let op_ty = self.type_expr(operand, None);
                let resolved = self.unifier.resolve_deep(&op_ty);
                if resolved.contains_unknown() {
                    return Ty::Unknown;
                }
                if let Some(done_ty) = as_async_ty(&resolved) {
                    return done_ty.clone();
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

    /// Whether a side of `==` is read by the type of the other one: `"2026-10-03" == due` compares two dates.
    fn is_read_by_other_side(&self, side: ExprId) -> bool {
        let is_text = matches!(
            self.body.exprs[side],
            Expr::Lit(Literal::String(_)) | Expr::Str { .. }
        );
        is_text || !self.is_read_alone(side)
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
                let lt = self.type_expr(lhs, None);
                let rt = self.type_expr(rhs, None);
                let lr = self.unifier.resolve_deep(&lt);
                let rr = self.unifier.resolve_deep(&rt);
                if lr.contains_unknown() || rr.contains_unknown() {
                    return Ty::Unknown;
                }
                if let Some(message) = error_of_currencies(op, &lr, &rr) {
                    self.emit_expr(expr_id, message);
                    return Ty::Prim(Prim::Boolean);
                }
                let order = self.impl_of(&lr, &TypeDefId::Std(StdId::COMPARABLE));
                if order.is_none() || !fit_each_other(self.db, &lr, &rr) {
                    self.emit_expr(
                        expr_id,
                        T011::Comparison {
                            op: op.text(),
                            left: Arg::Ty(self.print_ty(&lr)),
                            right: Arg::Ty(self.print_ty(&rr)),
                        },
                    );
                }
                self.answer_of(&lr, &rr)
            }
            BinaryOp::Eq | BinaryOp::Ne => {
                let lhs_is_null = matches!(self.body.exprs[lhs], Expr::Null);
                let rhs_is_null = matches!(self.body.exprs[rhs], Expr::Null);
                if lhs_is_null && rhs_is_null {
                    self.emit_expr(lhs, T010::UnreadableNull {});
                    return Ty::Prim(Prim::Boolean);
                }
                let (lt, rt) = if rhs_is_null {
                    let lt = self.type_expr(lhs, None);
                    let lr = self.unifier.resolve_deep(&lt);
                    let rt = self.record_expr_ty(rhs, lr.clone());
                    (lt, rt)
                } else if lhs_is_null {
                    let rt = self.type_expr(rhs, None);
                    let rr = self.unifier.resolve_deep(&rt);
                    let lt = self.record_expr_ty(lhs, rr.clone());
                    (lt, rt)
                } else if self.is_read_by_other_side(lhs) && !self.is_read_by_other_side(rhs) {
                    let rt = self.type_expr(rhs, None);
                    let lt = self.type_expr(lhs, Some(&rt));
                    (lt, rt)
                } else {
                    let lt = self.type_expr(lhs, None);
                    let rt = self.type_expr(rhs, Some(&lt));
                    (lt, rt)
                };

                if lhs_is_null || rhs_is_null {
                    let other_ty = self
                        .unifier
                        .resolve_deep(if lhs_is_null { &rt } else { &lt });
                    if other_ty.contains_unknown() {
                        return Ty::Unknown;
                    }
                    if let Ty::Nullable(inner) = other_ty {
                        if let Some(place) = NarrowEnv::expr_place(
                            self.body,
                            self.res,
                            if lhs_is_null { rhs } else { lhs },
                        ) {
                            let non_null = Narrowed {
                                ty: inner.as_ref().clone(),
                                case: None,
                            };
                            let narrowing = if op == BinaryOp::Ne {
                                Narrowing {
                                    if_true: vec![(place, non_null)],
                                    if_false: Vec::new(),
                                }
                            } else {
                                Narrowing {
                                    if_true: Vec::new(),
                                    if_false: vec![(place, non_null)],
                                }
                            };
                            self.narrowings.insert(expr_id, narrowing);
                        }
                    } else if !other_ty.contains_var() {
                        self.emit_expr(
                            expr_id,
                            T011::Comparison {
                                op: op.text(),
                                left: Arg::Ty(if lhs_is_null {
                                    "null".into()
                                } else {
                                    self.print_ty(&other_ty)
                                }),
                                right: Arg::Ty(if rhs_is_null {
                                    "null".into()
                                } else {
                                    self.print_ty(&other_ty)
                                }),
                            },
                        );
                    }
                } else {
                    let lr = self.unifier.resolve_deep(&lt);
                    let rr = self.unifier.resolve_deep(&rt);
                    if lr.contains_unknown() || rr.contains_unknown() {
                        return Ty::Unknown;
                    }
                    if let Some(message) = error_of_currencies(op, &lr, &rr) {
                        self.emit_expr(expr_id, message);
                    } else if !fit_each_other(self.db, &lr, &rr) {
                        self.emit_expr(
                            expr_id,
                            T011::Comparison {
                                op: op.text(),
                                left: Arg::Ty(self.print_ty(&lr)),
                                right: Arg::Ty(self.print_ty(&rr)),
                            },
                        );
                    } else if let Some(message) = self.error_of_equality(op, &lr, &rr) {
                        self.emit_expr(expr_id, message);
                    }
                    return self.answer_of(&lr, &rr);
                }
                // The `null` stands outside a label (Types → Labels, rule 7).
                Ty::Prim(Prim::Boolean)
            }
            BinaryOp::And | BinaryOp::Or => {
                let lt = self.type_expr(lhs, Some(&Ty::Prim(Prim::Boolean)));
                let lr = self.unifier.resolve_deep(&lt);
                let (lp, lp_pii) = peel_pii(&lr);
                if !lp.contains_unknown() && !matches!(lp, Ty::Prim(Prim::Boolean)) {
                    self.emit_expr(
                        lhs,
                        T011::LogicNotBool {
                            op: op.text(),
                            found: Arg::Ty(self.print_ty(lp)),
                        },
                    );
                }
                let lhs_narrow = self.narrowings.get(&lhs).cloned().unwrap_or_default();
                let saved = self.narrow.clone();
                if op == BinaryOp::And {
                    self.narrow_by(&lhs_narrow.if_true);
                } else {
                    self.narrow_by(&lhs_narrow.if_false);
                }
                let rt = self.type_expr(rhs, Some(&Ty::Prim(Prim::Boolean)));
                self.narrow = saved;
                let rr = self.unifier.resolve_deep(&rt);
                let (rp, rp_pii) = peel_pii(&rr);
                if !rp.contains_unknown() && !matches!(rp, Ty::Prim(Prim::Boolean)) {
                    self.emit_expr(
                        rhs,
                        T011::LogicNotBool {
                            op: op.text(),
                            found: Arg::Ty(self.print_ty(rp)),
                        },
                    );
                }
                let rhs_narrow = self.narrowings.get(&rhs).cloned().unwrap_or_default();
                let combined = if op == BinaryOp::And {
                    Narrowing::and(self.db, lhs_narrow, rhs_narrow)
                } else {
                    Narrowing::or(self.db, lhs_narrow, rhs_narrow)
                };
                self.narrowings.insert(expr_id, combined);
                apply_pii(Ty::Prim(Prim::Boolean), lp_pii || rp_pii)
            }
            BinaryOp::Nullish => {
                // Propagate `expected?` to `lhs` so chained `a ?? b ?? "default"` and
                // `string? x = a ?? b` both type cleanly, check mismatches, and record
                // rule-9 conversions (including `behind_null: true` on `lhs`).
                if let Some(exp) = said_by(expected) {
                    let lhs_exp = Ty::nullable(exp.clone());
                    let _ = self.check_expr(lhs, &lhs_exp, FitSite::Normal);
                    let _ = self.check_expr(rhs, exp, FitSite::Normal);
                    return exp.clone();
                }

                let lt = self.type_expr(lhs, None);
                let lr = self.unifier.resolve_deep(&lt);
                let inner = if let Ty::Nullable(i) = lr {
                    i.as_ref().clone()
                } else {
                    lr
                };

                let by_the_left = (!self.is_read_alone(rhs)).then_some(&inner);
                let rt = self.type_expr(rhs, by_the_left);
                if inner.contains_unknown() {
                    return rt;
                }
                match self.join_with_unify(&[inner, rt], FitSite::Normal) {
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
            BinaryOp::Invalid => {
                let _ = self.type_expr(lhs, None);
                let _ = self.type_expr(rhs, None);
                Ty::Unknown
            }
        }
    }

    /// What comparing a `left` with a `right` gives.
    fn answer_of(&self, left: &Ty, right: &Ty) -> Ty {
        let is_labeled = [left, right]
            .into_iter()
            .any(|side| holds_label(self.db, side));
        apply_pii(Ty::Prim(Prim::Boolean), is_labeled)
    }

    /// The error for `==` or `!=` between a `left` and a `right` where a part of one can't be compared.
    fn error_of_equality(&self, op: BinaryOp, left: &Ty, right: &Ty) -> Option<Message> {
        let mut sides = [left, right].into_iter();
        let op = op.text();
        let print = |ty: &Ty| Arg::Ty(self.print_ty(ty));
        let message = match sides.find_map(|ty| no_equality(self.db, ty))? {
            NoEquality::Param(param) => T011::EqualsTypeParam {
                op,
                param: print(&param),
            }
            .into(),
            NoEquality::Whole(ty) => T011::EqualsNever {
                op,
                what: if matches!(ty, Ty::Fn(_)) {
                    "functions".to_owned()
                } else {
                    format!("`{}` values", self.print_ty(&ty))
                },
            }
            .into(),
            NoEquality::Field { of, field, holds } => T011::EqualsInside {
                op,
                ty: print(&of),
                field,
                inner: if matches!(holds, Ty::Fn(_)) {
                    "a function".to_owned()
                } else if is_std_named(&holds, "Markup") {
                    "markup".to_owned()
                } else {
                    format!("`{}`", self.print_ty(&holds))
                },
            }
            .into(),
        };
        Some(message)
    }
}
