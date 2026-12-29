//! What each use of a generic function makes of it: its type arguments, and the `impl` for each of its constraints
//! (Language specification → Types → What a call through a constraint runs).

use std::collections::BTreeMap;

use laros_base::ItemKey;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T013;
use laros_hir::ExprId;

use crate::decl::{ConstraintSig, DeclDb, ItemSignatureKind};
use crate::fits::{ImplOf, impl_of};
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::result::Instantiation;

/// A generic function that an expression calls or has as a value.
pub(super) struct GenericUse {
    function: ItemKey,
    pub(super) type_args: Vec<Ty>,
}

impl InferCtx<'_> {
    /// Keeps that `expr` uses `function`, which has a type parameter for each of `type_args`.
    pub(super) fn keep_generic_use(
        &mut self,
        expr: ExprId,
        function: &ItemKey,
        type_args: Vec<Ty>,
    ) {
        if !type_args.is_empty() {
            let function = function.clone();
            let used = GenericUse {
                function,
                type_args,
            };
            self.generic_uses.insert(expr, used);
        }
    }

    /// Finds the `impl` for each constraint of the generic functions that this body uses, with an error where a type
    /// has none. It's asked at the end: what `largest` is in `lists.map(largest)`, only the place around it says.
    pub(super) fn instantiate(&mut self) -> BTreeMap<ExprId, Instantiation> {
        let mut all = BTreeMap::new();
        for (expr, used) in std::mem::take(&mut self.generic_uses) {
            let type_args = used.type_args.iter();
            let type_args: Vec<Ty> = type_args.map(|ty| self.unifier.finalize_ty(ty)).collect();
            let signature = self.db.signature(&used.function);
            let impls = if let ItemSignatureKind::Function(function) = &signature.kind {
                let constraints = function.constraints.iter();
                constraints
                    .map(|constraint| self.impl_for(expr, constraint, &type_args))
                    .collect()
            } else {
                Vec::new()
            };
            all.insert(expr, Instantiation { type_args, impls });
        }
        all
    }

    fn impl_for(
        &mut self,
        expr: ExprId,
        constraint: &ConstraintSig,
        type_args: &[Ty],
    ) -> Option<ImplOf> {
        let interface = constraint.interface.as_ref()?;
        let ty = type_args.get(constraint.param.0 as usize)?;
        if ty.contains_unknown() {
            return None;
        }
        let found = self.impl_of(ty, interface);
        if found.is_none() {
            self.emit_expr(
                expr,
                T013::ConstraintNotMet {
                    ty: Arg::Ty(self.print_ty(ty)),
                    interface: Arg::Ty(interface.name().into()),
                },
            );
        }
        found
    }

    /// The `impl` of `interface` that `ty` has here, where a type parameter has those that the `where` around it
    /// promises.
    pub(super) fn impl_of(&self, ty: &Ty, interface: &TypeDefId) -> Option<ImplOf> {
        let Ty::Param(param) = ty else {
            return impl_of(self.db, ty, interface);
        };
        let mut constraints = self.constraints.iter();
        let position = constraints
            .position(|it| it.param == *param && it.interface.as_ref() == Some(interface))?;
        Some(ImplOf::PassedOn(position))
    }
}
