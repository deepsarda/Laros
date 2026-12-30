//! The fields of a form and a draft: `form.title` is a `Field<T>`, which gives its value wherever something else
//! than a `Field` is wanted (API reference → Forms, "A form's members", and Drafts).

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T015;
use laros_hir::{ExprId, LibraryFile, LibraryOwner};

use crate::decl::{DeclDb, TypeDeclKind};
use crate::fits::{as_async_ty, as_field_ty, std_adt_named, value_of_field};
use crate::library::members_of;
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::member::Member;
use super::narrow::NarrowEnv;
use super::result::MemberRef;

/// The record whose fields a value of the type `def<args>` has as `Field`s: what a form fills in, and what a
/// draft edits.
pub(super) fn record_of_fields<'a>(def: &TypeDefId, args: &'a [Ty]) -> Option<&'a Ty> {
    let has_fields = def.is_std_named("Form") || def.is_std_named("Draft");
    args.first().filter(|_| has_fields)
}

impl InferCtx<'_> {
    /// The `Field` called `name` of a form or a draft of the type `def<args>`.
    pub(super) fn field_of_form(
        &self,
        def: &TypeDefId,
        args: &[Ty],
        name: &Name,
    ) -> Option<Member> {
        let (owner, args) = members_of(record_of_fields(def, args)?)?;
        let decl = self.db.type_decl(owner.key()?)?;
        let TypeDeclKind::Record { fields, .. } = &decl.kind else {
            return None;
        };
        let index = fields.iter().position(|field| field.name == *name)?;
        let ty = std_adt_named("Field", [fields[index].ty.subst_params(args)]);
        let member = MemberRef::FormField { owner, index };
        Some(Member::Value { member, ty })
    }

    /// The names that [`field_of_form`](Self::field_of_form) finds a field by.
    pub(super) fn names_of_form_fields(&self, def: &TypeDefId, args: &[Ty]) -> Vec<Name> {
        let record = record_of_fields(def, args).and_then(members_of);
        record.map_or_else(Vec::new, |(owner, _)| self.declared_names(&owner, None))
    }

    /// Checks the record of the form or the draft that `made` is, or an `Async` of one, which `made_of` makes: a field
    /// can't have the name of a member that the form has itself, like `status` (API reference → 11.1).
    pub(super) fn check_names_of_form_fields(&mut self, made_of: ExprId, made: &Ty) {
        let made = self.unifier.resolve_deep(made);
        let Ty::Adt(made) = as_async_ty(&made).unwrap_or(&made) else {
            return;
        };
        let (Some(record), TypeDefId::Std(id)) =
            (record_of_fields(&made.def, &made.args), &made.def)
        else {
            return;
        };
        let mut own = self.declared_names(&made.def, None);
        own.extend(LibraryFile::names_of_functions(LibraryOwner::Std(*id), true).cloned());
        let mut fields = self.names_of_form_fields(&made.def, &made.args);
        fields.retain(|field| own.contains(field));
        let own: Vec<String> = own.iter().map(|name| format!("`{name}`")).collect();
        for field in fields {
            let error = T015::OwnNameOfForm {
                record: Arg::Ty(self.print_ty(record)),
                field,
                what: id.name().to_lowercase(),
                own: own.join(", "),
            };
            self.emit_expr(made_of, error);
        }
    }

    /// The names of the members that a `Field` has of its own.
    pub(super) fn names_of_a_field(&self) -> Vec<Name> {
        let field = std_adt_named("Field", [Ty::Unknown]);
        members_of(&field).map_or_else(Vec::new, |(def, _)| self.declared_names(&def, None))
    }

    /// Types `expr` as it stands, for a place that takes a `Field` itself, like `field=` on an `<input>`:
    /// `form.photo` is a `Field<Upload>` here, also where a test said more about its value. What isn't a `Field`
    /// has the type that it has everywhere.
    pub(super) fn type_unread(&mut self, expr: ExprId) -> Ty {
        let ty = laros_base::maybe_grow(|| self.type_expr_inner(expr, None));
        let ty = self.with_throw(expr, ty);
        self.types.field_reads.remove(&expr);
        self.record_expr_ty(expr, ty)
    }

    /// Types `base` for the member `name` behind it at `access`. A `Field` has members of its own, like `check`,
    /// and those of its value.
    pub(super) fn type_base(&mut self, access: ExprId, base: ExprId, name: &Name) -> Ty {
        let ty = self.type_unread(base);
        let field = ty.behind_null();
        if as_field_ty(field).is_none() || self.has_member(field, None, name) {
            return ty;
        }
        let value = self.read_field(base, ty.clone(), None);
        let value = self.record_expr_ty(base, value);
        if !self.has_member(&value, None, name)
            && self.report_member_word(access, base, ty.behind_null(), name)
        {
            return Ty::Unknown;
        }
        value
    }

    /// What `expr` of the type `ty` gives where an `expected` is wanted: the value of a `Field`, as far as a test
    /// around it knows it, unless a `Field` is what's wanted. Anything else is what it is.
    pub(super) fn read_field(&mut self, expr: ExprId, ty: Ty, expected: Option<&Ty>) -> Ty {
        self.types.field_reads.remove(&expr);
        let Some(of) = as_field_ty(ty.behind_null()) else {
            return ty;
        };
        if expected.is_some_and(|expected| as_field_ty(expected.behind_null()).is_some()) {
            return ty;
        }
        self.types.field_reads.insert(expr);
        let mut value = value_of_field(of);
        if matches!(ty, Ty::Nullable(_)) {
            value = Ty::nullable(value);
        }
        match NarrowEnv::expr_place(self.body, self.res, expr) {
            Some(place) => self.type_of_place(expr, &place, value),
            None => value,
        }
    }
}
