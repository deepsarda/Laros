//! The places in a body that write a value down or read one: a `url` and a `local` field, the fields of a form, a
//! line of the log, and what functions like `json.stringify` and `http.get` take and give (Language specification →
//! Declarations → url and local; API reference → 5.2, 5.4, 11.1 and 16.1).

use laros_diagnostics::BodyNode;
use laros_hir::{DataForm, ExprId, LibraryFunction, TypeRefId, ValueKind};

use crate::decl::{DeclDb, FnSig, TypeDeclKind};
use crate::fits::{FormOf, KeptAs, WrittenIn, without_json_form, without_text_form};
use crate::ty::Ty;

use super::InferCtx;

impl InferCtx<'_> {
    /// Checks the type `ty` of a value that's declared as `kind`, which stands at `written`.
    pub(super) fn check_kept_value(&mut self, kind: ValueKind, written: TypeRefId, ty: &Ty) {
        let print = |ty: &Ty| self.print_ty(ty);
        let error = match kind {
            ValueKind::UrlMut => without_text_form(self.db, ty, WrittenIn::UrlField, print),
            ValueKind::LocalMut => without_json_form(self.db, ty, KeptAs::LocalField, print),
            ValueKind::Const | ValueKind::Mut | ValueKind::Derived | ValueKind::Source => None,
        };
        if let Some(error) = error {
            self.emit_at_node(BodyNode::Type(written.into_raw()), error);
        }
    }

    /// Checks the arguments `values` of a call that writes them as `form` says, with the types that it asks of them.
    pub(super) fn check_written_down(&mut self, form: DataForm, values: &[(ExprId, Ty)]) {
        let place = match form {
            DataForm::Json => KeptAs::Json,
            DataForm::Body => KeptAs::Body,
            DataForm::Form => return,
        };
        for (value, ty) in values {
            let ty = self.unifier.resolve_deep(ty);
            if self.password_that_goes_out(*value, &ty).is_none() {
                self.check_kept(*value, &ty, place);
            }
        }
    }

    /// Checks the type that the `call` of `function` reads from data, if it reads any: only the caller says it, as the
    /// `T` of `json.parse<T>(string text)` stands in none of the parameters.
    pub(super) fn check_read(
        &mut self,
        call: ExprId,
        callee: ExprId,
        function: &LibraryFunction,
        sig: &FnSig,
    ) {
        let is_read = |n: &usize| {
            let is_it = |ty: &Ty| matches!(ty, Ty::Param(param) if param.0 as usize == *n);
            !sig.params.iter().any(|param| param.ty.any_node(&is_it))
        };
        let Some(n) = (0..sig.type_params.len()).find(is_read) else {
            return;
        };
        // The form for one type alone gives that as it is: `http.get<HttpResponse>(url)`.
        if sig.constraints.iter().any(|it| it.param.0 as usize == n) {
            return;
        }
        let used = self.generic_uses.get(&call);
        let Some(ty) = used.and_then(|used| used.type_args.get(n).cloned()) else {
            return;
        };
        if !self.check_read_as(call, callee, &ty) {
            return;
        }
        if function.marks.data == Some(DataForm::Form) {
            self.check_form_fields(call, &ty, FormOf::Request);
        } else {
            self.check_kept(call, &ty, KeptAs::Read);
        }
    }

    /// Checks the type `ty` of what `place` writes or reads at `value`.
    pub(super) fn check_kept(&mut self, value: ExprId, ty: &Ty, place: KeptAs) {
        let ty = self.unifier.resolve_deep(ty);
        let print = |ty: &Ty| self.print_ty(ty);
        if let Some(error) = without_json_form(self.db, &ty, place, print) {
            self.emit_expr(value, error);
        }
    }

    /// Checks the fields of the `form` that's sent or read as an `input` at `at`.
    pub(super) fn check_form_fields(&mut self, at: ExprId, input: &Ty, form: FormOf) {
        let input = self.unifier.resolve_deep(input);
        let Ty::Adt(adt) = &input else { return };
        let Some(declared) = adt.def.key().and_then(|key| self.db.type_decl(key)) else {
            return;
        };
        let TypeDeclKind::Record { fields, .. } = &declared.kind else {
            return;
        };
        for field in fields {
            let ty = field.ty.subst_params(&adt.args);
            let place = WrittenIn::FormField(field.name.as_str(), form);
            let print = |ty: &Ty| self.print_ty(ty);
            if let Some(error) = without_text_form(self.db, &ty, place, print) {
                self.emit_expr(at, error);
            }
        }
    }
}
