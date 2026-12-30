//! What each use of a generic function makes of it: its type arguments, and the `impl` for each of its constraints
//! (Language specification → Types → What a call through a constraint runs).

use std::collections::BTreeMap;
use std::rc::Rc;

use laros_base::Name;
use laros_diagnostics::messages::T013;
use laros_diagnostics::{Arg, Message};
use laros_hir::{Expr, ExprId, LibraryFile, StdId};

use crate::decl::{ConstraintSig, DeclDb, FieldDecl, FnSig, TypeDeclKind};
use crate::fits::{ImplOf, impl_of, peel_pii};
use crate::library::members_of;
use crate::ty::{Ty, TypeDefId};

use super::InferCtx;
use super::call::InnerFunction;
use super::result::{Instantiation, MemberRef};

/// The type parameters that code sees, and what the `where`s around it promise of them: the declaration's, and then
/// those of each inner function around it.
#[derive(Clone)]
pub(super) struct Around {
    pub(super) type_params: Vec<Name>,
    pub(super) constraints: Vec<ConstraintSig>,
    /// The inner functions around it, the outermost first.
    pub(super) functions: Vec<Rc<InnerFunction>>,
}

/// A generic function that an expression calls or has as a value.
pub(super) struct GenericUse {
    /// What its `where` asks for.
    constraints: Vec<ConstraintSig>,
    /// One for each type parameter of its signature, whose first ones, `outer` of them, are those of the
    /// functions around an inner function.
    pub(super) type_args: Vec<Ty>,
    outer: usize,
    around: Rc<Around>,
}

impl InferCtx<'_> {
    /// Keeps that `expr` uses a function with the signature `sig`, whose type parameters are `type_args` there.
    /// The first ones, `outer` of them, are those of the functions around it, which no use decides.
    pub(super) fn keep_generic_use(
        &mut self,
        expr: ExprId,
        sig: &FnSig,
        outer: usize,
        type_args: Vec<Ty>,
    ) {
        if type_args.len() == outer && sig.constraints.is_empty() {
            return;
        }
        let used = GenericUse {
            constraints: sig.constraints.clone(),
            type_args,
            outer,
            around: Rc::clone(&self.around),
        };
        self.generic_uses.insert(expr, used);
    }

    /// Finds the `impl` for each constraint of the generic functions that this body uses, with an error where a type
    /// has none. It's asked at the end: what `largest` is in `lists.map(largest)`, only the place around it says.
    pub(super) fn instantiate(&mut self) -> BTreeMap<ExprId, Instantiation> {
        let mut all = BTreeMap::new();
        for (expr, used) in std::mem::take(&mut self.generic_uses) {
            // The names and the promises that the code around this use sees.
            self.around = used.around;
            let type_args = used.type_args.iter();
            let mut type_args: Vec<Ty> = type_args.map(|ty| self.unifier.finalize_ty(ty)).collect();
            let constraints = used.constraints.iter();
            let impls = constraints
                .map(|constraint| self.impl_for(expr, constraint, &type_args))
                .collect();
            type_args.drain(..used.outer);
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
        // The form for one type, that of `http.get<HttpResponse>(…)`, asks for no interface.
        if matches!(ty, Ty::Adt(adt) if adt.def == *interface) {
            return None;
        }
        let found = self.impl_of(ty, interface);
        if found.is_none() {
            let is_money = matches!(peel_pii(ty).0, Ty::Adt(adt) if adt.def.is_std(StdId::MONEY));
            let has_no_order = interface.is_std(StdId::COMPARABLE);
            let message: Message = if is_money && has_no_order {
                T013::AmountsWithoutOrder {}.into()
            } else if let Some(error) = self.sorts_no_records(expr, ty).filter(|_| has_no_order) {
                error
            } else if let Some(error) = self.mistake_of_result_for(expr, ty, interface) {
                error
            } else {
                T013::ConstraintNotMet {
                    ty: Arg::Ty(self.print_ty(ty)),
                    interface: Arg::Ty(interface.name().into()),
                }
                .into()
            };
            self.emit_expr(expr, message);
        }
        found
    }

    /// The error of a call like `users.sorted()`, where a `ty` is a record without an order: `sortedBy` takes what
    /// to go by. `None` where the library has no such function, or no field of the record has an order.
    fn sorts_no_records(&self, call: ExprId, ty: &Ty) -> Option<Message> {
        let Expr::Call { callee, .. } = self.body.exprs[call] else {
            return None;
        };
        let (Expr::Field { name, .. }, Some(MemberRef::StdMember { key, .. })) =
            (&self.body.exprs[callee], self.types.members.get(&callee))
        else {
            return None;
        };
        let owner = LibraryFile::at(&key.file)?.owner();
        let with = |ending| {
            let other = Name::new(&format!("{name}{ending}"));
            (!LibraryFile::forms(owner, &other, true).is_empty()).then_some(other)
        };
        let by = with("By")?;
        let declared = self.db.type_decl(members_of(ty)?.0.key()?)?;
        let TypeDeclKind::Record { fields, .. } = &declared.kind else {
            return None;
        };
        let comparable = TypeDefId::Std(StdId::COMPARABLE);
        let has_order = |field: &&FieldDecl| impl_of(self.db, &field.ty, &comparable).is_some();
        let field = fields.iter().find(has_order)?.name.clone();
        let ty = self.print_ty(ty);
        let item = ty.chars().next()?.to_lowercase().to_string();
        let (callee, ty) = (name.clone(), Arg::Ty(ty));
        // `min` and `max` have no form that compares two items.
        #[rustfmt::skip]
        let error = if with("With").is_some() {
            T013::NoOrder { callee, ty, by, item, field }.into()
        } else {
            T013::NoOrderToPick { callee, ty, by, item, field }.into()
        };
        Some(error)
    }

    /// The `impl` of `interface` that `ty` has here, where a type parameter has those that the `where` around it
    /// promises.
    pub(super) fn impl_of(&self, ty: &Ty, interface: &TypeDefId) -> Option<ImplOf> {
        let Ty::Param(param) = ty else {
            return impl_of(self.db, ty, interface);
        };
        let mut constraints = self.around.constraints.iter();
        let position = constraints
            .position(|it| it.param == *param && it.interface.as_ref() == Some(interface))?;
        Some(ImplOf::PassedOn(position))
    }
}
