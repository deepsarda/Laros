//! Block, statement and inner-body name resolution.

use crate::body::{
    BlockId, BlockRole, ElseBranch, Expr, ExprId, InnerBodyId, LocalId, Stmt, StmtId, TypeRefId,
    ValueKind,
};

use super::ResolveAnchor;
use super::ctx::{Declared, Enclosing, ResolveCtx};
use super::init_order::{RootDecls, UseSite, declared_local};
use super::lookup::{Next, Place};
use super::member::Holder;
use super::misspelled_keyword::Alone;
use super::setup::head_of;

impl<'a> ResolveCtx<'a> {
    /// Resolves the root block of a component, page, layout or store body: its value
    /// initializers record what they use for the initializer-order check, and its functions
    /// see each other in any order (Scope, rule 2). The parameters are declared already, so
    /// they never meet a declaration of the block.
    pub(super) fn resolve_component_root(&mut self, block_id: BlockId) {
        self.root = RootDecls::index(self.body);
        self.resolve_block_with(block_id, |ctx, stmt_id| {
            let body = ctx.body;
            let stmt = &body.stmts[stmt_id];
            if let Stmt::Value {
                attr_args,
                kind,
                ty,
                local,
                init: Some(init),
            } = stmt
            {
                ctx.resolve_attributes(attr_args);
                ctx.resolve_type_ref(*ty);
                let enclosing = Enclosing {
                    record: Some(UseSite::Initializer(*local)),
                    ..ctx.enclosing
                };
                ctx.with_enclosing(enclosing, |ctx| {
                    ctx.resolve_value(*kind, *ty, *local, *init);
                });
                ctx.declare_local(*local);
            } else if let Stmt::Function(ib_id) = stmt {
                let function = body.inner[*ib_id].local;
                if let Some(local) = function {
                    ctx.declare_local(local);
                }
                let enclosing = Enclosing {
                    sees_body_functions: true,
                    record: function.map(UseSite::Function),
                    ..ctx.enclosing
                };
                ctx.with_enclosing(enclosing, |ctx| ctx.resolve_inner_body(*ib_id));
            } else {
                ctx.resolve_stmt(stmt_id);
            }
        });
    }

    /// Resolves any block that isn't a component-like body's root.
    pub(super) fn resolve_nested_block(&mut self, block_id: BlockId) {
        self.resolve_block_with(block_id, Self::resolve_stmt);
    }

    /// The block of an effect, then its cleanup. The cleanup sees the constants declared at the
    /// top level of the effect's block, as the run it cleans up made them, and nothing else the
    /// block declares (Declarations → ref, mount and effect, rule 5).
    fn resolve_effect(&mut self, block: BlockId, cleanup: Option<BlockId>) {
        let declared = self.resolve_block_with(block, Self::resolve_stmt);
        let Some(cleanup) = cleanup else {
            return;
        };
        let body = self.body;
        self.in_scope(|ctx| {
            for &stmt in &body.blocks[block].stmts {
                let Stmt::Value {
                    kind: ValueKind::Const,
                    local,
                    ..
                } = &body.stmts[stmt]
                else {
                    continue;
                };
                // A constant whose name was already taken declared nothing (`F005`); one that
                // lost its name is as lost here.
                let name = &body.locals[*local].name;
                if name.is_missing() || declared.names.get(name) == Some(local) {
                    ctx.bring_into_scope(*local);
                }
            }
            ctx.resolve_nested_block(cleanup);
        });
    }

    /// One scope for the block, with every declaration in it registered as upcoming first,
    /// so a use above its declaration is `F006` ("isn't declared yet") rather than `F007`, and
    /// the names of every declaration refused in it, whose own error is the only one wherever
    /// in the block they're used.
    /// Gives back what the block declared.
    fn resolve_block_with(
        &mut self,
        block_id: BlockId,
        mut each: impl FnMut(&mut Self, StmtId),
    ) -> Declared {
        laros_base::maybe_grow(|| {
            let ((), declared) = self.in_declaring_scope(|ctx| {
                let body = ctx.body;
                let stmts = &body.blocks[block_id].stmts;
                for &stmt_id in stmts {
                    let stmt = &body.stmts[stmt_id];
                    if let Some((local, _)) = declared_local(body, stmt) {
                        ctx.declare_upcoming(local);
                    } else if let Stmt::Refused(names) = stmt {
                        ctx.scopes.refuse(names);
                    }
                }
                for &stmt_id in stmts {
                    each(ctx, stmt_id);
                }
            });
            declared
        })
    }

    pub(super) fn resolve_stmt(&mut self, stmt_id: StmtId) {
        laros_base::maybe_grow(|| self.resolve_stmt_inner(stmt_id));
    }

    fn resolve_stmt_inner(&mut self, stmt_id: StmtId) {
        match &self.body.stmts[stmt_id] {
            Stmt::Value {
                attr_args,
                kind,
                ty,
                local,
                init,
            } => {
                self.resolve_attributes(attr_args);
                self.resolve_type_ref(*ty);
                if let Some(init_expr) = init {
                    self.resolve_value(*kind, *ty, *local, *init_expr);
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
                // A `mount` initializer runs at the first render and its cleanup when the
                // component is removed: neither runs with the code around them. The cleanup
                // sees the value the `mount` made.
                let later = self.enclosing.runs_later();
                self.resolve_type_ref(*ty);
                self.with_enclosing(later, |ctx| {
                    ctx.first_value = Some((*init, *ty));
                    ctx.resolve_first_value(*local, |ctx| ctx.resolve_expr(*init));
                });
                self.declare_local(*local);
                if let Some(cl) = cleanup {
                    self.with_enclosing(later, |ctx| ctx.resolve_nested_block(*cl));
                }
            }
            Stmt::Effect { block, cleanup } => {
                self.with_enclosing(self.enclosing.runs_later(), |ctx| {
                    ctx.resolve_effect(*block, *cleanup);
                });
            }
            Stmt::Function(ib_id) => {
                // A nested function is visible from its declaration on (so it can call itself).
                // It runs when it's called, not where it's written: inside recorded code its
                // reads are its own use site, which a call of it reaches.
                let function = self.body.inner[*ib_id].local;
                if let Some(local) = function {
                    self.declare_local(local);
                }
                let record = if let (Some(_), Some(local)) = (self.enclosing.record, function) {
                    self.uses.add_nested_function(local);
                    Some(UseSite::Function(local))
                } else {
                    None
                };
                self.with_enclosing(
                    Enclosing {
                        record,
                        ..self.enclosing
                    },
                    |ctx| {
                        ctx.resolve_inner_body(*ib_id);
                    },
                );
            }
            Stmt::Assign { target, value, .. } => {
                self.caseless = head_of(self.body, *target).map(|(head, _)| (head, Place::Target));
                self.resolve_expr(*target);
                self.resolve_expr(*value);
            }
            Stmt::Expr(expr_id) => self.resolve_alone(*expr_id, Alone::Statement),
            Stmt::If {
                cond,
                then_block,
                else_branch,
            } => {
                self.resolve_expr(*cond);
                self.resolve_nested_block(*then_block);
                match else_branch {
                    Some(ElseBranch::Block(b)) => self.resolve_nested_block(*b),
                    Some(ElseBranch::ElseIf(s)) => self.resolve_stmt(*s),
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
                // The loop variable belongs to the loop's body, so `items` is resolved outside
                // its scope.
                self.resolve_type_ref(*ty);
                self.resolve_expr(*items);
                self.in_scope(|ctx| {
                    ctx.declare_local(*local);
                    if let Some(k) = key {
                        ctx.resolve_expr(*k);
                    }
                    let markup = ctx.body.blocks[*body].role == BlockRole::Markup;
                    let leaves = ctx.enclosing.leaves.in_loop(markup);
                    ctx.leaving(leaves, |ctx| ctx.resolve_nested_block(*body));
                });
            }
            Stmt::While { cond, body } => {
                self.resolve_expr(*cond);
                let leaves = self.enclosing.leaves.in_loop(false);
                self.leaving(leaves, |ctx| ctx.resolve_nested_block(*body));
            }
            Stmt::Return(val) => {
                if let Some(e) = val {
                    self.resolve_expr(*e);
                }
            }
            Stmt::AfterResponse(blk) => {
                // Runs after the response is sent.
                self.with_enclosing(self.enclosing.runs_later(), |ctx| {
                    ctx.resolve_nested_block(*blk)
                });
            }
            Stmt::Markup(el_id) => self.resolve_element(*el_id),
            Stmt::Head(entries) => {
                // `head { ... }` sees every declaration of its page or layout body, and is
                // computed after them (The body, rule 5).
                let enclosing = Enclosing {
                    sees_all_body_decls: true,
                    ..self.enclosing.runs_later()
                };
                self.with_enclosing(enclosing, |ctx| {
                    for entry in entries {
                        ctx.resolve_expr(entry.value());
                    }
                });
            }
            Stmt::Assert(e) | Stmt::Provide(e) => self.resolve_expr(*e),
            Stmt::Mock { target, value } => {
                self.resolve_mock_target(*target, stmt_id);
                self.resolve_expr(*value);
            }
            Stmt::Setting { value, nested, .. } => {
                if let Some(value) = value {
                    self.resolve_expr(*value);
                }
                for &stmt in nested {
                    self.resolve_stmt(stmt);
                }
            }
            Stmt::EnvDefault { value, .. } => self.resolve_expr(*value),
            Stmt::Catch {
                error_local,
                retry_local,
                block,
            } => {
                self.in_scope(|ctx| {
                    if let Some(loc) = error_local {
                        ctx.declare_local(*loc);
                    }
                    if let Some(loc) = retry_local {
                        ctx.declare_local(*loc);
                    }
                    ctx.resolve_nested_block(*block);
                });
            }
            // The block's scope knows a refused declaration's names from its start.
            Stmt::Refused(_) | Stmt::Break | Stmt::Continue | Stmt::Style(_) | Stmt::Missing => {}
        }
    }

    /// Resolves `init`, the first value of `local`, a value of `kind` and of the type `ty`.
    fn resolve_value(&mut self, kind: ValueKind, ty: TypeRefId, local: LocalId, init: ExprId) {
        self.first_value = Some((init, ty));
        self.resolve_first_value(local, |ctx| {
            if kind == ValueKind::Const {
                ctx.resolve_first_value_of_constant(local, init);
            } else {
                ctx.resolve_expr(init);
            }
        });
    }

    /// Runs `resolve` for the first value of `local`, which isn't declared before it's worked out.
    fn resolve_first_value(&mut self, local: LocalId, resolve: impl FnOnce(&mut Self)) {
        self.in_first_value_of.insert(local);
        resolve(self);
        self.in_first_value_of.remove(&local);
    }

    /// A mock's target, `f` or `db.file.f` (Statements in a test, rules 5 and 6): its head
    /// resolves as a value's name and each `.` as a project module's member, recorded like any
    /// other use. A head that names nothing is the mock's one error, at its statement. A target
    /// the parser couldn't read is missing, and resolves to nothing.
    fn resolve_mock_target(&mut self, target: ExprId, stmt_id: StmtId) {
        let body = self.body;
        // The fields from the target down to its head, walked without recursion.
        let mut fields = Vec::new();
        let mut at = target;
        while let Expr::Field { base, name, .. } = &body.exprs[at] {
            fields.push((at, name));
            at = *base;
        }
        if let Expr::Path(path) = &body.exprs[at]
            && let Some(head) = path.segments.first()
        {
            // The target is a function, never a type's member, so what follows the head says
            // nothing about what it could have meant.
            let mock = ResolveAnchor::Stmt(stmt_id);
            let found = self.lookup_value(head, Next::Arguments, Place::Target, mock);
            let mut holder = Holder::of(head, &found.resolution);
            self.out.expr_resolutions.insert(at, found.resolution);
            let mut fields = fields.into_iter().rev().peekable();
            while let (Some(current), Some((field, name))) = (holder, fields.next()) {
                let next = fields.peek().map(|&(_, next)| next);
                holder = self.resolve_field_member(field, &current, name, next);
            }
        }
    }

    /// A nested function's or lambda's signature, then its block, in a scope of its own. A
    /// nested function has no signature body: its attributes' arguments and its defaults are
    /// code of this body, so they see the scopes around it, by the rules of a top-level
    /// function's (Compiler → 10. The front end → Bodies). A name in a parameter taken apart is
    /// refused in all of it.
    pub(super) fn resolve_inner_body(&mut self, ib_id: InnerBodyId) {
        self.in_scope(|ctx| {
            let body = ctx.body;
            for &(param, _) in &body.inner[ib_id].params {
                ctx.scopes.refuse(body.locals[param].names_taken_apart());
            }
            ctx.resolve_function(ib_id);
        });
    }

    fn resolve_function(&mut self, ib_id: InnerBodyId) {
        let ib = &self.body.inner[ib_id];
        self.with_type_params_of(ib_id, |ctx| {
            if let Some(ret_ty) = ib.return_type {
                ctx.resolve_type_ref(ret_ty);
            }
            for &(_, param_ty) in &ib.params {
                ctx.resolve_type_ref(param_ty);
            }
            ctx.resolve_clauses(&ib.clauses, Some(&ib.type_params));
            let (params, types): (Vec<LocalId>, Vec<TypeRefId>) = ib.params.iter().copied().unzip();
            if let Some(name) = &ib.name {
                let named = params.iter().map(|&param| (param, name));
                ctx.function_of_param.extend(named);
            }
            ctx.under_clauses(&ib.clauses, |ctx| {
                ctx.seeing_parameters(&params, |ctx| ctx.resolve_attributes(&ib.attr_args));
                ctx.resolve_defaults((&params, &types), &ib.param_defaults);
                ctx.in_scope(|ctx| {
                    for &param in &params {
                        ctx.declare_local(param);
                    }
                    let leaves = ctx.leaves_in_function(ib_id);
                    ctx.leaving(leaves, |ctx| ctx.resolve_nested_block(ib.block));
                });
            });
        });
    }
}
