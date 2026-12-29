//! A call of a declared function, a project's or the library's: what its type parameters are, whether
//! its arguments fit, and what it gives.

use std::collections::BTreeMap;
use std::iter;

use laros_base::{ItemKey, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T013, T014};
use laros_hir::{CallArg, ExprId, StdId, TypeRefId};

use crate::decl::{DeclDb, FnSig, ItemSignatureKind, TypeParamSig};
use crate::fits::{as_list_ty, implements_interface};
use crate::ty::{Ty, TypeDefId, TypeParamId};

use super::super::InferCtx;
use super::super::result::{Instantiation, Obligation};
use super::TypeParams;
use super::args::with_param_types;

/// The function that a call means.
pub(in crate::infer) struct Called<'a> {
    pub(in crate::infer) key: &'a ItemKey,
    pub(in crate::infer) sig: &'a FnSig,
    /// As the call writes it: `append` for the library's `appended`.
    pub(in crate::infer) name: &'a str,
    /// The value it's called on, which is its first argument: `names` in `names.has(x)`.
    pub(in crate::infer) on: Option<Receiver>,
    /// What `Self` is, for a function of an `impl` or an interface.
    pub(in crate::infer) self_ty: Option<&'a Ty>,
    /// Whether the last parameter, a list, takes its items one by one: `math.max(a, b, c)`.
    pub(in crate::infer) takes_many: bool,
    /// The arguments that were read to find out which form is meant.
    pub(in crate::infer) read: BTreeMap<ExprId, Ty>,
}

/// The value before the `.` of a call.
pub(in crate::infer) struct Receiver {
    pub(in crate::infer) expr: ExprId,
    pub(in crate::infer) ty: Ty,
}

impl<'a> Called<'a> {
    pub(in crate::infer) const fn new(key: &'a ItemKey, sig: &'a FnSig, name: &'a str) -> Self {
        Self {
            key,
            sig,
            name,
            on: None,
            self_ty: None,
            takes_many: false,
            read: BTreeMap::new(),
        }
    }

    /// `ty`, which stands in the signature, with the type arguments of this call.
    fn in_this_call(&self, ty: &Ty, targs: &[Ty]) -> Ty {
        let ty = ty.subst_params(targs);
        match self.self_ty {
            Some(self_ty) => ty.subst_self(self_ty),
            None => ty,
        }
    }

    /// The type of the first parameter, where the value before the `.` is its argument.
    fn first(&self) -> Option<&Ty> {
        self.on.as_ref()?;
        self.sig.params.first().map(|param| &param.ty)
    }

    /// Whether the value before the `.` says what `param` is, so that no `< >` does.
    fn is_of_the_receiver(&self, param: &TypeParamSig) -> bool {
        self.first().is_some_and(|first| mentions(first, param))
    }
}

fn mentions(ty: &Ty, param: &TypeParamSig) -> bool {
    ty.any_node(&|part| matches!(part, Ty::Param(id) if *id == param.id))
}

impl InferCtx<'_> {
    pub(in crate::infer) fn call_function(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        called: &Called<'_>,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let sig = called.sig;
        let targs = self.type_args_of(expr_id, called, type_args);
        if let (Some(on), Some(first)) = (&called.on, called.first())
            && !self.fits_the_receiver(expr_id, on, first, &targs)
        {
            self.read_args(args);
            return Ty::Unknown;
        }

        let mut params: Vec<(Name, Ty, bool)> = sig
            .params
            .iter()
            .skip(usize::from(called.on.is_some()))
            .map(|p| {
                (
                    p.name.clone(),
                    called.in_this_call(&p.ty, &targs),
                    p.has_default,
                )
            })
            .collect();
        if called.takes_many
            && let Some((name, list, _)) = params.pop()
            && let Some(item) = as_list_ty(&list)
        {
            let further = args.len().saturating_sub(params.len());
            params.extend(iter::repeat_n((name, item.clone(), true), further));
        }
        // Nothing can be passed for a `void`: `signups.add()` of a `Counter<void>`.
        params.retain(|(_, ty, _)| self.unifier.resolve_deep(ty) != Ty::Void);
        let returns = called.in_this_call(&sig.return_ty, &targs);
        let reports = sig.reports.first();
        let reports = reports.map_or(Ty::Void, |ty| called.in_this_call(ty, &targs));
        let ret = self.type_given_by(expr_id, sig.runs, returns.clone(), reports);

        let mistakes_before = self.mistakes_so_far();
        let of = TypeParams {
            of: called.name,
            params: &sig.type_params,
            tys: &targs,
        };
        let mut read = called.read.clone();
        let values = with_param_types(&params, args);
        for mistake in self.solve_type_params(&of, &values, &mut read) {
            self.emit_expr(expr_id, mistake);
        }
        // The expected type says what they leave open.
        if let Some(expected) = expected {
            self.unifier.solve_vars(&ret, expected);
        }
        self.check_args(expr_id, called.name, &params, args, &read);
        let has_mistake = self.mistakes_so_far() > mistakes_before;
        self.pass_failures_on(expr_id, sig.runs, args);

        for (targ, param) in targs.iter().zip(&sig.type_params) {
            let Ty::Var(var) = self.unifier.resolve_deep(targ) else {
                continue;
            };
            // Otherwise that mistake is the reason, and it has its error.
            if !has_mistake && !called.is_of_the_receiver(param) {
                self.emit_expr(
                    expr_id,
                    T013::UninferredTypeParam {
                        callee: called.name.to_owned(),
                        param: param.name.clone(),
                    },
                );
            }
            // So a call around this one doesn't get the error again.
            self.unifier.bind(var, Ty::Unknown);
        }
        if !targs.is_empty() {
            let type_args: Vec<Ty> = targs.iter().map(|t| self.unifier.resolve_deep(t)).collect();
            self.check_constraints_of_call(expr_id, sig, &type_args);
            self.instantiations.insert(
                expr_id,
                Instantiation {
                    callee_or_type: Some(TypeDefId::Item(called.key.clone())),
                    type_args,
                },
            );
        }

        let params: Vec<Ty> = params.into_iter().map(|(_, ty, _)| ty).collect();
        self.record_expr_ty(callee, Ty::func(params, returns));
        ret
    }

    /// The type of the function `key` as a value, not called: `label` in `names.map(label)`. Its type
    /// parameters are what the place it's used in says.
    pub(in crate::infer) fn type_of_function(
        &mut self,
        expr_id: ExprId,
        key: &ItemKey,
        self_ty: Option<&Ty>,
    ) -> Ty {
        let signature = self.db.signature(key);
        let ItemSignatureKind::Function(sig) = &signature.kind else {
            return Ty::Unknown;
        };
        let called = Called {
            self_ty,
            ..Called::new(key, sig, "")
        };
        let targs = self.fresh_type_args(&sig.type_params);
        let params = sig.params.iter();
        let params: Vec<Ty> = params.map(|p| called.in_this_call(&p.ty, &targs)).collect();
        let ty = Ty::func(params, called.in_this_call(&sig.return_ty, &targs));
        if !targs.is_empty() {
            self.instantiations.insert(
                expr_id,
                Instantiation {
                    callee_or_type: Some(TypeDefId::Item(key.clone())),
                    type_args: targs,
                },
            );
        }
        ty
    }

    /// The interfaces that the `where` of the function around it names for its type parameter `param`.
    pub(in crate::infer) fn interfaces_of(
        &self,
        param: TypeParamId,
    ) -> impl Iterator<Item = &TypeDefId> {
        let named = self.constraints.iter().filter(move |it| it.param == param);
        named.filter_map(|constraint| constraint.interface.as_ref())
    }

    /// Whether `ty` has an `impl` of `interface`, or is a type parameter that promises one.
    pub(in crate::infer) fn has_interface(&self, ty: &Ty, interface: &TypeDefId) -> bool {
        let is_promised = matches!(ty, Ty::Param(param)
            if self.interfaces_of(*param).any(|it| it == interface));
        is_promised || implements_interface(self.db, ty, interface)
    }

    /// A type for each type parameter: those in `< >`, or variables that the arguments decide.
    fn type_args_of(
        &mut self,
        expr_id: ExprId,
        called: &Called<'_>,
        type_args: &[TypeRefId],
    ) -> Vec<Ty> {
        let params = &called.sig.type_params;
        if type_args.is_empty() {
            return self.fresh_type_args(params);
        }
        let is_written = |param: &&TypeParamSig| !called.is_of_the_receiver(param);
        let wanted = params.iter().filter(is_written).count();
        if type_args.len() != wanted {
            let expected = match wanted {
                1 => "1 type".to_owned(),
                _ => format!("{wanted} types"),
            };
            self.emit_expr(
                expr_id,
                T013::WrongTypeArgCount {
                    callee: called.name.to_owned(),
                    expected,
                    found: Arg::Count(type_args.len() as u32),
                },
            );
        }
        let mut written = type_args.iter();
        params
            .iter()
            .map(|param| match is_written(&param) {
                false => Ty::Var(self.unifier.fresh()),
                true => written
                    .next()
                    .map_or(Ty::Unknown, |&ty| self.lower_type_ref(ty)),
            })
            .collect()
    }

    /// Whether `on` may stand where the first parameter, of the type `first`, is. Its type decides
    /// the type parameters in `first`. It has an error otherwise.
    fn fits_the_receiver(
        &mut self,
        expr_id: ExprId,
        on: &Receiver,
        first: &Ty,
        targs: &[Ty],
    ) -> bool {
        let wanted = first.subst_params(targs);
        if !self.unifier.unify(&on.ty, &wanted) {
            self.emit_expr(
                on.expr,
                T010::Mismatch {
                    found: Arg::Ty(self.print_ty(&on.ty)),
                    expected: Arg::Ty(self.print_ty(&wanted)),
                },
            );
            return false;
        }
        // Each amount in a `List<Money<Currency>>` has a currency of its own, so no one `C` is all of
        // theirs. Of the library, only `sum` asks for a list of one currency.
        let wants_one = matches!(first, Ty::Adt(list) if list.args.iter().any(|item| {
            matches!(item, Ty::Adt(money) if money.def.is_std(StdId::MONEY)
                && matches!(money.args[..], [Ty::Param(_)]))
        }));
        let is_any = |ty: &Ty| matches!(ty, Ty::Adt(adt) if adt.def.is_std(StdId::CURRENCY));
        if wants_one && self.unifier.resolve_deep(&wanted).any_node(&is_any) {
            self.emit_expr(expr_id, T014::ListSumCurrency {});
            return false;
        }
        true
    }

    /// Whether each type argument has what the `where` of the function asks for.
    fn check_constraints_of_call(&mut self, expr_id: ExprId, sig: &FnSig, type_args: &[Ty]) {
        for constraint in &sig.constraints {
            let Some(interface) = &constraint.interface else {
                continue;
            };
            let Some(ty) = type_args.get(constraint.param.0 as usize) else {
                continue;
            };
            if ty.contains_var() || ty.contains_unknown() {
                continue;
            }
            self.obligations.push(Obligation {
                expr: expr_id,
                ty: ty.clone(),
                interface: interface.clone(),
            });
            if !self.has_interface(ty, interface) {
                self.emit_expr(
                    expr_id,
                    T013::ConstraintNotMet {
                        ty: Arg::Ty(self.print_ty(ty)),
                        interface: Arg::Ty(interface.name().into()),
                    },
                );
            }
        }
    }
}
