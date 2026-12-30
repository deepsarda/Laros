//! Who may steer a live value (Language specification → Types → Live types, rules 1 and 6).

use laros_base::{ItemKind, Name};
use laros_diagnostics::messages::T016;
use laros_hir::{CallArg, ExprId, Resolution};

use crate::ty::{Ty, TypeDefId};

use super::super::InferCtx;
use super::super::assign::{Refused, steps};

impl InferCtx<'_> {
    /// Checks the call of `method` on `value`: this code may not steer a live value that a parent or a store made,
    /// and may not change one in `run.optimistic(todos, …)` either.
    pub(super) fn check_steering(&mut self, value: ExprId, method: &Name, args: &[CallArg]) {
        let changed = args.first().filter(|_| method.as_str() == "optimistic");
        let value = changed.map_or(value, |arg| arg.value);
        let ty = self.types.expr_ty.get(value);
        let ty = ty.map(|ty| self.unifier.resolve_deep(ty));
        let Some(Ty::Adt(adt)) = ty.as_ref().map(Ty::behind_null) else {
            return;
        };
        let TypeDefId::Std(id) = adt.def else { return };
        if !(id.is_steered_by(method.as_str()) || changed.is_some() && id.is_live()) {
            return;
        }
        let Some(refused) = self.made_elsewhere(value) else {
            return;
        };
        if let Refused::Prop(name) = &refused
            && changed.is_none()
        {
            let (name, method, component) = (name.clone(), method.clone(), self.name_of_item());
            let error = T016::Steered {
                name,
                method,
                component,
            };
            self.emit_expr(value, error);
        } else {
            self.emit_refused(value, refused, None);
        }
    }

    /// Why the live `value` isn't this code's own.
    fn made_elsewhere(&self, value: ExprId) -> Option<Refused> {
        let root = steps(self.body, value).last()?;
        let named = self.res.expr_resolutions.get(root)?;
        if let Resolution::Local(local) = named
            && self.is_prop(*local)
        {
            Some(Refused::Prop(self.body.locals[*local].name.clone()))
        } else if let Resolution::Item(key) = named
            && key.kind == ItemKind::Store
        {
            key.name.ident().cloned().map(Refused::Store)
        } else {
            None
        }
    }
}
