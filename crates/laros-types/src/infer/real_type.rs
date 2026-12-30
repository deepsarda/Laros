//! The steps in a body that need a value's real type, which generic code doesn't know (Language specification → Types →
//! Where a type parameter can't go).

use laros_base::Name;
use laros_diagnostics::messages::T038;
use laros_diagnostics::{Anchor, Arg, BodyNode, Diagnostic};
use laros_hir::{Expr, ExprId, TypeRefId};

use crate::decl::DeclDb;
use crate::ty::{Ty, TypeParamId};

use super::InferCtx;
use super::assign::Code;

impl InferCtx<'_> {
    /// Checks a `value` that `log` hides by its type.
    pub(super) fn check_logged(&mut self, value: ExprId, ty: &Ty) {
        let ty = self.unifier.resolve_deep(ty);
        if let Some(param) = ty.first_param() {
            let (function, param) = self.generic_code_around(param);
            let ty = Arg::Ty(self.print_ty(&ty));
            self.emit_expr(
                value,
                T038::Logged {
                    ty,
                    function,
                    param,
                },
            );
        }
    }

    /// Checks a `value` that a package gave, and that's read from JavaScript as a `ty`. Gives whether it can be.
    pub(super) fn check_read_from_package(&mut self, value: ExprId, ty: &Ty) -> bool {
        let mut read = value;
        while let Expr::Try(inner) | Expr::Call { callee: inner, .. } = &self.body.exprs[read] {
            read = *inner;
        }
        self.check_read_as(value, read, ty)
    }

    /// Checks the type `ty` that `read` makes a value of, at the expression `at`. Gives whether it's a real one.
    pub(super) fn check_read_as(&mut self, at: ExprId, read: ExprId, ty: &Ty) -> bool {
        let ty = self.unifier.resolve_deep(ty);
        let Some(param) = ty.first_param() else {
            return true;
        };
        let (function, _) = self.generic_code_around(param);
        let ty = Arg::Ty(self.print_ty(&ty));
        let call = Arg::Quote(Anchor::Body {
            body: self.body_ref.clone(),
            node: BodyNode::Expr(read.into_raw()),
        });
        self.emit_expr(at, T038::Decoded { call, ty, function });
        false
    }

    /// Checks the type `written` of a `local` value, which is read back by it.
    pub(super) fn check_read_back(&mut self, written: TypeRefId, ty: &Ty) {
        if let Some(param) = ty.first_param() {
            let (_, param) = self.generic_code_around(param);
            let ty = Arg::Ty(self.print_ty(ty));
            let at = Anchor::Body {
                body: self.body_ref.clone(),
                node: BodyNode::Type(written.into_raw()),
            };
            self.diagnostics
                .push(Diagnostic::new(T038::Local { ty, param }, at));
        }
    }

    /// Checks a `value` that goes to a package, which gets no labeled one. Gives whether its type can tell.
    pub(super) fn check_leaving(&mut self, value: ExprId, ty: &Ty) -> bool {
        let Some(param) = ty.first_param() else {
            return true;
        };
        let (function, param) = self.generic_code_around(param);
        let ty = Arg::Ty(self.print_ty(ty));
        let error = T038::Leaves {
            ty,
            function,
            param,
        };
        self.emit_expr(value, error);
        false
    }

    /// The names of the function or the component that has the type parameter `param`, and of `param` itself.
    fn generic_code_around(&self, param: TypeParamId) -> (Name, Name) {
        let n = param.0 as usize;
        let of_the_item = self.db.signature(self.item).type_params().len();
        let function = if let Code::Function(name) = &self.scope.running.code
            && n >= of_the_item
        {
            Some(name)
        } else {
            self.item.name.ident()
        };
        let function = function.cloned().unwrap_or_else(Name::missing);
        let param = self.around.type_params.get(n).cloned();
        (function, param.unwrap_or_else(Name::missing))
    }
}
