//! A store and a provided value, which code reads by the name of its type (Language specification → Effects and
//! contexts → Clauses).

use laros_base::{ItemKey, ItemKind, Name};
use laros_diagnostics::{Message, messages::T033};
use laros_hir::ExprId;

use crate::decl::{DeclDb, Provided, TypeDeclKind, clause_with, may_use, shown_as};
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::assign::Code;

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
    /// lack of one has an error, the type is unknown, so that nothing else is said about the value.
    pub(super) fn type_of_provided(&mut self, expr_id: ExprId, def: &TypeDefId) -> Ty {
        let ty = Ty::adt(def.clone(), []);
        let shown_as = shown_as(self.item.kind);
        // A test provides its values itself, and nothing has a clause for its own name.
        let is_code = matches!(self.item.kind, ItemKind::Function | ItemKind::Store);
        if (!is_code && shown_as.is_none()) || def.key() == Some(self.item) {
            return ty;
        }
        let is_it = |ty: &Ty| matches!(ty.behind_null(), Ty::Adt(adt) if adt.def == *def);
        let signature = self.db.signature(self.item);
        let (requires, uses) = signature.requires_and_uses();
        // The `requires` of a page or a layout only decides who may see it.
        let is_required = shown_as.is_none() && requires.iter().any(is_it);
        if is_required {
            return ty;
        }
        let used = uses.iter().find(|ty| is_it(ty)).cloned();
        let Some(provided) = Provided::of(self.db, def) else {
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

    /// Whether the name of `key` alone makes one: a record without fields, like `NotFound`.
    fn is_built_by_its_name(&self, key: &ItemKey) -> bool {
        key.kind == ItemKind::Record
            && self.db.type_decl(key).is_some_and(
                |decl| matches!(&decl.kind, TypeDeclKind::Record { fields, .. } if fields.is_empty()),
            )
    }
}
