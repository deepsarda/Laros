//! Blocks and the statements in them: what a block gives, what nothing uses, functions in functions, `return`. An
//! `if` and the loops are in files of their own (Language specification → Statements).

mod branches;
mod loops;

use std::rc::Rc;

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T017, T018, T021, T028, T033, T037};
use laros_hir::{BlockId, BlockRole, Expr, ExprId, HeadEntry, Resolution, Stmt, StmtId, ValueKind};

use crate::decl::DeclDb;
use crate::fits::{FitSite, is_result_ty, std_adt_named};
use crate::library::caught;
use crate::ty::Ty;

use super::InferCtx;
use super::assign::Code;
use super::call::Together;
use super::constraints::Around;

impl InferCtx<'_> {
    pub(super) fn check_block(&mut self, block_id: BlockId, expected: Option<&Ty>) -> Ty {
        let block = self.body.blocks[block_id].clone();
        let len = block.stmts.len();
        let mut last_ty = Ty::Void;
        let ends_waiting = self.scope.of_lambda.ends_waiting;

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
            if block_id == self.body.root
                && self.scope.in_component
                && self.check_stays_true(stmt_id)
            {
                self.check_keeps_no_password(stmt_id);
            }
            if is_last {
                last_ty = ty;
            }
        }

        // A value that waits for its type has none so far, and code gets to it.
        if last_ty == Ty::Never && self.scope.of_lambda.ends_waiting == ends_waiting {
            self.types.blocks_that_leave.insert(block_id);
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

    /// Whether a `source` may start as `value`: one call of the `sources` module, or one field of what it gives
    /// (Declarations → source).
    fn is_a_source(&self, value: ExprId) -> bool {
        let exprs = &self.body.exprs;
        let call = if let Expr::Field { base, .. } = &exprs[value] {
            *base
        } else {
            value
        };
        if let Expr::Call { callee, .. } = &exprs[call]
            && let Expr::Field { base, .. } = &exprs[*callee]
        {
            match self.res.expr_resolutions.get(*base) {
                Some(Resolution::Std(module)) => module.name() == "sources",
                // A name that isn't known has its error.
                Some(other) => matches!(other, Resolution::Unknown),
                None => true,
            }
        } else {
            false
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
                    kind,
                    ty,
                    local,
                    init,
                    attr_args,
                    ..
                } => {
                    self.check_args_of_attributes(&attr_args);
                    let lowered = self.declared_ty(local);
                    if kind == ValueKind::LocalMut {
                        self.check_read_back(ty, &lowered);
                    }
                    if let Some(init_expr) = init {
                        let saved_derived = std::mem::replace(
                            &mut self.scope.in_derived_init,
                            kind == ValueKind::Derived && self.scope.in_component,
                        );
                        if kind == ValueKind::Source && !self.is_a_source(init_expr) {
                            self.emit_expr(init_expr, T037::SourceWorkedOut {});
                            let _ = self.type_expr(init_expr, None);
                        } else {
                            let given = self.check_expr(init_expr, &lowered, FitSite::Normal);
                            self.doubt_arguments(local, &lowered, &given);
                            if kind == ValueKind::Const {
                                self.note_owner_of(local, init_expr);
                            }
                        }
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
                        let _ = self.with_closure_scope(Code::Block, None, |this| {
                            this.check_block(cb, None)
                        });
                    }
                    Ty::Void
                }
                Stmt::Effect { block, cleanup } => {
                    let _ = self.with_closure_scope(Code::Effect, None, |this| {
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
                Stmt::Expr(expr_id)
                    if role == BlockRole::Lambda
                        && !self.scope.of_lambda.is_in_an_arm
                        && self.waits_for_the_others(expr_id, expected) =>
                {
                    self.scope.of_lambda.ends_waiting += 1;
                    Ty::Never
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
                } => self.check_for_stmt(local, ty, items, key, body),
                Stmt::While { cond, body } => self.check_while_stmt(cond, body),
                Stmt::Return(opt_val) => self.check_return_stmt(stmt_id, opt_val),
                Stmt::Break => {
                    if let Some(is_left) = &mut self.scope.in_loop {
                        *is_left = true;
                    } else {
                        self.emit_stmt(stmt_id, T018::BreakOutsideLoop {});
                    }
                    Ty::Never
                }
                Stmt::Continue => {
                    if self.scope.in_loop.is_none() {
                        self.emit_stmt(stmt_id, T018::ContinueOutsideLoop {});
                    }
                    Ty::Never
                }
                Stmt::AfterResponse(b) => {
                    let _ = self
                        .with_closure_scope(Code::Block, None, |this| this.check_block(b, None));
                    Ty::Void
                }
                Stmt::Markup(elem_id) => {
                    if role == BlockRole::Unused {
                        self.emit_stmt(stmt_id, T028::TagNotUsed {});
                    }
                    self.check_element(elem_id)
                }
                Stmt::Head(entries) => {
                    let written = entries.iter().filter_map(|entry| match entry {
                        HeadEntry::Field { key, .. } => Some(key.clone()),
                        HeadEntry::Line(_) => None,
                    });
                    let written: Vec<Name> = written.collect();
                    for entry in entries {
                        match entry {
                            HeadEntry::Field { key, value } => {
                                self.check_head_field(key, value, &written);
                            }
                            HeadEntry::Line(call) => {
                                let _ = self.type_expr(call, None);
                            }
                        }
                    }
                    Ty::Void
                }
                Stmt::Style(_) | Stmt::Refused(_) | Stmt::Missing => Ty::Void,
                Stmt::Assert(e) => {
                    self.type_condition(e);
                    Ty::Void
                }
                Stmt::Mock { target, value } => {
                    self.check_mock(target, value);
                    Ty::Void
                }
                Stmt::Provide(e) => {
                    let ty = self.type_expr(e, None);
                    self.check_provided(e, &ty);
                    Ty::Void
                }
                Stmt::Setting { value, nested, .. } => {
                    // What a setting takes is checked by the table of settings.
                    if let Some(v) = value {
                        let _ = self.type_expr(v, Some(&Ty::Unknown));
                    }
                    for n in nested {
                        let _ = self.check_stmt(n, BlockRole::Unused, None);
                    }
                    Ty::Void
                }
                Stmt::EnvDefault { name, value } => {
                    let declared = self.type_of_variable(self.item, &name);
                    let _ = self.check_expr(value, &declared, FitSite::Normal);
                    Ty::Void
                }
                Stmt::Catch {
                    error_local,
                    retry_local,
                    block,
                } => {
                    // What an `App(…)` holds comes from other declarations, and only the graph knows it.
                    let caught = caught(Ty::Unknown).unwrap_or(Ty::Unknown);
                    let context = std_adt_named("BoundaryContext", []);
                    for (local, ty) in [(error_local, caught), (retry_local, context)] {
                        if let Some(local) = local {
                            self.bind(local, ty);
                        }
                    }
                    let saved = self.narrow.clone();
                    let _ = self.check_block(block, None);
                    self.narrow = saved;
                    Ty::Void
                }
            }
        })
    }

    /// Checks that a provider gives the type `ty` of the `value` that a test provides (Statements in a test, rule 8).
    fn check_provided(&mut self, value: ExprId, ty: &Ty) {
        let is_provided = matches!(ty, Ty::Adt(it) if self.db.provided(&it.def).is_some());
        if is_provided || ty.contains_unknown() || *ty == Ty::Never {
            return;
        }
        let ty = String::from(self.print_ty(ty));
        if let Some(Ty::Adt(viewer)) = &self.db.signed_in().identity {
            let viewer = viewer.def.name();
            self.emit_expr(value, T033::ProvidedInATest { value: ty, viewer });
        } else {
            self.emit_expr(value, T033::ProvidedWithNobody { value: ty });
        }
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
        self.check_args_of_attributes(&inner.attr_args);
        let code = Code::Function(inner.name.clone().unwrap_or_else(Name::missing));
        let (body_ty, _) = self.with_closure_scope(code, Some(ret_ty.clone()), |this| {
            this.enter(ib_id);
            this.check_defaults(&inner.param_defaults);
            this.check_block(inner.block, Some(&ret_ty))
        });

        if !self.check_end(inner.block, &body_ty, &ret_ty) {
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

    fn check_return_stmt(&mut self, stmt_id: StmtId, opt_val: Option<ExprId>) -> Ty {
        let expected_ret = self.scope.expected_ret.clone();
        match (opt_val, expected_ret) {
            (Some(val), Some(Ty::Void)) => {
                self.emit_stmt(stmt_id, T017::VoidReturnsValue {});
                let _ = self.type_expr(val, None);
            }
            (Some(val), expected) => {
                if let Some(Together::Settled) = self.scope.together {
                    self.holds_failures_of(self.body.values_of(val));
                }
                self.scope.of_lambda.returned.push(val);
                if self.scope.of_lambda.gives_back {
                    self.give_back(&[val]);
                }
                if !self.waits_for_the_others(val, expected.as_ref()) {
                    let vty = self.type_or_check(val, expected.as_ref());
                    if self.scope.is_of_a_lambda() {
                        self.scope.of_lambda.types.push(vty);
                    }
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
        let mistakes = self.mistakes_so_far();
        let (ty, value) = self.type_alone(expr_id);
        match (value, &self.body.exprs[expr_id]) {
            // A mistake inside the call comes first.
            (None, _) if self.mistakes_so_far() == mistakes => self.keep_idle_call(expr_id, &ty),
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
            self.emit_dropped_result(expr_id);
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
