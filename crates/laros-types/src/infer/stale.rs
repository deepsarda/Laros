//! What a constant can't read directly in the body of a component, a page, a layout or a store. That code runs once,
//! so a value it takes from something that changes would go stale (Language specification → Declarations →
//! Constants, rule 2).

use laros_diagnostics::messages::T032;
use laros_hir::visit::{BodyVisitor, walk_expr, walk_inner_body};
use laros_hir::{
    Body, Expr, ExprId, InnerBodyId, LocalOrigin, Resolution, Stmt, StmtId, ValueKind,
};

use crate::decl::{DeclDb, TypeDeclKind};
use crate::fits::is_std_named;
use crate::packages::has_foreign_types;
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::assign::Code;
use super::result::MemberRef;

/// The first thing that an initializer reads and that can change.
struct FirstRead<'a, 'b> {
    ctx: &'a InferCtx<'b>,
    found: Option<ExprId>,
}

impl BodyVisitor for FirstRead<'_, '_> {
    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        if self.found.is_some() {
            return;
        }
        if self.ctx.can_change(expr) {
            self.found = Some(expr);
        } else if !matches!(body.exprs[expr], Expr::Timer { .. }) {
            walk_expr(self, body, expr);
        }
        if let Expr::Call { callee, args, .. } = &body.exprs[expr]
            && self.ctx.is_through_with_its_lambdas(expr, *callee)
        {
            for arg in args {
                if let Expr::Lambda(lambda) = body.exprs[arg.value] {
                    walk_inner_body(self, body, lambda);
                }
            }
        }
    }

    /// A lambda runs later, and reads what's there then. Those that run right away are read with their call.
    fn visit_inner_body(&mut self, _: &Body, _: InnerBodyId) {}
}

impl InferCtx<'_> {
    /// Whether `stmt`, which stands directly in the body, isn't a value that would go stale. Says so where it is.
    pub(super) fn check_stays_true(&mut self, stmt: StmtId) -> bool {
        let body = self.body;
        let Stmt::Value {
            kind: kind @ (ValueKind::Const | ValueKind::UrlMut),
            local,
            init: Some(init),
            ..
        } = body.stmts[stmt]
        else {
            return true;
        };
        // An action or a form is made once and holds its runs. What it's given is for each of them.
        let ty = self.declared_ty(local);
        if is_std_named(&ty, "Action") || is_std_named(&ty, "Form") {
            return true;
        }
        let mut reads = FirstRead {
            ctx: self,
            found: None,
        };
        reads.visit_expr(body, init);
        let Some(found) = reads.found else {
            return true;
        };
        let name = body.locals[local].name.clone();
        let read = self.quote(found);
        if kind == ValueKind::UrlMut {
            self.emit_expr(found, T032::UrlDefault { name, read });
            return false;
        }
        let line = format!("{} {name}", self.print_ty(&ty));
        self.emit_expr(found, T032::GoesStale { name, read, line });
        false
    }

    /// Whether the lambdas given to `call` have run by the time it gives its value, as that of `filter` has. A
    /// function of the library that gives plain data can't have kept one. An action, a form or a function may hold
    /// it, and what a function of the project or of a package does with it isn't known here.
    fn is_through_with_its_lambdas(&self, call: ExprId, callee: ExprId) -> bool {
        let is_of_library = matches!(
            self.types.members.get(&callee),
            Some(MemberRef::StdMember { key, .. }) if !has_foreign_types(&key.file)
        );
        let given = self.types.expr_ty.get(call);
        let gives_data = given.is_some_and(|ty| !ty.is_live() && !matches!(ty, Ty::Fn(_)));
        is_of_library && gives_data
    }

    /// Whether `expr` itself can change while the body lives: state, a prop, or what a store, a form or another live
    /// value holds.
    fn can_change(&self, expr: ExprId) -> bool {
        if let Some(&Resolution::Local(local)) = self.res.expr_resolutions.get(expr) {
            let origin = &self.body.locals[local].origin;
            let is_state = matches!(origin, LocalOrigin::Value(kind) if *kind != ValueKind::Const);
            // A lambda's own `mut` starts anew each time.
            let is_of_a_lambda = self
                .local_mut
                .get(&local)
                .is_some_and(|owner| !matches!(owner.code, Code::Item));
            return is_state && !is_of_a_lambda || self.is_prop(local);
        }
        let Some(MemberRef::Field { owner, index }) = self.types.members.get(&expr) else {
            return self.types.field_reads.contains(&expr);
        };
        match owner {
            TypeDefId::Std(id) => id.is_live(),
            TypeDefId::Currency(_) => false,
            TypeDefId::Item(key) => self.db.type_decl(key).is_some_and(|decl| {
                let TypeDeclKind::Store { values, .. } = &decl.kind else {
                    return false;
                };
                let value = values.get(*index);
                value.is_some_and(|value| value.kind != ValueKind::Const)
            }),
        }
    }
}
