//! A store and a provided value, which code reads by the name of its type (Language specification → Effects and
//! contexts → Clauses).

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::messages::{T010, T033};
use laros_diagnostics::{Arg, Message, NoteId};
use laros_hir::{Expr, ExprId};

use crate::cases::Union;
use crate::decl::{DeclDb, Provided, TypeDeclKind, clause_with, may_use, shown_as};
use crate::library::is_a_module;
use crate::packages::is_of_a_package;
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::assign::Code;
use super::cases_left::CasesLeft;

impl InferCtx<'_> {
    /// Whether a `uses` of the declaration names a type that isn't known. That has its error there, and a name in
    /// the body that isn't known either may be the same one.
    pub(super) fn uses_an_unknown_type(&self) -> bool {
        let signature = self.db.signature(self.item);
        let (_, uses) = signature.requires_and_uses();
        uses.iter().any(Ty::contains_unknown)
    }

    /// The type `def`, whose value `expr_id` reads by its name. If it's a store or has a provider, the declaration needs
    /// a clause for it, and a page, a layout or a component never reads who is signed in. Where the clause or the
    /// lack of one has an error, the type is unknown, so that nothing else is said about the value. The name of a type
    /// that nothing provides is no value, except for a record without fields.
    pub(super) fn type_of_provided(&mut self, expr_id: ExprId, def: &TypeDefId) -> Ty {
        let ty = Ty::adt(def.clone(), []);
        let shown_as = shown_as(self.item.kind);
        let is_it = |ty: &Ty| matches!(ty.behind_null(), Ty::Adt(adt) if adt.def == *def);
        let signature = self.db.signature(self.item);
        let (requires, uses) = signature.requires_and_uses();
        let provided = Provided::of(self.db, def);
        // Where a clause names it, or it has nothing of the name behind it, that's the error.
        if provided.is_none()
            && !requires.iter().chain(uses).any(is_it)
            && (def.key()).is_some_and(|it| it.kind.is_type() && !self.is_built_by_its_name(it))
            && (self.name_behind(expr_id))
                .is_none_or(|name| self.has_member(&ty, &CasesLeft::All, name))
        {
            return self.type_of_a_types_name(expr_id, def, def.name());
        }
        // A test provides its values itself, and nothing has a clause for its own name.
        let is_code = matches!(self.item.kind, ItemKind::Function | ItemKind::Store);
        if (!is_code && shown_as.is_none()) || def.key() == Some(self.item) {
            return ty;
        }
        // The `requires` of a page or a layout only decides who may see it.
        let is_required = shown_as.is_none() && requires.iter().any(is_it);
        if is_required {
            return ty;
        }
        let used = uses.iter().find(|ty| is_it(ty)).cloned();
        let Some(provided) = provided else {
            return used.unwrap_or(ty);
        };
        if let Some(used) = used {
            let may_be_null = matches!(used, Ty::Nullable(_));
            let is_right = may_be_null == (provided != Provided::Always)
                && (shown_as.is_none() || provided != Provided::OrRefusal);
            return if is_right { used } else { Ty::Unknown };
        }
        if def.key().is_some_and(|key| self.is_built_by_its_name(key)) {
            return ty;
        }
        let value = def.name();
        if let (Provided::OrRefusal, Some(place)) = (provided, shown_as) {
            self.emit_expr(expr_id, T033::VisitorRead { place, value });
            return Ty::Unknown;
        }
        let may_use = shown_as.is_some() || self.db.item(self.item).is_some_and(|it| may_use(&it));
        let written = self.db.signature_body(self.item);
        let uses = |added: &str| clause_with(&written, "uses", added);
        let error: Message = match provided {
            Provided::Unknown => return ty,
            _ if !may_use => {
                let function = if let Code::Function(name) = &self.scope.running.code
                    && self.item.kind == ItemKind::Store
                {
                    Some(name)
                } else {
                    self.item.name.ident()
                };
                let function = function.cloned().unwrap_or_else(Name::missing);
                T033::ReadInAHelper { function, value }.into()
            }
            Provided::Always if shown_as.is_none() && matches!(def, TypeDefId::Std(_)) => {
                T033::OnlyWhereItsShown { value }.into()
            }
            Provided::Always => {
                let uses = uses(value);
                T033::ClauseMissing { value, uses }.into()
            }
            Provided::OrNone => {
                let uses = uses(&format!("{value}?"));
                T033::ClauseMissingMaybe { value, uses }.into()
            }
            Provided::OrRefusal => {
                let uses = uses(&format!("{value}?"));
                let requires = clause_with(&written, "requires", value);
                T033::ClauseMissingGate {
                    value,
                    requires,
                    uses,
                }
                .into()
            }
        };
        // One clause is enough for all of them.
        if self.diagnostics.iter().all(|it| it.message != error) {
            self.emit_expr(expr_id, error);
        }
        Ty::Unknown
    }

    /// Says at `expr_id` that `name`, that of the type `def`, stands where a value goes, as in `Admin a = Admin`, and
    /// how code makes one (Language specification → Expressions → Type names as values). The type is unknown, so
    /// that nothing else is said about it.
    pub(super) fn type_of_a_types_name(
        &mut self,
        expr_id: ExprId,
        def: &TypeDefId,
        name: &str,
    ) -> Ty {
        let error: Message = if let Some(union) = Union::of(self.db, &Ty::adt(def.clone(), [])) {
            let cases = Arg::names(NoteId::Names, union.names_to_write());
            T010::UnionForAValue { name, cases }.into()
        } else {
            match def.as_item().map(|key| key.kind) {
                Some(ItemKind::Record) => T010::RecordForAValue { name }.into(),
                Some(_) if is_of_a_package(def) => T010::RecordForAValue { name }.into(),
                Some(ItemKind::Newtype) => T010::NewtypeForAValue { name }.into(),
                _ if matches!(def, TypeDefId::Std(id) if is_a_module(*id)) => {
                    T010::ModuleForAValue { name }.into()
                }
                _ => T010::TypeForAValue { name }.into(),
            }
        };
        self.emit_expr(expr_id, error);
        Ty::Unknown
    }

    /// What stands behind the `.` after `expr_id`: `name` in `Admin.name`. One walk through the body finds all of them,
    /// so that a body with many names of types takes no longer for each.
    pub(super) fn name_behind(&self, expr_id: ExprId) -> Option<&Name> {
        let names = self.names_behind.get_or_init(|| {
            let fields = self.body.exprs.iter().filter_map(|(_, it)| {
                let Expr::Field { base, name, .. } = it else {
                    return None;
                };
                Some((*base, name))
            });
            fields.collect()
        });
        names.get(&expr_id).copied()
    }

    /// Whether the name of `key` alone makes one: a record without fields, like `NotFound`.
    fn is_built_by_its_name(&self, key: &ItemKey) -> bool {
        key.kind == ItemKind::Record
            && self.db.type_decl(key).is_some_and(
                |decl| matches!(&decl.kind, TypeDeclKind::Record { fields, .. } if fields.is_empty()),
            )
    }
}
