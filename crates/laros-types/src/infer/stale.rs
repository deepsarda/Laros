//! What a constant can't read directly in the body of a component, a page, a layout or a store. That code runs once,
//! so a value it takes from something that changes would go stale (Language specification → Declarations →
//! Constants, rule 2).

use laros_diagnostics::messages::T032;
use laros_diagnostics::{Anchor, Arg, BodyNode};
use laros_hir::visit::{BodyVisitor, walk_expr};
use laros_hir::{
    Body, Expr, ExprId, InnerBodyId, LocalOrigin, Resolution, Stmt, StmtId, ValueKind,
};

use crate::decl::{DeclDb, TypeDeclKind};
use crate::fits::is_std_named;
use crate::ty::TypeDefId;

use super::InferCtx;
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
    }

    /// A lambda runs later, and reads what's there then.
    fn visit_inner_body(&mut self, _: &Body, _: InnerBodyId) {}
}

impl InferCtx<'_> {
    /// Says so where `stmt`, which stands directly in the body, is a value that would go stale.
    pub(super) fn check_stays_true(&mut self, stmt: StmtId) {
        let body = self.body;
        let Stmt::Value {
            kind: kind @ (ValueKind::Const | ValueKind::UrlMut),
            local,
            init: Some(init),
            ..
        } = body.stmts[stmt]
        else {
            return;
        };
        // An action or a form is made once and holds its runs. What it's given is for each of them.
        let ty = self.declared_ty(local);
        if is_std_named(&ty, "Action") || is_std_named(&ty, "Form") {
            return;
        }
        let mut reads = FirstRead {
            ctx: self,
            found: None,
        };
        reads.visit_expr(body, init);
        let Some(found) = reads.found else {
            return;
        };
        let name = body.locals[local].name.clone();
        let read = Arg::Quote(Anchor::Body {
            body: self.body_ref.clone(),
            node: BodyNode::Expr(found.into_raw()),
        });
        if kind == ValueKind::UrlMut {
            self.emit_expr(found, T032::UrlDefault { name, read });
            return;
        }
        let line = format!("{} {name}", self.print_ty(&ty));
        self.emit_expr(found, T032::GoesStale { name, read, line });
    }

    /// Whether `expr` itself can change while the body lives: state, a prop, or what a store, a form or another live
    /// value holds.
    fn can_change(&self, expr: ExprId) -> bool {
        if let Some(&Resolution::Local(local)) = self.res.expr_resolutions.get(expr) {
            let origin = &self.body.locals[local].origin;
            let is_state = matches!(origin, LocalOrigin::Value(kind) if *kind != ValueKind::Const);
            return is_state || self.is_prop(local);
        }
        let Some(MemberRef::Field { owner, index }) = self.members.get(&expr) else {
            return self.field_reads.contains(&expr);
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
