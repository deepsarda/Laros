//! Statement and block checking: `mut`/record-field assignments, pre-loop narrowing invalidation,
//! unused values / dropped `Result`, implicit return, `break`/`continue`/`return`, `for` loops,
//! `setup` statements, and nested functions.

use std::collections::BTreeSet;
use std::rc::Rc;

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T011, T017, T018, T020, T021, T028};
use laros_hir::{BlockId, BlockRole, ElseBranch, Expr, ExprId, Stmt, StmtId, ValueKind};

use crate::fits::{FitSite, apply_pii, crosses, fits, is_result_ty, peel_pii, std_adt_named};
use crate::ty::{Prim, Ty};

use super::InferCtx;
use super::assign::Code;
use super::call::Together;
use super::constraints::Around;
use super::narrow::{NarrowLifetime, collect_assigned_locals_resolved};

/// The type of what a `for` over a `ty` takes one by one: the items of a list or a set, the chunks of a
/// stream.
fn element_of(ty: &Ty) -> Option<&Ty> {
    let Ty::Adt(adt) = ty else {
        return None;
    };
    let holds_many = ["List", "Set", "Stream"];
    let is_one = holds_many.iter().any(|name| adt.def.is_std_named(name));
    adt.args.first().filter(|_| is_one)
}

impl InferCtx<'_> {
    pub(super) fn check_block(&mut self, block_id: BlockId, expected: Option<&Ty>) -> Ty {
        let block = self.body.blocks[block_id].clone();
        let len = block.stmts.len();
        let mut last_ty = Ty::Void;

        self.declare_names(&block.stmts);
        for (idx, stmt_id) in block.stmts.into_iter().enumerate() {
            let is_last = idx + 1 == len;
            // Each line of markup is shown. Any other block gives only what its last line does.
            let role = if is_last || block.role == BlockRole::Markup {
                block.role
            } else {
                BlockRole::Unused
            };
            let ty = self.check_stmt(stmt_id, role, expected);
            if block_id == self.body.root && self.scope.in_component {
                self.check_stays_true(stmt_id);
            }
            if is_last {
                last_ty = ty;
            }
        }

        // Markup that ends in `notFound` gives none, and nothing after it runs.
        if block.role == BlockRole::Markup && last_ty != Ty::Never {
            std_adt_named("Markup", [])
        } else {
            last_ty
        }
    }

    pub(super) fn check_setup_block(&mut self, block_id: BlockId) {
        let stmts = self.body.blocks[block_id].stmts.clone();
        self.declare_names(&stmts);
        for stmt_id in stmts {
            match self.body.stmts[stmt_id].clone() {
                Stmt::Assign { target, op, value } => self.check_assign(stmt_id, target, op, value),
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
                    let _ = self.check_stmt(stmt_id, BlockRole::Unused, None);
                }
            }
        }
    }

    /// Checks a statement whose value goes where `role` says, `expected` there if it's the value of the block.
    pub(super) fn check_stmt(
        &mut self,
        stmt_id: StmtId,
        role: BlockRole,
        expected: Option<&Ty>,
    ) -> Ty {
        let is_used = matches!(role, BlockRole::Value | BlockRole::Lambda);
        let expected = expected.filter(|_| is_used);
        laros_base::maybe_grow(|| {
            let stmt = self.body.stmts[stmt_id].clone();
            match stmt {
                Stmt::Value {
                    kind, local, init, ..
                } => {
                    let lowered = self.declared_ty(local);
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
                Stmt::Ref { .. } => Ty::Void,
                Stmt::Mount {
                    local,
                    init,
                    cleanup,
                    ..
                } => {
                    let lowered = self.declared_ty(local);
                    self.check_mount_value(init, &lowered);
                    if let Some(cb) = cleanup {
                        let _ = self.with_closure_scope(Code::Block, None, false, |this| {
                            this.check_block(cb, None)
                        });
                    }
                    Ty::Void
                }
                Stmt::Effect { block, cleanup } => {
                    let _ = self.with_closure_scope(Code::Effect, None, false, |this| {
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
                Stmt::Assign { target, op, value } => {
                    self.check_assign(stmt_id, target, op, value);
                    Ty::Void
                }
                Stmt::Expr(expr_id) if is_used && self.is_empty_block(expr_id, expected) => {
                    self.record_expr_ty(expr_id, Ty::Void)
                }
                // A lambda may give a value where nobody wants one. An `if` leaves that to its branches.
                Stmt::Expr(expr_id)
                    if is_used && expected == Some(&Ty::Void) && !self.has_branches(expr_id) =>
                {
                    self.type_unused(expr_id)
                }
                Stmt::Expr(expr_id) if is_used => self.type_expr(expr_id, expected),
                Stmt::Expr(expr_id) if role == BlockRole::Markup => {
                    self.type_line_of_markup(expr_id)
                }
                Stmt::Expr(expr_id) => self.type_unused(expr_id),
                Stmt::If {
                    cond,
                    then_block,
                    else_branch,
                } => self.check_if_stmt(stmt_id, cond, then_block, else_branch.as_ref(), expected),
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
                    let _ = self.with_closure_scope(Code::Block, None, false, |this| {
                        this.check_block(b, None)
                    });
                    Ty::Void
                }
                Stmt::Markup(elem_id) => {
                    if role == BlockRole::Unused {
                        self.emit_stmt(stmt_id, T028::TagNotUsed {});
                    }
                    self.check_element(elem_id)
                }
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
                    self.check_mock(target, value);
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
                        let _ = self.check_stmt(n, BlockRole::Unused, None);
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
        let body = self.body;
        let inner = &body.inner[ib_id];
        let declared = inner.local.and_then(|it| self.inner_functions.get(&it));
        let declared = declared.map(Rc::clone);
        let ret_ty = declared.as_ref().map(|it| it.sig.return_ty.clone());
        let ret_ty = ret_ty.unwrap_or(Ty::Unknown);

        let mut around = Around::clone(&self.around);
        around.type_params.extend(inner.type_params.iter().cloned());
        if let Some(function) = declared {
            let promised = function.sig.constraints.iter().cloned();
            around.constraints.extend(promised);
            around.functions.push(function);
        }
        let outside = std::mem::replace(&mut self.around, Rc::new(around));
        let code = Code::Function(inner.name.clone().unwrap_or_else(Name::missing));
        let (body_ty, _) = self.with_closure_scope(code, Some(ret_ty.clone()), false, |this| {
            this.enter(ib_id);
            this.check_defaults(&inner.param_defaults);
            this.check_block(inner.block, Some(&ret_ty))
        });

        if !self.check_end(inner.block, &body_ty, &ret_ty)
            && inner.name.as_ref().is_some_and(|n| !n.is_missing())
        {
            self.emit_stmt(
                stmt_id,
                T017::MissingReturn {
                    expected: Arg::Ty(self.print_ty(&ret_ty)),
                },
            );
        }
        self.around = outside;
    }

    /// Checks the value of `block`, which has to be a `wanted`: its last statement, which has the type `last`. Gives
    /// `false` if code that gets there gives no value, though it should (Language specification → Statements →
    /// Blocks and their values, rule 2).
    pub(super) fn check_end(&mut self, block: BlockId, last: &Ty, wanted: &Ty) -> bool {
        if matches!(wanted, Ty::Void | Ty::Unknown) || matches!(last, Ty::Never | Ty::Unknown) {
            return true;
        }
        // A function that returns `never` must not get there at all.
        if *wanted == Ty::Never {
            return false;
        }
        if let Some(value) = self.last_stmt_expr(block) {
            self.check_fit_and_record(value, last, wanted, FitSite::Normal);
            return true;
        }
        // An `if` is `void` unless each of its branches gives a value, and those are checked.
        let last_stmt = self.body.blocks[block].stmts.last();
        let is_if = last_stmt.is_some_and(|&it| matches!(self.body.stmts[it], Stmt::If { .. }));
        is_if && *last != Ty::Void
    }

    fn check_if_stmt(
        &mut self,
        stmt_id: StmtId,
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
        let assigned_before = std::mem::take(&mut self.assigned);
        self.narrow_by(&narrowing.if_true);
        let then_ty = self.check_block(then_block, expected);
        let then_diverges = matches!(then_ty, Ty::Never);
        let assigned_in_then = std::mem::take(&mut self.assigned);

        self.narrow = saved.clone();
        self.narrow_by(&narrowing.if_false);
        let else_ty = match else_branch {
            Some(ElseBranch::Block(b)) => self.check_block(*b, expected),
            Some(ElseBranch::ElseIf(s)) => {
                let role = self.body.blocks[then_block].role;
                self.check_stmt(*s, role, expected)
            }
            None => Ty::Void,
        };
        let else_diverges = matches!(else_ty, Ty::Never);
        let assigned_in_else = std::mem::replace(&mut self.assigned, assigned_before);

        self.narrow = saved;
        // Apply early-exit narrowing FIRST, then invalidate locals mutated in any non-diverging
        // branch so `if (s == null) { return 0 } else { s = null }; s.length` never resurrects `s`.
        if then_diverges && !else_diverges {
            self.narrow_by(&narrowing.if_false);
        } else if else_diverges && !then_diverges {
            self.narrow_by(&narrowing.if_true);
        }
        self.leave_branch(assigned_in_then, then_diverges);
        self.leave_branch(assigned_in_else, else_diverges);

        if then_diverges && else_diverges {
            return Ty::Never;
        }
        let role = self.body.blocks[then_block].role;
        let gives_value = matches!(role, BlockRole::Value | BlockRole::Lambda);
        let Some(else_branch) = else_branch.filter(|_| gives_value) else {
            return Ty::Void;
        };
        let Some(expected) = expected else {
            return match self.join_with_unify(&[then_ty, else_ty], FitSite::Normal) {
                Ok(joined) => joined,
                Err((first, second)) => {
                    let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                    self.emit_stmt(stmt_id, T010::BranchJoinMismatch { first, second });
                    Ty::Unknown
                }
            };
        };
        let has_first = self.check_end(then_block, &then_ty, expected);
        let has_second = match else_branch {
            ElseBranch::Block(block) => self.check_end(*block, &else_ty, expected),
            // It has looked at its own branches.
            ElseBranch::ElseIf(_) => else_ty != Ty::Void,
        };
        if has_first && has_second {
            expected.clone()
        } else {
            Ty::Void
        }
    }

    /// Ends what's narrowed on everything that a loop's body assigns: a round starts behind the one before it, and
    /// so does the code after the loop, where a `break` may leave it.
    fn enter_loop(&mut self, body: BlockId) {
        let mut assigned = BTreeSet::new();
        collect_assigned_locals_resolved(self.body, self.res, body, &mut assigned);
        self.narrow.forget_in_loop(&assigned);
        self.assigned.extend(assigned);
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
        self.enter_loop(body);

        let declared_elem = self.lower_type_ref(ty_ref);
        // A list written in the header is read by the type of the variable. Anything else has a type of its own.
        let list = (matches!(self.body.exprs[items], Expr::List(_)) && !declared_elem.is_unknown())
            .then(|| std_adt_named("List", [declared_elem.clone()]));
        let items_ty = self.type_expr(items, list.as_ref());
        let items_r = self.unifier.resolve_deep(&items_ty);
        // An item has the label of its list.
        let (many, is_labeled) = peel_pii(&items_r);

        let actual_elem = if items_r.contains_unknown() {
            Ty::Unknown
        } else if let Some(elem) = element_of(many) {
            apply_pii(elem.clone(), is_labeled)
        } else if matches!(many, Ty::Adt(adt) if adt.def.is_std_named("Map")) {
            self.emit_expr(items, T020::ForOnMap {});
            Ty::Unknown
        } else {
            if !self.emit_not_yet_open(items, &items_r, |_, value| {
                element_of(peel_pii(value).0).is_some()
            }) {
                self.emit_expr(
                    items,
                    T020::NotIterable {
                        found: Arg::Ty(self.print_ty(&items_r)),
                    },
                );
            }
            Ty::Unknown
        };

        let is_known = !declared_elem.contains_unknown() && !actual_elem.contains_unknown();
        if let Ty::Adt(collection) = &items_r
            && is_known
            && crosses(self.db, &actual_elem, &declared_elem, false)
        {
            // Each item is decoded, as where a variable holds the whole list.
            let mut args = collection.args.to_vec();
            args[0] = declared_elem.clone();
            let ty = Ty::adt(collection.def.clone(), args);
            self.crossings.insert(items, ty);
        } else if is_known && !fits(self.db, &actual_elem, &declared_elem, FitSite::Normal).is_ok()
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

        if let Some(key) = key {
            self.check_key(key);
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
        self.enter_loop(body);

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
        self.narrow_by(&narrowing.if_true);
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
            (Some(val), expected) => {
                if let Some(Together::Settled(held)) = &mut self.scope.together {
                    held.insert(val);
                }
                let vty = self.type_or_check(val, expected.as_ref());
                if self.scope.in_lambda {
                    self.scope.lambda_return_tys.push(vty);
                }
            }
            (None, Some(exp))
                if self.scope.sends.is_none()
                    && !matches!(exp, Ty::Void | Ty::Unknown | Ty::Never) =>
            {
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

    /// Types an expression whose value nothing takes, and says so.
    pub(super) fn type_unused(&mut self, expr_id: ExprId) -> Ty {
        let (ty, value) = self.type_alone(expr_id);
        match (value, &self.body.exprs[expr_id]) {
            (None, _) | (_, Expr::Nothing) => {}
            (_, Expr::Element(_)) => self.emit_expr(expr_id, T028::TagNotUsed {}),
            (Some(value), _) => {
                let found = Arg::Ty(self.print_ty(&value));
                self.emit_expr(expr_id, T017::UnusedValue { found });
            }
        }
        ty
    }

    fn has_branches(&self, expr_id: ExprId) -> bool {
        matches!(
            self.body.exprs[expr_id],
            Expr::If { .. } | Expr::Match { .. }
        )
    }

    /// Types an expression on a line of its own. Gives its value too, where giving that is all it can do. A call may
    /// do more: that isn't known before the facts of what it calls.
    pub(super) fn type_alone(&mut self, expr_id: ExprId) -> (Ty, Option<Ty>) {
        self.unused = Some(expr_id);
        let ty = self.type_expr(expr_id, None);
        let resolved = self.unifier.resolve_deep(&ty);
        let (value, _) = self.start_of_step(expr_id, resolved, false);
        if is_result_ty(&value) {
            self.emit_expr(expr_id, T017::DroppedResult {});
            return (ty, None);
        }
        let may_do_more = matches!(
            self.body.exprs[expr_id],
            Expr::Call { .. } | Expr::Timer { .. } | Expr::Try(_)
        );
        let is_value = !value.contains_unknown() && !matches!(value, Ty::Void | Ty::Never);
        (ty, (is_value && !may_do_more).then_some(value))
    }
}
