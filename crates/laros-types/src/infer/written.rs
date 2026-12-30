//! The places in a body that write a value down: a `url` and a `local` field, the fields of a form, and what
//! `json.stringify` takes (Language specification → Declarations → url and local; API reference → 5.2
//! and 11.1).

use laros_diagnostics::{Anchor, BodyNode, Diagnostic};
use laros_hir::{ExprId, TypeRefId, ValueKind};

use crate::decl::{DeclDb, TypeDeclKind};
use crate::fits::{KeptAs, WrittenIn, without_json_form, without_text_form};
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
        let at = Anchor::Body {
            body: self.body_ref.clone(),
            node: BodyNode::Type(written.into_raw()),
        };
        self.diagnostics
            .extend(error.map(|it| Diagnostic::new(it, at)));
    }

    /// Checks the arguments `values` of a call that writes them as JSON, with the types that it asks of them.
    pub(super) fn check_written_as_json(&mut self, values: &[(ExprId, Ty)]) {
        for (value, ty) in values {
            let ty = self.unifier.resolve_deep(ty);
            let print = |ty: &Ty| self.print_ty(ty);
            if let Some(error) = without_json_form(self.db, &ty, KeptAs::Json, print) {
                self.emit_expr(*value, error);
            }
        }
    }

    /// Checks the fields of the form that `task` sends an `input` with.
    pub(super) fn check_form_fields(&mut self, task: ExprId, input: &Ty) {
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
            let place = WrittenIn::FormField(field.name.as_str());
            let print = |ty: &Ty| self.print_ty(ty);
            if let Some(error) = without_text_form(self.db, &ty, place, print) {
                self.emit_expr(task, error);
            }
        }
    }
}
