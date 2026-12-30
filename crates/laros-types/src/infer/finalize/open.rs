//! The type arguments that nothing in a body says (Types → Generics, rule 5).

use laros_base::Name;
use laros_diagnostics::messages::T013;
use laros_diagnostics::{Anchor, Arg, BodyNode, NoteId};
use laros_hir::visit::{BodyVisitor, walk_body, walk_expr};
use laros_hir::{Body, Expr, ExprId};

use crate::decl::DeclDb;
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::unify::vars_of;

/// Looks for the cases and the record literals whose type is still open. One inside an expression with an error is
/// left out, since the error may be why.
struct OpenValues<'a, 'b> {
    ctx: &'a InferCtx<'b>,
    found: Vec<ExprId>,
}

impl BodyVisitor for OpenValues<'_, '_> {
    fn visit_expr(&mut self, body: &Body, expr: ExprId) {
        let here = BodyNode::Expr(expr.into_raw());
        let is_here = |at: &Anchor| matches!(at, Anchor::Body { node, .. } if *node == here);
        if self
            .ctx
            .diagnostics
            .iter()
            .any(|error| is_here(&error.anchor))
        {
            return;
        }
        let is_made = self.ctx.types.cases.contains_key(&expr)
            || matches!(body.exprs[expr], Expr::Record { .. });
        if is_made && self.ctx.is_open(expr) {
            self.found.push(expr);
        }
        walk_expr(self, body, expr);
    }
}

impl InferCtx<'_> {
    /// Asks for the type arguments that are still open once the whole body is read: in
    /// `log.info("a", b: Result.Ok(1))`, nothing says what the type of the error is.
    pub(super) fn ask_for_open_type_args(&mut self) {
        let has_open = {
            let mut exprs = self.types.expr_ty.iter().map(|(expr, _)| expr);
            exprs.any(|expr| self.is_open(expr))
        };
        if !has_open {
            return;
        }
        let mut open = OpenValues {
            ctx: self,
            found: Vec::new(),
        };
        walk_body(&mut open, self.body);
        for value in open.found {
            self.ask_for_type_args_of(value);
        }
    }

    /// Whether the type of `expr` is known but for a part that nothing says. Where another part isn't known, that has an
    /// error.
    fn is_open(&self, expr: ExprId) -> bool {
        let ty = self.types.expr_ty.get(expr).filter(|ty| ty.contains_var());
        ty.is_some_and(|ty| {
            let ty = self.unifier.resolve_deep(ty);
            ty.contains_var() && !ty.contains_unknown()
        })
    }

    /// Gives `value` its error, unless the one of a value around it or before it asks for the same.
    fn ask_for_type_args_of(&mut self, value: ExprId) {
        let ty = self.types.expr_ty.get(value);
        let Some(ty) = ty.map(|ty| self.unifier.resolve_deep(ty)) else {
            return;
        };
        let Ty::Adt(adt) = &ty else {
            return;
        };
        let Some(signature) = adt.def.key().map(|key| self.db.signature(key)) else {
            return;
        };
        let mut open: Vec<Name> = Vec::new();
        let mut args: Vec<Box<str>> = Vec::new();
        for (param, arg) in signature.type_params().iter().zip(&adt.args) {
            if matches!(arg, Ty::Var(_)) {
                open.push(param.name.clone());
                args.push(param.name.as_str().into());
            } else {
                args.push(self.print_ty(arg));
            }
        }
        let ty_as_text = format!("{}<{}>", adt.def.name(), args.join(", "));
        let (of, code) = (Arg::Ty(ty_as_text.into()), self.quote(value));
        match &open[..] {
            [] => return,
            [param] => {
                let param = param.clone();
                self.emit_expr(value, T013::OpenTypeArg { param, of, code });
            }
            _ => {
                let params = NoteId::Names.with(open);
                self.emit_expr(value, T013::OpenTypeArgs { params, of, code });
            }
        }
        for var in vars_of(&ty) {
            self.unifier.bind(var, Ty::Unknown);
        }
    }
}
