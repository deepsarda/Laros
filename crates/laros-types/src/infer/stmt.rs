//! Statement and block checking: `mut`/record-field assignments, pre-loop narrowing invalidation,
//! unused values / dropped `Result`, implicit return, `break`/`continue`/`return`, `for` loops,
//! `setup` statements, and nested functions.

use std::collections::BTreeSet;

use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T011, T016, T017, T018, T020, T021};
use laros_hir::{
    BlockId, BlockRole, ElseBranch, Expr, ExprId, Resolution, Stmt, StmtId, ValueKind,
};

use crate::fits::{FitSite, is_result_ty, peel_pii, std_adt_named};
use crate::ty::{Prim, Ty};

use super::InferCtx;
use super::narrow::{
    NarrowLifetime, collect_assigned_locals_resolved, collect_assigned_stmt_resolved,
};

impl InferCtx<'_> {
    pub(super) fn check_block(&mut self, block_id: BlockId, expected: Option<&Ty>) -> Ty {
        let block = self.body.blocks[block_id].clone();
        let len = block.stmts.len();
        let mut last_ty = Ty::Void;

        for (idx, stmt_id) in block.stmts.into_iter().enumerate() {
            let is_last = idx + 1 == len;
            let stmt_is_used =
                is_last && matches!(block.role, BlockRole::Value | BlockRole::Lambda);
            let stmt_expected = if stmt_is_used { expected } else { None };
            let ty = self.check_stmt_inner(stmt_id, stmt_expected, stmt_is_used);
            if is_last {
                last_ty = ty;
            }
        }

        if block.role == BlockRole::Markup {
            std_adt_named("Markup", [])
        } else {
            last_ty
        }
    }

    pub(super) fn check_setup_block(&mut self, block_id: BlockId) {
        let stmts = self.body.blocks[block_id].stmts.clone();
        for stmt_id in stmts {
            match self.body.stmts[stmt_id].clone() {
                Stmt::Assign { target, value, .. } => {
                    let t_ty = self.type_expr(target, None);
                    let _ = self.check_expr(value, &t_ty, FitSite::Normal);
                }
                Stmt::Expr(expr_id) => {
                    let ty = self.type_expr(expr_id, None);
                    let resolved = self.unifier.resolve_deep(&ty);
                    if !resolved.contains_unknown() && !matches!(resolved, Ty::Void | Ty::Never) {
                        self.emit_stmt(
                            stmt_id,
                            T021::SetupReturnType {
                                found: Arg::Ty(self.print_ty(&resolved)),
                            },
                        );
                    }
                }
                Stmt::Value { .. }
                | Stmt::Ref { .. }
                | Stmt::Mount { .. }
                | Stmt::Effect { .. }
                | Stmt::Function(_)
                | Stmt::If { .. }
                | Stmt::For { .. }
                | Stmt::While { .. }
                | Stmt::Return(_)
                | Stmt::Break
                | Stmt::Continue
                | Stmt::AfterResponse(_)
                | Stmt::Markup(_)
                | Stmt::Head(_)
                | Stmt::Style(_)
                | Stmt::Assert(_)
                | Stmt::Mock { .. }
                | Stmt::Provide(_)
                | Stmt::Setting { .. }
                | Stmt::EnvDefault { .. }
                | Stmt::Catch { .. }
                | Stmt::Refused(_)
                | Stmt::Missing => {
                    let _ = self.check_stmt(stmt_id, None);
                }
            }
        }
    }

    pub(super) fn check_stmt(&mut self, stmt_id: StmtId, expected: Option<&Ty>) -> Ty {
        self.check_stmt_inner(stmt_id, expected, expected.is_some())
    }

    fn check_stmt_inner(&mut self, stmt_id: StmtId, expected: Option<&Ty>, is_used: bool) -> Ty {
        laros_base::maybe_grow(|| {
            let stmt = self.body.stmts[stmt_id].clone();
            match stmt {
                Stmt::Value {
                    kind,
                    ty,
                    local,
                    init,
                    ..
                } => {
                    let lowered = self.lower_type_ref(ty);
                    if matches!(
                        kind,
                        ValueKind::Mut | ValueKind::UrlMut | ValueKind::LocalMut
                    ) {
                        self.local_mut.insert(local);
                    }
                    let lifetime = match kind {
                        ValueKind::Const => NarrowLifetime::Immutable,
                        ValueKind::Mut => {
                            if self.scope.in_component {
                                NarrowLifetime::Reactive
                            } else {
                                NarrowLifetime::FunctionMut
                            }
                        }
                        ValueKind::Derived
                        | ValueKind::Source
                        | ValueKind::UrlMut
                        | ValueKind::LocalMut => NarrowLifetime::Reactive,
                    };
                    self.local_lifetime.insert(local, lifetime);
                    self.local_ty.insert(local, lowered.clone());

                    if let Some(init_expr) = init {
                        let saved_derived = std::mem::replace(
                            &mut self.scope.in_derived_init,
                            kind == ValueKind::Derived && self.scope.in_component,
                        );
                        let _ = self.check_expr(init_expr, &lowered, FitSite::Normal);
                        self.scope.in_derived_init = saved_derived;
                    }
                    Ty::Void
                }
                Stmt::Ref { ty, local } => {
                    let lowered = self.lower_type_ref(ty);
                    self.local_ty.insert(local, lowered);
                    self.local_lifetime.insert(local, NarrowLifetime::Reactive);
                    Ty::Void
                }
                Stmt::Mount {
                    ty,
                    local,
                    init,
                    cleanup,
                } => {
                    let lowered = self.lower_type_ref(ty);
                    self.local_ty.insert(local, lowered.clone());
                    self.local_lifetime.insert(local, NarrowLifetime::Reactive);
                    let _ = self.check_expr(init, &lowered, FitSite::Normal);
                    if let Some(cb) = cleanup {
                        let _ = self.with_closure_scope(None, false, false, |this| {
                            this.check_block(cb, None)
                        });
                    }
                    Ty::Void
                }
                Stmt::Effect { block, cleanup } => {
                    let _ = self.with_closure_scope(None, false, false, |this| {
                        let _ = this.check_block(block, None);
                        if let Some(cb) = cleanup {
                            let _ = this.check_block(cb, None);
                        }
                    });
                    Ty::Void
                }
                Stmt::Function(ib_id) => {
                    self.check_nested_function(stmt_id, ib_id);
                    Ty::Void
                }
                Stmt::Assign {
                    target,
                    op: _,
                    value,
                } => {
                    // Reject direct record field assignment (`user.name = "x"`).
                    if let Expr::Field { name, base, .. } = self.body.exprs[target].clone() {
                        let base_ty = self.type_expr(base, None);
                        let base_r = self.unifier.resolve_deep(&base_ty);
                        if !base_r.contains_unknown() {
                            self.emit_expr(target, T016::RecordFieldAssign { field: name });
                        }
                        let _ = self.type_expr(value, None);
                        return Ty::Void;
                    }

                    // Check `mut` on target local and invalidate narrowing.
                    let target_ty = if let Some(Resolution::Local(local)) =
                        self.res.expr_resolutions.get(target)
                    {
                        if !self.local_mut.contains(local) {
                            let name = self.body.locals[*local].name.clone();
                            self.emit_expr(target, T016::NotMutable { name });
                        }
                        self.narrow.invalidate_local(*local);
                        self.local_ty.get(*local).cloned().unwrap_or(Ty::Unknown)
                    } else {
                        self.type_expr(target, None)
                    };

                    let _ = self.check_expr(value, &target_ty, FitSite::Normal);
                    Ty::Void
                }
                Stmt::Expr(expr_id) => {
                    let ty = self.type_expr(expr_id, expected);
                    if !is_used {
                        let resolved = self.unifier.resolve_deep(&ty);
                        if is_result_ty(&resolved) {
                            self.emit_expr(expr_id, T017::DroppedResult {});
                        } else if !resolved.contains_unknown()
                            && !matches!(resolved, Ty::Void | Ty::Never)
                            && !self.is_markup_position(expr_id)
                            && !self.scope.in_markup_or_init
                        {
                            self.emit_expr(
                                expr_id,
                                T017::UnusedValue {
                                    found: Arg::Ty(self.print_ty(&resolved)),
                                },
                            );
                        }
                    }
                    ty
                }
                Stmt::If {
                    cond,
                    then_block,
                    else_branch,
                } => self.check_if_stmt(cond, then_block, else_branch.as_ref(), expected),
                Stmt::For {
                    local,
                    ty,
                    items,
                    key,
                    body,
                } => self.check_for_stmt(stmt_id, local, ty, items, key, body),
                Stmt::While { cond, body } => self.check_while_stmt(cond, body),
                Stmt::Return(opt_val) => self.check_return_stmt(stmt_id, opt_val),
                Stmt::Break => {
                    if self.scope.in_loop == 0 {
                        self.emit_stmt(stmt_id, T018::BreakOutsideLoop {});
                    }
                    Ty::Never
                }
                Stmt::Continue => {
                    if self.scope.in_loop == 0 {
                        self.emit_stmt(stmt_id, T018::ContinueOutsideLoop {});
                    }
                    Ty::Never
                }
                Stmt::AfterResponse(b) => {
                    let _ = self
                        .with_closure_scope(None, false, false, |this| this.check_block(b, None));
                    Ty::Void
                }
                Stmt::Markup(elem_id) => self.check_element(elem_id),
                Stmt::Head(entries) => {
                    for entry in entries {
                        let _ = self.type_expr(entry.value(), None);
                    }
                    Ty::Void
                }
                Stmt::Style(_) | Stmt::Refused(_) | Stmt::Missing => Ty::Void,
                Stmt::Assert(e) => {
                    let ty = self.type_expr(e, Some(&Ty::Prim(Prim::Boolean)));
                    let r = self.unifier.resolve_deep(&ty);
                    let (p, _) = peel_pii(&r);
                    if !p.contains_unknown() && !matches!(p, Ty::Prim(Prim::Boolean)) {
                        self.emit_expr(
                            e,
                            T011::ConditionNotBool {
                                found: Arg::Ty(self.print_ty(p)),
                            },
                        );
                    }
                    Ty::Void
                }
                Stmt::Mock { target, value } => {
                    let t_ty = self.type_expr(target, None);
                    let _ = self.type_expr(value, Some(&t_ty));
                    Ty::Void
                }
                Stmt::Provide(e) => {
                    let _ = self.type_expr(e, None);
                    Ty::Void
                }
                Stmt::Setting { value, nested, .. } => {
                    if let Some(v) = value {
                        let _ = self.type_expr(v, None);
                    }
                    for n in nested {
                        let _ = self.check_stmt(n, None);
                    }
                    Ty::Void
                }
                Stmt::EnvDefault { value, .. } => {
                    let _ = self.type_expr(value, None);
                    Ty::Void
                }
                Stmt::Catch { block, .. } => {
                    let _ = self.check_block(block, None);
                    Ty::Void
                }
            }
        })
    }

    fn check_nested_function(&mut self, stmt_id: StmtId, ib_id: laros_hir::InnerBodyId) {
        let inner = self.body.inner[ib_id].clone();
        let mut param_tys = Vec::with_capacity(inner.params.len());
        for (local_id, ty_ref) in &inner.params {
            let pty = self.lower_type_ref(*ty_ref);
            self.local_ty.insert(*local_id, pty.clone());
            self.local_lifetime
                .insert(*local_id, NarrowLifetime::Immutable);
            param_tys.push(pty);
        }
        let ret_ty = inner
            .return_type
            .map_or(Ty::Void, |r| self.lower_type_ref(r));
        if let Some(fn_local) = inner.local {
            self.local_ty
                .insert(fn_local, Ty::func(param_tys, ret_ty.clone()));
            self.local_lifetime
                .insert(fn_local, NarrowLifetime::Immutable);
        }

        let (body_ty, _) = self.with_closure_scope(Some(ret_ty.clone()), false, false, |this| {
            this.check_block(inner.block, Some(&ret_ty))
        });

        if !matches!(ret_ty, Ty::Void | Ty::Unknown | Ty::Never)
            && !matches!(body_ty, Ty::Never | Ty::Unknown)
        {
            if let Some(last_e) = self.last_stmt_expr(inner.block) {
                self.check_fit_and_record(last_e, &body_ty, &ret_ty, FitSite::Normal);
            } else if inner.name.as_ref().is_some_and(|n| !n.is_missing()) {
                self.emit_stmt(
                    stmt_id,
                    T017::MissingReturn {
                        expected: Arg::Ty(self.print_ty(&ret_ty)),
                    },
                );
            }
        }
    }

    fn check_if_stmt(
        &mut self,
        cond: ExprId,
        then_block: BlockId,
        else_branch: Option<&ElseBranch>,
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
        self.narrow.apply(&narrowing.if_true);
        let then_ty = self.check_block(then_block, expected);
        let then_diverges = matches!(then_ty, Ty::Never);

        self.narrow = saved.clone();
        self.narrow.apply(&narrowing.if_false);
        let else_ty = match else_branch {
            Some(ElseBranch::Block(b)) => self.check_block(*b, expected),
            Some(ElseBranch::ElseIf(s)) => self.check_stmt(*s, expected),
            None => Ty::Void,
        };
        let else_diverges = matches!(else_ty, Ty::Never);

        // Compute locals mutated in non-diverging branches so we never resurrect stale narrowings.
        let mut invalidated = BTreeSet::new();
        if !then_diverges {
            collect_assigned_locals_resolved(self.body, self.res, then_block, &mut invalidated);
        }
        if !else_diverges && let Some(eb) = else_branch {
            match eb {
                ElseBranch::Block(b) => {
                    collect_assigned_locals_resolved(self.body, self.res, *b, &mut invalidated);
                }
                ElseBranch::ElseIf(s) => {
                    collect_assigned_stmt_resolved(self.body, self.res, *s, &mut invalidated);
                }
            }
        }

        self.narrow = saved;
        // Apply early-exit narrowing FIRST, then invalidate locals mutated in any non-diverging
        // branch so `if (s == null) { return 0 } else { s = null }; s.length` never resurrects `s`.
        if then_diverges && !else_diverges {
            self.narrow.apply(&narrowing.if_false);
        } else if else_diverges && !then_diverges {
            self.narrow.apply(&narrowing.if_true);
        }
        self.narrow.invalidate_locals(&invalidated);

        if then_diverges && else_diverges {
            Ty::Never
        } else if then_diverges {
            else_ty
        } else if else_diverges {
            then_ty
        } else {
            expected.cloned().unwrap_or(Ty::Void)
        }
    }

    fn check_for_stmt(
        &mut self,
        _stmt_id: StmtId,
        local: laros_hir::LocalId,
        ty_ref: laros_hir::TypeRefId,
        items: ExprId,
        key: Option<ExprId>,
        body: BlockId,
    ) -> Ty {
        // Pre-loop narrowing invalidation: any `mut` local assigned in the loop body loses its
        // narrowing from the start of the loop onward.
        let mut assigned = BTreeSet::new();
        collect_assigned_locals_resolved(self.body, self.res, body, &mut assigned);
        self.narrow.invalidate_loop_assigned(&assigned);

        let items_ty = self.type_expr(items, None);
        let items_r = self.unifier.resolve_deep(&items_ty);
        let declared_elem = self.lower_type_ref(ty_ref);

        let actual_elem = if items_r.contains_unknown() {
            Ty::Unknown
        } else if let Some(elem) = crate::fits::as_list_ty(&items_r) {
            elem.clone()
        } else if let Ty::Adt(adt) = &items_r
            && (adt.def.is_std_named("Set") || adt.def.is_std_named("Stream"))
            && !adt.args.is_empty()
        {
            adt.args[0].clone()
        } else if matches!(&items_r, Ty::Adt(adt) if adt.def.is_std_named("Map")) {
            self.emit_expr(items, T020::ForOnMap {});
            Ty::Unknown
        } else {
            self.emit_expr(
                items,
                T020::NotIterable {
                    found: Arg::Ty(self.print_ty(&items_r)),
                },
            );
            Ty::Unknown
        };

        if !declared_elem.contains_unknown()
            && !actual_elem.contains_unknown()
            && !crate::fits::fits(self.db, &actual_elem, &declared_elem, FitSite::Normal).is_ok()
        {
            self.emit_expr(
                items,
                T020::ElementMismatch {
                    declared: Arg::Ty(self.print_ty(&declared_elem)),
                    actual: Arg::Ty(self.print_ty(&actual_elem)),
                },
            );
        }

        let elem_ty = if declared_elem.is_unknown() {
            actual_elem
        } else {
            declared_elem
        };
        self.local_ty.insert(local, elem_ty);
        let lifetime = if self.scope.in_markup_or_init && self.scope.in_component {
            NarrowLifetime::Reactive
        } else {
            NarrowLifetime::Immutable
        };
        self.local_lifetime.insert(local, lifetime);

        if let Some(k) = key {
            let _ = self.type_expr(k, None);
        }

        // Save narrowings AFTER pre-loop invalidation and restore after the loop body so
        // early-return narrowings inside one loop iteration never leak past the loop.
        let saved = self.narrow.clone();
        self.scope.in_loop += 1;
        let _ = self.check_block(body, None);
        self.scope.in_loop -= 1;
        self.narrow = saved;
        Ty::Void
    }

    fn check_while_stmt(&mut self, cond: ExprId, body: BlockId) -> Ty {
        let mut assigned = BTreeSet::new();
        collect_assigned_locals_resolved(self.body, self.res, body, &mut assigned);
        self.narrow.invalidate_loop_assigned(&assigned);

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
        self.narrow.apply(&narrowing.if_true);
        self.scope.in_loop += 1;
        let _ = self.check_block(body, None);
        self.scope.in_loop -= 1;
        self.narrow = saved;
        Ty::Void
    }

    fn check_return_stmt(&mut self, stmt_id: StmtId, opt_val: Option<ExprId>) -> Ty {
        let expected_ret = self.scope.expected_ret.clone();
        match (opt_val, expected_ret) {
            (Some(val), Some(Ty::Void)) => {
                self.emit_stmt(stmt_id, T017::VoidReturnsValue {});
                let _ = self.type_expr(val, None);
            }
            (Some(val), Some(exp)) => {
                let vty = self.check_expr(val, &exp, FitSite::Normal);
                if self.scope.in_lambda {
                    self.scope.lambda_return_tys.push(vty);
                }
            }
            (Some(val), None) => {
                let vty = self.type_expr(val, None);
                if self.scope.in_lambda {
                    self.scope.lambda_return_tys.push(vty);
                }
            }
            (None, Some(exp)) if !matches!(exp, Ty::Void | Ty::Unknown | Ty::Never) => {
                self.emit_stmt(
                    stmt_id,
                    T017::ReturnMissingValue {
                        expected: Arg::Ty(self.print_ty(&exp)),
                    },
                );
            }
            (None, _) => {}
        }
        Ty::Never
    }

    fn is_markup_position(&self, expr_id: ExprId) -> bool {
        matches!(self.body.exprs[expr_id], Expr::Element(_) | Expr::Nothing)
    }
}
