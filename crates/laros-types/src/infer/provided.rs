//! A store and a provided value, which code reads by the name of its type (Language specification → Effects and
//! contexts → Clauses).

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::{Message, messages::T033};
use laros_hir::ExprId;

use crate::decl::{DeclDb, Provided, TypeDeclKind, may_use, shown_as};
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::assign::Code;

impl InferCtx<'_> {
    /// The type of the store or the provided value that has the type `ty`. Under `uses Viewer?` it's a `Viewer?`,
    /// since nobody may be signed in.
    pub(super) fn type_of_provided(&self, ty: Ty) -> Ty {
        let nullable = Ty::nullable(ty.clone());
        if self.is_used(|used| *used == nullable) {
            nullable
        } else {
            ty
        }
    }

    /// Whether a `uses` of the declaration names a type that isn't known. That has its error there, and a name in
    /// the body that isn't known either may be the same one.
    pub(super) fn uses_an_unknown_type(&self) -> bool {
        self.is_used(Ty::contains_unknown)
    }

    fn is_used(&self, is_it: impl Fn(&Ty) -> bool) -> bool {
        let signature = self.db.signature(self.item);
        signature.requires_and_uses().1.iter().any(is_it)
    }

    /// Checks that `key`, which `expr_id` reads by its name, may be read here if it's a store or has a provider.
    /// The declaration needs a clause for it, and a page, a layout or a component never reads who is signed in.
    pub(super) fn check_provided(&mut self, expr_id: ExprId, key: &ItemKey) {
        let shown_as = shown_as(self.item.kind);
        // A test provides its values itself, and nothing has a clause for its own name.
        let is_code = matches!(self.item.kind, ItemKind::Function | ItemKind::Store);
        if (!is_code && shown_as.is_none()) || key == self.item {
            return;
        }
        let def = TypeDefId::Item(key.clone());
        let is_it = |ty: &Ty| matches!(ty.behind_null(), Ty::Adt(adt) if adt.def == def);
        let signature = self.db.signature(self.item);
        let (requires, uses) = signature.requires_and_uses();
        // The `requires` of a page or a layout only decides who may see it.
        let is_required = shown_as.is_none() && requires.iter().any(is_it);
        if is_required || uses.iter().any(is_it) || self.is_built_by_its_name(key) {
            return;
        }
        let Some(provided) = Provided::of(self.db, &def) else {
            return;
        };
        let value = def.name();
        if let (Provided::OrRefusal, Some(place)) = (provided, shown_as) {
            self.emit_expr(expr_id, T033::VisitorRead { place, value });
            return;
        }
        let may_use = shown_as.is_some() || self.db.item(self.item).is_some_and(|it| may_use(&it));
        let error: Message = match provided {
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
            Provided::Always => T033::ClauseMissing { value }.into(),
            Provided::OrNone => T033::ClauseMissingMaybe { value }.into(),
            Provided::OrRefusal => T033::ClauseMissingGate { value }.into(),
        };
        // One clause is enough for all of them.
        if self.diagnostics.iter().all(|it| it.message != error) {
            self.emit_expr(expr_id, error);
        }
    }

    /// Whether the name of `key` alone makes one: a record without fields, like `NotFound`.
    fn is_built_by_its_name(&self, key: &ItemKey) -> bool {
        key.kind == ItemKind::Record
            && self.db.type_decl(key).is_some_and(
                |decl| matches!(&decl.kind, TypeDeclKind::Record { fields, .. } if fields.is_empty()),
            )
    }
}
