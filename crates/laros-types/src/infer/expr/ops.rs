//! Unary and binary operator typing & narrowing generation for `==`, `!=`, `!`, `&&`, `||`, `??`.

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T011, T018};
use laros_hir::{BinaryOp, Expr, ExprId, UnaryOp};

use crate::fits::{
    FitSite, apply_pii, as_async_ty, implements_comparable, peel_pii, supports_equality,
};
use crate::ty::{Prim, Ty, TypeDefId};

use super::super::InferCtx;
use super::super::narrow::{NarrowEnv, Narrowed, Narrowing};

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
                if !matches!(peeled, Ty::Prim(Prim::Number)) {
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
                let lt = self.type_expr(lhs, None);
                let rt = self.type_expr(rhs, None);
                let lr = self.unifier.resolve_deep(&lt);
                let rr = self.unifier.resolve_deep(&rt);
                let (lp, lp_pii) = peel_pii(&lr);
                let (rp, rp_pii) = peel_pii(&rr);
                let lp = lp.clone();
                let rp = rp.clone();

                if op == BinaryOp::Add
                    && (matches!(lp, Ty::Prim(Prim::String))
                        || matches!(rp, Ty::Prim(Prim::String)))
                {
                    self.emit_expr(expr_id, T011::StringPlus {});
                    return Ty::Unknown;
                }

                let op_str = match op {
                    BinaryOp::Add => "+",
                    BinaryOp::Sub => "-",
                    BinaryOp::Mul => "*",
                    BinaryOp::Div => "/",
                    BinaryOp::Rem => "%",
                    BinaryOp::Lt
                    | BinaryOp::Le
                    | BinaryOp::Gt
                    | BinaryOp::Ge
                    | BinaryOp::Eq
                    | BinaryOp::Ne
                    | BinaryOp::And
                    | BinaryOp::Or
                    | BinaryOp::Nullish
                    | BinaryOp::Invalid => unreachable!(),
                };
                let lhs_bad = !lp.contains_unknown() && !is_arithmetic_ty(&lp);
                if lhs_bad {
                    self.emit_expr(
                        lhs,
                        T011::Arithmetic {
                            op: op_str,
                            found: Arg::Ty(self.print_ty(&lp)),
                        },
                    );
                }
                let rhs_bad = !rp.contains_unknown() && !is_arithmetic_ty(&rp);
                if rhs_bad {
                    self.emit_expr(
                        rhs,
                        T011::Arithmetic {
                            op: op_str,
                            found: Arg::Ty(self.print_ty(&rp)),
                        },
                    );
                }
                if lhs_bad || rhs_bad || lp.contains_unknown() || rp.contains_unknown() {
                    return Ty::Unknown;
                }
                let out = if matches!(lp, Ty::Prim(Prim::Number)) {
                    Ty::Prim(Prim::Number)
                } else {
                    lp
                };
                apply_pii(out, lp_pii || rp_pii)
            }
            BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                let lt = self.type_expr(lhs, None);
                let rt = self.type_expr(rhs, None);
                let lr = self.unifier.resolve_deep(&lt);
                let rr = self.unifier.resolve_deep(&rt);
                if lr.contains_unknown() || rr.contains_unknown() {
                    return Ty::Unknown;
                }
                let op_str = match op {
                    BinaryOp::Lt => "<",
                    BinaryOp::Le => "<=",
                    BinaryOp::Gt => ">",
                    BinaryOp::Ge => ">=",
                    BinaryOp::Mul
                    | BinaryOp::Div
                    | BinaryOp::Rem
                    | BinaryOp::Add
                    | BinaryOp::Sub
                    | BinaryOp::Eq
                    | BinaryOp::Ne
                    | BinaryOp::And
                    | BinaryOp::Or
                    | BinaryOp::Nullish
                    | BinaryOp::Invalid => unreachable!(),
                };
                if !implements_comparable(self.db, &lr) || !supports_equality(self.db, &lr, &rr) {
                    self.emit_expr(
                        expr_id,
                        T011::Comparison {
                            op: op_str,
                            left: Arg::Ty(self.print_ty(&lr)),
                            right: Arg::Ty(self.print_ty(&rr)),
                        },
                    );
                }
                Ty::Prim(Prim::Boolean)
            }
            BinaryOp::Eq | BinaryOp::Ne => {
                let op_str = if op == BinaryOp::Eq { "==" } else { "!=" };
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
                                op: op_str,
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
                    if !supports_equality(self.db, &lr, &rr) {
                        self.emit_expr(
                            expr_id,
                            T011::Comparison {
                                op: op_str,
                                left: Arg::Ty(self.print_ty(&lr)),
                                right: Arg::Ty(self.print_ty(&rr)),
                            },
                        );
                    }
                }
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
                            op: if op == BinaryOp::And { "&&" } else { "||" },
                            found: Arg::Ty(self.print_ty(lp)),
                        },
                    );
                }
                let lhs_narrow = self.narrowings.get(&lhs).cloned().unwrap_or_default();
                let saved = self.narrow.clone();
                if op == BinaryOp::And {
                    self.narrow.apply(&lhs_narrow.if_true);
                } else {
                    self.narrow.apply(&lhs_narrow.if_false);
                }
                let rt = self.type_expr(rhs, Some(&Ty::Prim(Prim::Boolean)));
                self.narrow = saved;
                let rr = self.unifier.resolve_deep(&rt);
                let (rp, rp_pii) = peel_pii(&rr);
                if !rp.contains_unknown() && !matches!(rp, Ty::Prim(Prim::Boolean)) {
                    self.emit_expr(
                        rhs,
                        T011::LogicNotBool {
                            op: if op == BinaryOp::And { "&&" } else { "||" },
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
                if let Some(exp) = expected {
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

                let rt = self.type_expr(rhs, None);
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
}

fn is_arithmetic_ty(ty: &Ty) -> bool {
    match ty {
        Ty::Prim(Prim::Number) | Ty::Never => true,
        Ty::Adt(adt) => matches!(
            adt.def,
            TypeDefId::Std(id) if matches!(id.name(), "Duration" | "Money" | "Percent" | "Size")
        ),
        Ty::Prim(Prim::String | Prim::Boolean)
        | Ty::Void
        | Ty::Unknown
        | Ty::JsValue
        | Ty::SelfTy
        | Ty::Param(_)
        | Ty::Var(_)
        | Ty::Package(_)
        | Ty::CatchErr(_)
        | Ty::Nullable(_)
        | Ty::Fn(_)
        | Ty::Pii(_)
        | Ty::Owned(_) => false,
    }
}
