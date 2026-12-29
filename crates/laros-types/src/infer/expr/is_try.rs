//! `is` type/case tests and postfix `?` operator checking.

use laros_base::{ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T012, T019};
use laros_hir::{BodyKind, Expr, ExprId, Resolution, StdId, TypeRefId};

use crate::decl::{DeclDb, TypeDeclKind, UnionMemberKind};
use crate::fits::{
    FitResult, FitSite, apply_pii, as_async_ty, as_result_ty, as_stream_ty, fits, peel_pii,
    std_adt_named,
};
use crate::ty::{Prim, Ty};

use super::super::InferCtx;
use super::super::call::Together;
use super::super::narrow::{NarrowEnv, Narrowed, Narrowing};
use super::super::result::{Conversion, PlainTrySite};
use super::said_by;

impl InferCtx<'_> {
    pub(in crate::infer::expr) fn type_is(
        &mut self,
        expr_id: ExprId,
        value: ExprId,
        target: TypeRefId,
    ) -> Ty {
        let val_ty = self.type_expr(value, None);
        let val_r = self.unifier.resolve_deep(&val_ty);
        let (tested, is_labeled) = peel_pii(&val_r);
        if !tested.contains_unknown() {
            self.check_is(expr_id, value, tested, target);
        }
        // What a test narrows keeps the label, and so does the answer (Types → Labels, rule 6).
        if let Some(narrowing) = self.narrowings.get_mut(&expr_id).filter(|_| is_labeled) {
            for (_, to) in narrowing.if_true.iter_mut().chain(&mut narrowing.if_false) {
                to.ty = apply_pii(to.ty.clone(), true);
            }
        }
        apply_pii(Ty::Prim(Prim::Boolean), is_labeled)
    }

    /// Checks whether `value`, of the type `val_r`, may be tested for `target`, and notes what the test narrows.
    fn check_is(&mut self, expr_id: ExprId, value: ExprId, val_r: &Ty, target: TypeRefId) {
        // Check `a is b` where `b` resolved to a local value instead of a type or union case.
        if let Some(Resolution::Local(_)) = self.res.type_resolutions.get(target) {
            let name = match &self.body.types[target] {
                laros_hir::TypeRef::Named { path, .. } => {
                    path.segments.last().cloned().unwrap_or_else(Name::missing)
                }
                laros_hir::TypeRef::Nullable(_)
                | laros_hir::TypeRef::Function { .. }
                | laros_hir::TypeRef::Missing => Name::missing(),
            };
            self.emit_expr(expr_id, T012::ValueOnRight { name });
            return;
        }

        let place = NarrowEnv::expr_place(self.body, self.res, value);

        // Case 1: `T?` tested against exact `T` (never an unrelated supertype).
        if let Ty::Nullable(inner) = val_r {
            let target_ty = self.lower_type_ref(target);
            if !target_ty.contains_unknown() {
                if &target_ty == inner.as_ref() {
                    if let Some(p) = place {
                        self.narrowings.insert(
                            expr_id,
                            Narrowing {
                                if_true: vec![(
                                    p,
                                    Narrowed {
                                        ty: inner.as_ref().clone(),
                                        case: None,
                                    },
                                )],
                                if_false: Vec::new(),
                            },
                        );
                    }
                } else {
                    self.emit_expr(
                        expr_id,
                        T012::NotMember {
                            target: Arg::Ty(self.print_ty(&target_ty)),
                            found: Arg::Ty(self.print_ty(val_r)),
                        },
                    );
                }
            }
            return;
        }

        // `Currency`, the union of all currencies, against one of them.
        if let Ty::Adt(adt) = val_r
            && adt.def.is_std(StdId::CURRENCY)
            && let Some(name) = self.member_name_of_type_ref(target)
        {
            if let Some((_, ty, _)) = self.lookup_union_member(&adt.def, &[], name) {
                let if_true = place.map(|place| (place, Narrowed { ty, case: None }));
                self.narrowings.insert(
                    expr_id,
                    Narrowing {
                        if_true: if_true.into_iter().collect(),
                        if_false: Vec::new(),
                    },
                );
            } else {
                let message = self.not_a_member(name, val_r);
                self.emit_expr(expr_id, message);
            }
            return;
        }

        // Case 2: Union tested against a member type or new case.
        if self.is_declared_union(val_r)
            && let Ty::Adt(adt) = val_r
            && let Some(key) = adt.def.key()
            && let Some(decl) = self.db.type_decl(key)
            && let TypeDeclKind::Union { members, .. } = &decl.kind
        {
            let Some(tname) = self.member_name_of_type_ref(target) else {
                let target_ty = self.lower_type_ref(target);
                if !target_ty.contains_unknown() {
                    self.emit_expr(
                        expr_id,
                        T012::NotMember {
                            target: Arg::Ty(self.print_ty(&target_ty)),
                            found: Arg::Ty(self.print_ty(val_r)),
                        },
                    );
                }
                return;
            };
            if let Some((idx, _)) = members.iter().enumerate().find(|(_, m)| {
                matches!(&m.kind, UnionMemberKind::NewCase { name, .. } if name.as_str() == tname)
            }) {
                if let Some(p) = place {
                    let if_true = vec![(
                        p.clone(),
                        Narrowed {
                            ty: val_r.clone(),
                            case: Some(idx),
                        },
                    )];
                    let if_false = if members.len() == 2 {
                        let other = &members[1 - idx];
                        match &other.kind {
                            UnionMemberKind::NewCase { .. } => vec![(
                                p,
                                Narrowed {
                                    ty: val_r.clone(),
                                    case: Some(1 - idx),
                                },
                            )],
                            UnionMemberKind::TypeCase { ty } => vec![(
                                p,
                                Narrowed {
                                    ty: ty.subst_params(&adt.args),
                                    case: None,
                                },
                            )],
                        }
                    } else {
                        Vec::new()
                    };
                    self.narrowings
                        .insert(expr_id, Narrowing { if_true, if_false });
                }
                return;
            }

            let is_no_case = matches!(
                self.res.type_resolutions.get(target),
                Some(Resolution::CaseWaiting)
            );
            if is_no_case && !self.has_lost_part(val_r) {
                let message = self.not_a_member(tname, val_r);
                self.emit_expr(expr_id, message);
            }
            let target_ty = self.lower_type_ref(target);
            if !target_ty.contains_unknown() {
                if matches!(
                    fits(self.db, &target_ty, val_r, FitSite::Normal),
                    FitResult::IntoUnion(ref path) if !path.is_empty()
                ) {
                    if let Some(p) = place {
                        let if_true = vec![(
                            p.clone(),
                            Narrowed {
                                ty: target_ty.clone(),
                                case: None,
                            },
                        )];
                        let if_false = if members.len() == 2 {
                            let matched_idx = members.iter().position(|m| {
                                matches!(&m.kind, UnionMemberKind::TypeCase { ty } if ty.subst_params(&adt.args) == target_ty)
                            });
                            if let Some(midx) = matched_idx {
                                let other = &members[1 - midx];
                                match &other.kind {
                                    UnionMemberKind::TypeCase { ty } => vec![(
                                        p,
                                        Narrowed {
                                            ty: ty.subst_params(&adt.args),
                                            case: None,
                                        },
                                    )],
                                    UnionMemberKind::NewCase { .. } => vec![(
                                        p,
                                        Narrowed {
                                            ty: val_r.clone(),
                                            case: Some(1 - midx),
                                        },
                                    )],
                                }
                            } else {
                                Vec::new()
                            }
                        } else {
                            Vec::new()
                        };
                        self.narrowings
                            .insert(expr_id, Narrowing { if_true, if_false });
                    }
                } else {
                    let message = self.not_a_member(&self.print_ty(&target_ty), val_r);
                    self.emit_expr(expr_id, message);
                }
            }
            return;
        }

        // Case 3: Package class `instanceof` test.
        if matches!(val_r, Ty::Package(_) | Ty::JsValue) {
            return;
        }

        // A test before this one may have said it all, as in `item is Todo || item is Tag`. It takes nothing away
        // that `is` may ask, so this one asks the declared type, and learns nothing new.
        if let Some((place, tested)) = place.and_then(|place| self.narrow.take(&place)) {
            let _ = self.type_is(expr_id, value, target);
            self.narrowings.remove(&expr_id);
            self.narrow.apply(place, tested);
            return;
        }

        self.emit_expr(
            expr_id,
            T012::NotTestable {
                found: Arg::Ty(self.print_ty(val_r)),
            },
        );
    }

    /// Types `operand?`. What a call gives says what its `?` may pass on, also where members and methods
    /// stand between the two: `listNotes().length?` (Errors → The ? operator).
    pub(in crate::infer::expr) fn type_try(
        &mut self,
        expr_id: ExprId,
        operand: ExprId,
        expected: Option<&Ty>,
    ) -> Ty {
        if let Some(Together::Settled(held)) = &self.scope.together
            && held.contains(&expr_id)
        {
            self.emit_expr(expr_id, T019::InSettled {});
            self.type_expr(operand, None);
            return Ty::Unknown;
        }
        let op_expected = self.left_by_try().returns.as_ref().and_then(|encl| {
            let (_, encl_err) = as_result_ty(encl)?;
            let ok_ty = said_by(expected)
                .cloned()
                .unwrap_or_else(|| Ty::Var(self.unifier.fresh()));
            Some(std_adt_named("Result", [ok_ty, encl_err.clone()]))
        });
        let op_ty = self.type_expr(operand, op_expected.as_ref());
        let op_r = self.unifier.resolve_deep(&op_ty);
        if op_r.contains_unknown() {
            return Ty::Unknown;
        }

        let (value, null_skips_it) = self.start_of_step(operand, op_r.clone(), false);
        if let Some((ok, err)) = as_result_ty(&value) {
            let ok = self.check_result_try(expr_id, ok.clone(), err.clone());
            return self.end_of_step(expr_id, ok, null_skips_it);
        }
        if self.may_fail(operand) {
            self.plain_try_sites.push(PlainTrySite {
                try_expr: expr_id,
                operand_expr: operand,
                value_ty: value.clone(),
            });
            return self.end_of_step(expr_id, value, null_skips_it);
        }
        if let Some((_, err)) = as_stream_ty(&op_r)
            && self.scope.kind != BodyKind::Lifetime
        {
            // `for (Chunk c of chunks?)`: the stream stays, and its error leaves the function.
            let err = err.clone();
            return self.check_result_try(expr_id, op_r, err);
        }

        let is_live = as_async_ty(&op_r).is_some() || as_stream_ty(&op_r).is_some();
        let is_field = matches!(self.body.exprs[operand], Expr::Field { .. });
        if is_live {
            self.emit_expr(expr_id, T019::OnAsync {});
        } else if is_field {
            self.emit_expr(expr_id, T019::OnField {});
        } else if self.is_async_all(operand) {
            self.emit_expr(expr_id, T019::BehindAll {});
        } else if let Ty::Nullable(inner) = &op_r {
            let inner = Arg::Ty(self.print_ty(inner));
            self.emit_expr(expr_id, T019::OnNullable { inner });
        } else {
            let found = Arg::Ty(self.print_ty(&op_r));
            self.emit_expr(expr_id, T019::OnPlainValue { found });
        }
        Ty::Unknown
    }

    fn check_result_try(&mut self, expr_id: ExprId, ok: Ty, err: Ty) -> Ty {
        let left = self.left_by_try();
        if left.is_lambda && said_by(left.returns.as_ref()).is_none() {
            self.scope.lambda_result_err = Some(err);
            return ok;
        }

        let Some(enclosing_ret) = left.returns else {
            if self.item.kind == ItemKind::Test {
                self.emit_expr(expr_id, T019::InTest {});
            } else {
                self.emit_expr(expr_id, T019::OutsideResultFn {});
            }
            return ok;
        };
        if enclosing_ret.contains_unknown() {
            return ok;
        }
        let Some((_, expected_err)) = as_result_ty(&enclosing_ret) else {
            // `sent.orUnavailable("…")?` returns no `Err`. What it passes on is the platform's.
            if err != Ty::Never || self.scope.kind != BodyKind::WaitedCalls {
                self.emit_expr(expr_id, T019::OutsideResultFn {});
            }
            return ok;
        };

        if err.contains_var() || expected_err.contains_var() {
            self.unifier.solve_vars(&err, expected_err);
        }
        let err_r = self.unifier.resolve_deep(&err);
        let exp_r = self.unifier.resolve_deep(expected_err);
        if !err_r.contains_unknown()
            && !exp_r.contains_unknown()
            && !matches!(err_r, Ty::Var(_))
            && !matches!(exp_r, Ty::Var(_))
        {
            match fits(self.db, &err_r, &exp_r, FitSite::Normal) {
                FitResult::IntoUnion(path) => {
                    self.error_conversions.insert(
                        expr_id,
                        Conversion {
                            path,
                            behind_null: false,
                        },
                    );
                }
                FitResult::Mismatch => {
                    self.emit_expr(
                        expr_id,
                        T019::ErrMismatch {
                            found: Arg::Ty(self.print_ty(&err_r)),
                            expected: Arg::Ty(self.print_ty(&exp_r)),
                        },
                    );
                }
                FitResult::Exact | FitResult::Narrowed | FitResult::Unknown => {}
            }
        }
        ok
    }
}
