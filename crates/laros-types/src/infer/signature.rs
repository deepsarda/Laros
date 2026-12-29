//! The code in a declaration's signature: its attributes' arguments and its defaults.

use laros_base::Name;
use laros_hir::{Expr, ExprId, LocalId, Resolution};

use crate::decl::{DeclDb, ItemSignatureKind, TypeDeclKind};
use crate::fits::FitSite;
use crate::ty::Ty;

use super::InferCtx;

impl InferCtx<'_> {
    pub(super) fn check_signature(&mut self) {
        self.read_types_of_fields();
        let entries = &self.body.signature_entries;
        for arg in entries.attribute_args() {
            // What each attribute takes isn't written down yet, so only a tag's arguments are checked.
            if !self.check_tag(arg.value) {
                let _ = self.type_expr(arg.value, Some(&Ty::Unknown));
            }
        }
        self.check_defaults(&entries.param_defaults);
        self.check_defaults(&entries.field_defaults);
    }

    /// Checks the arguments of the tag `value`, as in `@reads(Todos(owner: owner))`. `false` if it's something else.
    fn check_tag(&mut self, value: ExprId) -> bool {
        let Expr::Call { callee, args, .. } = &self.body.exprs[value] else {
            return false;
        };
        let Some(Resolution::Item(key)) = self.res.expr_resolutions.get(*callee) else {
            return false;
        };
        let signature = self.db.signature(key);
        let ItemSignatureKind::Tag { params } = &signature.kind else {
            return false;
        };
        let name = key.name.ident().map_or("tag", Name::as_str);
        let params: Vec<_> = (params.iter())
            .map(|param| (param.name.clone(), param.ty.clone(), param.has_default))
            .collect();
        self.check_args_simple(value, name, &params, args);
        self.expr_ty.insert(value, Ty::Unknown);
        true
    }

    /// Checks each default against the type of its parameter, prop or field.
    pub(super) fn check_defaults(&mut self, defaults: &[(LocalId, ExprId)]) {
        for &(local, value) in defaults {
            let declared = self.local_ty.get(local).cloned().unwrap_or(Ty::Unknown);
            self.check_expr(value, &declared, FitSite::Normal);
        }
    }

    fn read_types_of_fields(&mut self) {
        if self.body.fields.is_empty() {
            return;
        }
        let Some(declared) = self.db.type_decl(self.item) else {
            return;
        };
        if let TypeDeclKind::Record { fields, .. } | TypeDeclKind::Collection { fields } =
            &declared.kind
        {
            for (&local, field) in self.body.fields.iter().zip(fields) {
                self.local_ty.insert(local, field.ty.clone());
            }
        }
    }
}
