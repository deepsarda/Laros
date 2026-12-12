//! Block, statement, and inner-body name resolution.

use crate::body::{BlockId, ElseBranch, InnerBodyId, Stmt, StmtId};

use super::{ResolveAnchor, ResolveCtx};

impl ResolveCtx<'_> {
    pub(super) fn resolve_block(&mut self, block_id: BlockId, is_root_component_body: bool) {
        laros_base::maybe_grow(|| {
            self.push_scope();

            // Pre-register all direct declarations in this block as `upcoming` so forward uses
            // emit `F006` ("isn't declared yet") instead of `F007` ("isn't declared").
            let stmts = &self.body.blocks[block_id].stmts;
            for &stmt_id in stmts {
                match &self.body.stmts[stmt_id] {
                    Stmt::Value { local, .. }
                    | Stmt::Ref { local, .. }
                    | Stmt::Mount { local, .. } => {
                        let name = self.body.locals[*local].name.clone();
                        if !name.is_missing() {
                            self.current_scope_mut()
                                .upcoming
                                .entry(name)
                                .or_insert(*local);
                        }
                    }
                    Stmt::Function(ib_id) => {
                        if let Some(local) = self.body.inner[*ib_id].local {
                            let name = self.body.locals[local].name.clone();
                            if !name.is_missing() {
                                self.current_scope_mut()
                                    .upcoming
                                    .entry(name)
                                    .or_insert(local);
                            }
                        }
                    }
                    Stmt::Effect { .. }
                    | Stmt::Assign { .. }
                    | Stmt::Expr(_)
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
                    | Stmt::Catch { .. }
                    | Stmt::Missing => {}
                }
            }

            for &stmt_id in stmts {
                self.resolve_stmt(stmt_id, is_root_component_body);
            }

            self.pop_scope();
        });
    }

    pub(super) fn resolve_stmt(&mut self, stmt_id: StmtId, is_root_component_body: bool) {
        laros_base::maybe_grow(|| self.resolve_stmt_inner(stmt_id, is_root_component_body));
    }

    fn resolve_stmt_inner(&mut self, stmt_id: StmtId, is_root_component_body: bool) {
        match &self.body.stmts[stmt_id] {
            Stmt::Value {
                ty, local, init, ..
            } => {
                self.resolve_type_ref(*ty);
                if let Some(init_expr) = init {
                    self.resolve_expr(*init_expr);
                }
                self.declare_local(*local);
            }
            Stmt::Ref { ty, local } => {
                self.resolve_type_ref(*ty);
                self.declare_local(*local);
            }
            Stmt::Mount {
                ty,
                local,
                init,
                cleanup,
            } => {
                self.resolve_type_ref(*ty);
                self.resolve_expr(*init);
                self.declare_local(*local);
                if let Some(cl) = cleanup {
                    self.resolve_block(*cl, false);
                }
            }
            Stmt::Effect { block, cleanup } => {
                self.resolve_block(*block, false);
                if let Some(cl) = cleanup {
                    self.resolve_block(*cl, false);
                }
            }
            Stmt::Function(ib_id) => {
                let fn_local = self.body.inner[*ib_id].local;
                if let Some(loc) = fn_local {
                    self.declare_local(loc);
                }
                let prev_in_body_fn = self.in_body_function;
                let prev_recording = self.current_recording_reads;
                if is_root_component_body {
                    self.in_body_function = true;
                    self.current_recording_reads = fn_local;
                }
                self.resolve_inner_body(*ib_id);
                self.in_body_function = prev_in_body_fn;
                self.current_recording_reads = prev_recording;
            }
            Stmt::Assign { target, value, .. } => {
                self.resolve_expr(*target);
                self.resolve_expr(*value);
            }
            Stmt::Expr(expr_id) => {
                self.resolve_expr(*expr_id);
            }
            Stmt::If {
                cond,
                then_block,
                else_branch,
            } => {
                self.resolve_expr(*cond);
                self.resolve_block(*then_block, false);
                match else_branch {
                    Some(ElseBranch::Block(b)) => self.resolve_block(*b, false),
                    Some(ElseBranch::ElseIf(s)) => self.resolve_stmt(*s, false),
                    None => {}
                }
            }
            Stmt::For {
                local,
                ty,
                items,
                key,
                body,
            } => {
                // Loop variable belongs to the loop's body, so `items` is resolved OUTSIDE its scope!
                self.resolve_type_ref(*ty);
                self.resolve_expr(*items);
                self.push_scope();
                self.declare_local(*local);
                if let Some(k) = key {
                    self.resolve_expr(*k);
                }
                self.resolve_block(*body, false);
                self.pop_scope();
            }
            Stmt::While { cond, body } => {
                self.resolve_expr(*cond);
                self.resolve_block(*body, false);
            }
            Stmt::Return(val) => {
                if let Some(e) = val {
                    self.resolve_expr(*e);
                }
            }
            Stmt::AfterResponse(blk) => {
                self.resolve_block(*blk, false);
            }
            Stmt::Markup(el_id) => {
                self.resolve_element(*el_id);
            }
            Stmt::Head(entries) => {
                // `head { ... }` sees every declaration of its page/layout body (`docs/design.md:28713`).
                let prev = self.in_head_block;
                self.in_head_block = true;
                for entry in entries {
                    self.resolve_expr(entry.value);
                }
                self.in_head_block = prev;
            }
            Stmt::Assert(e) | Stmt::Provide(e) => {
                self.resolve_expr(*e);
            }
            Stmt::Mock { target, value } => {
                if let Some(head) = target.segments.first() {
                    let _ = self.lookup_value_name(head, ResolveAnchor::Stmt(stmt_id));
                }
                self.resolve_expr(*value);
            }
            Stmt::Catch {
                error_local,
                retry_local,
                block,
            } => {
                self.push_scope();
                if let Some(loc) = error_local {
                    self.declare_local(*loc);
                }
                if let Some(loc) = retry_local {
                    self.declare_local(*loc);
                }
                self.resolve_block(*block, false);
                self.pop_scope();
            }
            Stmt::Break | Stmt::Continue | Stmt::Style(_) | Stmt::Missing => {}
        }
    }

    pub(super) fn resolve_inner_body(&mut self, ib_id: InnerBodyId) {
        let ib = &self.body.inner[ib_id];
        if let Some(ret_ty) = ib.return_type {
            self.resolve_type_ref(ret_ty);
        }
        self.push_scope();
        for &(param_local, param_ty) in &ib.params {
            self.resolve_type_ref(param_ty);
            self.declare_local(param_local);
        }
        self.resolve_block(ib.block, false);
        self.pop_scope();
    }
}
