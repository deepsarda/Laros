//! The name of a field as a value: the `confirm` of `FieldError { field: confirm, … }`, which only a `@validate`
//! method makes (Language specification → Expressions → Type names as values; API reference → 11.1).

use laros_base::Name;
use laros_diagnostics::messages::{T010, T015, T018};
use laros_diagnostics::{Arg, BodyNode, Diagnostic, Edit};
use laros_hir::{Body, Expr, ExprId, Literal};

use crate::cases::Union;
use crate::decl::{DeclDb, FieldDecl, TypeDeclKind, is_marked};
use crate::fits::{as_list_ty, peel_pii, std_adt_named};
use crate::library::members_of;
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::near_names::{name_in, near_of};

/// The record whose fields a value of the type `names` names.
fn record_of_names(names: &Ty) -> Option<&Ty> {
    let Ty::Adt(names) = names.behind_null() else {
        return None;
    };
    let is_name = names.def.is_std_named("FieldName");
    names.args.first().filter(|_| is_name)
}

/// The name that `value` of `body` is, when it's one and nothing more.
fn written_name(body: &Body, value: ExprId) -> Option<Name> {
    let Expr::Path(path) = &body.exprs[value] else {
        return None;
    };
    let name = path.segments.last().filter(|name| !name.is_missing());
    name.cloned()
}

impl InferCtx<'_> {
    /// The fields that `literal` can give if `def`, which declares `declared`, is `FieldError`: they name the fields
    /// of the record that's checked here, and of what its list `field:` holds.
    pub(super) fn fields_of_field_error(
        &mut self,
        literal: ExprId,
        def: &TypeDefId,
        declared: &[FieldDecl],
        written: &[(Name, ExprId)],
    ) -> Option<Vec<FieldDecl>> {
        if !def.is_std_named("FieldError") {
            return None;
        }
        let value = written.iter().find(|(name, _)| name.as_str() == "field");
        let marked = value.and_then(|(_, value)| written_name(self.body, *value));
        let item = self.db.item(self.item);
        let record = if item.is_some_and(|item| is_marked(&item, "validate")) {
            self.self_ty.clone()
        } else {
            let field = marked.clone().unwrap_or_else(|| Name::new("email"));
            self.emit_expr(literal, T018::FieldErrorOutsideValidate { field });
            None
        };
        let marked = record.as_ref().zip(marked).and_then(|(record, marked)| {
            let of_record = self.fields_of_record(record)?;
            of_record.into_iter().find(|(name, _)| *name == marked)
        });
        let listed = marked.as_ref().and_then(|(_, ty)| {
            let (ty, _) = peel_pii(ty.behind_null());
            as_list_ty(ty.behind_null()).cloned()
        });
        let given = |wanted: &str| {
            let is_given = |value: ExprId| self.body.exprs[value] != Expr::Null;
            let mut written = written.iter();
            written.position(|(name, value)| name.as_str() == wanted && is_given(*value))
        };
        let (item, of_item) = (given("item"), given("itemField"));
        let single = marked.filter(|(_, ty)| listed.is_none() && !ty.contains_unknown());
        if let Some(at) = item.or(of_item).filter(|_| record.is_some()) {
            let at = name_in(literal, at);
            if let Some((field, _)) = single {
                self.emit_name(at, T015::ItemOfNoList { field }.into(), None);
            } else if item.is_none() {
                self.emit_name(at, T015::ItemFieldWithoutItem {}.into(), None);
            }
        }
        let mut fields = declared.to_vec();
        for field in &mut fields {
            let of = match field.name.as_str() {
                "field" => &record,
                "itemField" => &listed,
                _ => continue,
            };
            let of = of.clone().unwrap_or(Ty::Unknown);
            field.ty = Ty::nullable(std_adt_named("FieldName", [of]));
        }
        Some(fields)
    }

    /// Checks the `@field(email, "…")` in front of the cases of the union `error`, which the form of a `record` that
    /// `made_of` makes can fail with: the form puts the message on that field (API reference → 11.1). Several forms may
    /// share a union, which names none of their records, so the error is at the form.
    pub(super) fn check_fields_of_cases(&mut self, made_of: ExprId, record: &Ty, error: &Ty) {
        let union = Union::of(self.db, error);
        let (Some(union), Some(names)) = (union, self.names_of_fields(record)) else {
            return;
        };
        let Some(body) = union.def().key().map(|key| self.db.signature_body(key)) else {
            return;
        };
        let marks = body.signature_entries.union_attr_args.iter();
        for mark in marks.filter(|mark| mark.attr.as_str() == "field") {
            let first = mark.args.iter().flatten().next();
            let field = first.and_then(|arg| written_name(&body, arg.value));
            if let Some(field) = field.filter(|field| !names.contains(field))
                && let Some(case) = union.case(mark.member)
            {
                let near = near_of(&field, &names).or_else(|| names.first().cloned());
                let error = T015::NoFieldOfCase {
                    case: case.name,
                    record: Arg::Ty(self.print_ty(record)),
                    near: near.unwrap_or_else(|| field.clone()),
                    field,
                };
                self.emit_expr(made_of, error);
            }
        }
    }

    /// The type of the bare `name` at `expr`, which is a field's where a `FieldName` is `expected`.
    pub(super) fn type_field_name(
        &mut self,
        expr: ExprId,
        name: Option<&Name>,
        expected: Option<&Ty>,
    ) -> Ty {
        let Some(expected) = expected.map(Ty::behind_null) else {
            return Ty::Unknown;
        };
        if let (Some(name), Some(record)) = (name, record_of_names(expected))
            && let Some(names) = self.names_of_fields(record)
            && !names.contains(name)
        {
            let node = BodyNode::Expr(expr.into_raw());
            self.emit_no_field(node, record, name, &names, &names);
        }
        expected.clone()
    }

    /// Gives `expr` its error where the name of a field is `expected` and `expr` is a text with that name, or the
    /// field's value: `"confirm"`, `self.confirm`. Gives whether it is one.
    pub(super) fn emit_field_by_name(&mut self, expr: ExprId, expected: &Ty) -> bool {
        let written = &self.body.exprs[expr];
        let written = if let Expr::Lit(Literal::String(text)) = written {
            Some(Name::new(text))
        } else if let Expr::Field { base, name, .. } = written
            && self.body.exprs[*base] == Expr::SelfValue
        {
            Some(name.clone())
        } else {
            None
        };
        let names = record_of_names(expected).and_then(|record| self.names_of_fields(record));
        let (Some(name), Some(names)) = (written, names) else {
            return false;
        };
        if !names.contains(&name) {
            return false;
        }
        let at = self.anchor_at(BodyNode::Expr(expr.into_raw()));
        let edit = Edit::unsafe_replace(at.clone(), name.as_str());
        let error = Diagnostic::new(T010::FieldNameNotBare { name }, at);
        self.diagnostics.push(error.with_edit(edit));
        true
    }

    fn names_of_fields(&self, record: &Ty) -> Option<Vec<Name>> {
        let fields = self.fields_of_record(record)?;
        Some(fields.into_iter().map(|(name, _)| name).collect())
    }

    /// The fields of `record` with their types. `None` where one may be lost.
    fn fields_of_record(&self, record: &Ty) -> Option<Vec<(Name, Ty)>> {
        let (def, args) = members_of(record)?;
        let decl = self.db.type_decl(def.key()?)?;
        let TypeDeclKind::Record { fields, .. } = &decl.kind else {
            return None;
        };
        let typed = |field: &FieldDecl| (field.name.clone(), field.ty.subst_params(args));
        (!decl.has_lost_part).then(|| fields.iter().map(typed).collect())
    }
}
