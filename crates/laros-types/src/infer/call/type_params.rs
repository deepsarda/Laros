//! What the type parameters of a call, a case, a record literal and a tag become (Compiler → Type
//! checking → Generic calls, and inference).

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::messages::T013;
use laros_diagnostics::{Arg, Message};
use laros_hir::{Expr, ExprId, InnerBodyId, TypeRefId};

use crate::decl::{DeclDb, TypeParamSig, lower_body_type_ref};
use crate::fits::{FitSite, as_field_ty, as_held};
use crate::ty::{InferVar, Ty, TypeDefId};

use super::super::InferCtx;
use super::super::unify::vars_of;

/// The type parameters of what's called, with the variable or the type that stands for each.
pub(in crate::infer) struct TypeParams<'a> {
    /// `pair` in `pair(a, b)`, `Hit` in `Hit(user)`, `Page` in `Page { items: users }`.
    pub(in crate::infer) of: &'a str,
    pub(in crate::infer) params: &'a [TypeParamSig],
    pub(in crate::infer) tys: &'a [Ty],
    /// For a tag, its attributes without `@{ }`, like `first="a"` and `open`: the type of each one's parameter, and
    /// what it's given.
    pub(in crate::infer) without_code: Option<&'a [(Ty, Ty)]>,
}

/// Each type that the arguments give a variable, in their order.
#[derive(Default)]
struct Given {
    tys: BTreeMap<InferVar, Vec<Ty>>,
}

impl Given {
    /// Walks the type of a parameter and that of its argument together. Where the two can't line up,
    /// it gives nothing: the argument has its error when it's checked.
    fn read(&mut self, param: &Ty, argument: &Ty) {
        laros_base::maybe_grow(|| match (param, argument) {
            (_, Ty::Never) => {}
            (_, Ty::Unknown) => {
                for var in vars_of(param) {
                    self.tys.entry(var).or_default().push(Ty::Unknown);
                }
            }
            (Ty::Var(var), _) => self.tys.entry(*var).or_default().push(argument.clone()),
            (Ty::Nullable(param), Ty::Nullable(argument))
            | (Ty::Pii(param), Ty::Pii(argument))
            | (Ty::Owned(param), Ty::Owned(argument)) => self.read(param, argument),
            (Ty::Nullable(param) | Ty::Pii(param), _) => self.read(param, argument),
            (_, Ty::Owned(argument) | Ty::Pii(argument)) => self.read(param, argument),
            (Ty::Adt(param), Ty::Adt(argument)) if param.def == argument.def => {
                self.read_each(&param.args, &argument.args);
            }
            (Ty::Fn(param), Ty::Fn(argument)) if param.params.len() == argument.params.len() => {
                self.read_each(&param.params, &argument.params);
                self.read(&param.ret, &argument.ret);
            }
            _ => {}
        });
    }

    fn read_each(&mut self, params: &[Ty], arguments: &[Ty]) {
        for (param, argument) in params.iter().zip(arguments) {
            self.read(param, argument);
        }
    }
}

impl InferCtx<'_> {
    /// A variable for each type parameter.
    pub(in crate::infer) fn fresh_type_args(&mut self, params: &[TypeParamSig]) -> Vec<Ty> {
        let fresh = params.iter().map(|_| Ty::Var(self.unifier.fresh()));
        fresh.collect()
    }

    /// The type arguments of the union `def`: those that are `written`, or a variable for each type parameter.
    pub(in crate::infer) fn type_args_of_union(
        &mut self,
        def: &TypeDefId,
        written: &[TypeRefId],
    ) -> Vec<Ty> {
        if !written.is_empty() {
            return written.iter().map(|&ty| self.lower_type_ref(ty)).collect();
        }
        let Some(key) = def.key() else {
            return Vec::new();
        };
        let signature = self.db.signature(key);
        self.fresh_type_args(signature.type_params())
    }

    /// Decides the type parameters that `values` say, each with the type of its parameter. All of them
    /// say it together, so their order doesn't matter. Those that had to be read for it are in `read`
    /// afterwards. Gives an error for each type parameter that has no one type.
    pub(in crate::infer) fn solve_type_params(
        &mut self,
        of: &TypeParams<'_>,
        values: &[(ExprId, Ty)],
        read: &mut BTreeMap<ExprId, Ty>,
    ) -> Vec<Message> {
        let mut given = Given::default();
        for (param, ty) in of.without_code.unwrap_or_default() {
            given.read(param, ty);
        }
        for (value, param) in values {
            let param = self.unifier.resolve_deep(param);
            if !param.contains_var() {
                continue;
            }
            // `form.day` says what `T` is of a `Field<T>`, and gives its value anywhere else.
            let field = as_field_ty(param.behind_null()).map(|_| &param);
            let ty = match read.get(value) {
                Some(ty) => ty.clone(),
                None if self.is_read_alone(*value) => self.type_expr(*value, field),
                None => continue,
            };
            let argument = self.unifier.resolve_deep(&ty);
            let held = as_held(self.db, &argument, &param);
            // Laros has no type for a promise, so a function that gives one says nothing about what's needed.
            let is_a_promise = matches!(&argument, Ty::Fn(function) if function.waits())
                && matches!(param.behind_null(), Ty::Fn(called) if !called.is_foreign());
            if !is_a_promise {
                given.read(&param, held.as_ref().unwrap_or(&argument));
            }
            read.insert(*value, ty);
        }

        let mut written = Given::default();
        for (value, param) in values {
            if let Expr::Lambda(lambda) = self.body.exprs[*value] {
                let lambda = Ty::func(self.written_param_types(lambda), Ty::Never);
                written.read(&self.unifier.resolve_deep(param), &lambda);
            }
        }
        for (var, written) in written.tys {
            let by_others = given.tys.entry(var).or_default();
            let all: Vec<Ty> = by_others.iter().cloned().chain(written).collect();
            // Where they have no one type, the others decide, and the error is at the lambda's parameter.
            if by_others.is_empty() || self.join_with_unify(&all, FitSite::Normal).is_ok() {
                *by_others = all;
            }
        }
        self.join_what_is_given(of, given)
    }

    fn join_what_is_given(&mut self, of: &TypeParams<'_>, given: Given) -> Vec<Message> {
        let mut mistakes = Vec::new();
        for (var, tys) in given.tys {
            let known = tys.iter().filter(|ty| !ty.contains_unknown());
            let known: Vec<Ty> = known.cloned().collect();
            let ty = if known.is_empty() {
                // An argument with an error of its own is the only one that says it.
                tys.into_iter().next().unwrap_or(Ty::Unknown)
            } else {
                self.join_with_unify(&known, FitSite::Normal)
                    .unwrap_or_else(|(first, second)| {
                        let mut params = of.params.iter().zip(of.tys);
                        let param = params.find(|(_, ty)| ty.any_node(&|it| *it == Ty::Var(var)));
                        let param = param.map_or_else(Name::missing, |(it, _)| it.name.clone());
                        let callee = of.of.to_owned();
                        let [first, second] = [first, second].map(|ty| Arg::Ty(self.print_ty(&ty)));
                        mistakes.push(if of.without_code.is_some() {
                            let tag = callee;
                            T013::NoOneTypeInATag {
                                tag,
                                param,
                                first,
                                second,
                            }
                            .into()
                        } else {
                            T013::NoOneType {
                                callee,
                                param,
                                first,
                                second,
                            }
                            .into()
                        });
                        Ty::Unknown
                    })
            };
            self.unifier.bind(var, ty);
        }
        mistakes
    }

    /// The types that a lambda writes for its parameters. An error in one is given when the lambda is
    /// checked.
    fn written_param_types(&self, lambda: InnerBodyId) -> Vec<Ty> {
        let params = self.body.inner[lambda].params.iter();
        params
            .map(|&(_, ty)| {
                lower_body_type_ref(
                    self.db,
                    self.body_ref.clone(),
                    self.body,
                    self.res,
                    &self.around.type_params,
                    ty,
                    &mut Vec::new(),
                )
            })
            .collect()
    }
}
