//! The code in a declaration's signature: its attributes' arguments and its defaults.

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::messages::{T014, T015};
use laros_diagnostics::{Arg, nearest_name};
use laros_hir::{
    AttrArgs, CallArg, Expr, ExprId, LibraryFile, LibraryOwner, LocalId, Resolution,
    params_of_attribute,
};

use crate::decl::{DeclDb, ItemSignatureKind, TypeDeclKind, without_failure};
use crate::fits::{FitSite, as_list_ty};
use crate::library::members_of;
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;

impl InferCtx<'_> {
    pub(super) fn check_signature(&mut self) {
        self.read_types_of_fields();
        let entries = &self.body.signature_entries;
        for (attr, args) in entries.attributes() {
            self.check_args_of_attribute(attr, args.as_deref().unwrap_or_default());
        }
        self.check_defaults(&entries.param_defaults);
        self.check_defaults(&entries.field_defaults);
    }

    /// The attributes of a declaration in a body.
    pub(super) fn check_args_of_attributes(&mut self, attributes: &[AttrArgs]) {
        for AttrArgs { attr, args } in attributes {
            self.check_args_of_attribute(attr, args.as_deref().unwrap_or_default());
        }
    }

    /// Checks the type of each argument of `@attr`, which the library's `attributes.lr` declares. Whether all of them
    /// are there is seen in the file's text.
    fn check_args_of_attribute(&mut self, attr: &Name, args: &[CallArg]) {
        let forms = LibraryFile::forms(LibraryOwner::Attributes, attr, false);
        for (arg, param) in args.iter().zip(params_of_attribute(attr, args)) {
            let Some(param) = param else {
                self.read_args(std::slice::from_ref(arg));
                continue;
            };
            let types = forms.iter().filter_map(|form| {
                let signature = self.db.signature(&form.key);
                let ItemSignatureKind::Function(sig) = &signature.kind else {
                    return None;
                };
                let open = vec![Ty::Unknown; sig.type_params.len()];
                let ty = sig.params.get(param.index)?.ty.subst_params(&open);
                Some(match as_list_ty(&ty) {
                    Some(item) if param.is_many => item.clone(),
                    _ => ty,
                })
            });
            let types: Vec<Ty> = types.collect();
            if types.iter().any(|ty| self.is_name_for(arg.value, ty)) {
                self.expr_ty.insert(arg.value, Ty::Unknown);
                continue;
            }
            self.check_field_of_what_it_gives(arg.value);
            let is_lambda = matches!(self.body.exprs[arg.value], Expr::Lambda(_));
            let mut fitting = types
                .iter()
                .filter(|ty| matches!(ty, Ty::Fn(_)) == is_lambda);
            let ty = fitting.next().or(types.first()).unwrap_or(&Ty::Unknown);
            self.check_expr(arg.value, ty, FitSite::Normal);
        }
    }

    /// Checks `value` where it's a field's bare name, as in `@identity(user: userId)`: in front of a function, one of
    /// the record that the function gives.
    fn check_field_of_what_it_gives(&mut self, value: ExprId) {
        let signature = self.db.signature(self.item);
        let ItemSignatureKind::Function(function) = &signature.kind else {
            return;
        };
        let given = without_failure(&function.return_ty).behind_null();
        let def = members_of(given).map(|(def, _)| def);
        let declared = def.as_ref().and_then(TypeDefId::key);
        let declared = declared.and_then(|key| self.db.type_decl(key));
        let (Some(TypeDeclKind::Record { fields, .. }), Expr::Path(path)) = (
            declared.as_ref().map(|it| &it.kind),
            &self.body.exprs[value],
        ) else {
            return;
        };
        let is_field = self.res.expr_resolutions.get(value) == Some(&Resolution::FieldWaiting);
        let names = || fields.iter().map(|it| it.name.as_str());
        let Some(name) = path.segments.last().filter(|_| is_field) else {
            return;
        };
        if names().any(|it| it == name.as_str()) {
            return;
        }
        let (record, field) = (Arg::Ty(self.print_ty(given)), name.clone());
        if let Some(near) = nearest_name(name.as_str(), names()).map(Name::new) {
            let (ty, name) = (record, field);
            self.emit_expr(value, T014::Near { ty, name, near });
        } else {
            self.emit_expr(value, T015::UnknownField { record, field });
        }
    }

    /// Whether `value` names what a parameter of the type `ty` takes, one of the types in `attributes.lr` that no
    /// value has: a tag, whose own arguments are checked here, a type, or a name that no code declares.
    fn is_name_for(&mut self, value: ExprId, ty: &Ty) -> bool {
        let Ty::Adt(adt) = ty else { return false };
        let TypeDefId::Item(wanted) = &adt.def else {
            return false;
        };
        let callee = if let Expr::Call { callee, .. } = &self.body.exprs[value] {
            *callee
        } else {
            value
        };
        let is_bare = matches!(self.body.exprs[value], Expr::Path(_));
        let named = self.res.expr_resolutions.get(callee);
        match (wanted.name.ident().map(Name::as_str), named) {
            // A lint, a field, or a destination, which name lookup leaves to others.
            (Some("Name" | "Lint" | "Tag"), None) => is_bare,
            (Some("Tag"), Some(Resolution::Item(key))) if key.kind == ItemKind::Tag => {
                self.check_tag(value, key);
                true
            }
            (Some("TypeName"), Some(Resolution::Item(key))) => is_bare && key.kind.is_type(),
            (_, named) => named == Some(&Resolution::Unknown),
        }
    }

    /// Checks the arguments of the tag `key`, as in `@reads(Todos(owner: owner))`. Without any, `value` means every
    /// value of the tag.
    fn check_tag(&mut self, value: ExprId, key: &ItemKey) {
        let Expr::Call { args, .. } = &self.body.exprs[value] else {
            return;
        };
        let signature = self.db.signature(key);
        let ItemSignatureKind::Tag { params } = &signature.kind else {
            return;
        };
        let name = key.name.ident().map_or("tag", Name::as_str);
        let params: Vec<_> = (params.iter())
            .map(|param| (param.name.clone(), param.ty.clone(), param.has_default))
            .collect();
        self.check_args_simple(value, name, &params, args);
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
