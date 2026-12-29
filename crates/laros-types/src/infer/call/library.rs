//! A call of a function of the standard library. A name may have several declarations, one for each
//! form it's called in, so this finds the one that a call means.

use std::collections::BTreeMap;
use std::sync::Arc;

use laros_base::Name;
use laros_hir::{CallArg, Expr, ExprId, LibraryFunction, Literal, Resolution, TypeRefId};

use crate::decl::{DeclDb, FnSig, ItemSignature, ItemSignatureKind, ParamSig};
use crate::fits::{FitSite, fits};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::result::MemberRef;
use super::function::{Called, Receiver};

/// One declaration of a function of the library.
struct Form {
    function: &'static LibraryFunction,
    signature: Arc<ItemSignature>,
    /// What the receiver and the arguments read so far say about its type parameters.
    given: Vec<Option<Ty>>,
}

impl Form {
    fn sig(&self) -> &FnSig {
        let ItemSignatureKind::Function(sig) = &self.signature.kind else {
            unreachable!("`{:?}` has a function's signature", self.function.key);
        };
        sig
    }

    /// The parameters that a call writes.
    fn params(&self) -> &[ParamSig] {
        &self.sig().params[usize::from(self.function.on_a_value)..]
    }

    /// The parameter that the argument with the number `at` is for.
    fn param(&self, at: usize, arg: &CallArg) -> Option<&ParamSig> {
        match &arg.name {
            Some(name) => self.params().iter().find(|param| param.name == *name),
            None => self.params().get(at),
        }
    }

    /// Whether it has a place for each argument, and each parameter without a default gets one.
    fn takes(&self, args: &[CallArg]) -> bool {
        let is_given = |at: usize, param: &ParamSig| match args.get(at) {
            Some(arg) if arg.name.is_none() => true,
            _ => args
                .iter()
                .any(|arg| arg.name.as_ref() == Some(&param.name)),
        };
        let mut params = self.params().iter().enumerate();
        args.iter()
            .enumerate()
            .all(|(at, arg)| self.param(at, arg).is_some())
            && params.all(|(at, param)| param.has_default || is_given(at, param))
    }
}

/// Leaves only the forms that `fits` says, or all of them where it says none: the error then comes from
/// the first.
fn narrow(forms: &mut Vec<Form>, mut fits: impl FnMut(&mut Form) -> bool) {
    if forms.len() < 2 {
        return;
    }
    let fitting: Vec<bool> = forms.iter_mut().map(&mut fits).collect();
    if fitting.contains(&true) {
        let mut fitting = fitting.into_iter();
        forms.retain(|_| fitting.next().unwrap_or(false));
    }
}

/// Whether `ty` has the shape of `pattern`, whose type parameters it says. What isn't known yet has
/// every shape.
fn has_shape(pattern: &Ty, ty: &Ty, given: &mut [Option<Ty>]) -> bool {
    laros_base::maybe_grow(|| match (pattern, ty) {
        (_, Ty::Unknown | Ty::Var(_)) => true,
        (Ty::Param(id), _) => match given.get_mut(id.0 as usize) {
            Some(Some(known)) => known == ty || known.contains_unknown() || known.contains_var(),
            Some(unknown) => {
                *unknown = Some(ty.clone());
                true
            }
            None => false,
        },
        (Ty::Nullable(pattern), Ty::Nullable(ty))
        | (Ty::Pii(pattern), Ty::Pii(ty))
        | (Ty::Owned(pattern), Ty::Owned(ty)) => has_shape(pattern, ty, given),
        (Ty::Adt(pattern), Ty::Adt(ty)) => {
            pattern.def == ty.def && have_shapes(&pattern.args, &ty.args, given)
        }
        (Ty::Fn(pattern), Ty::Fn(ty)) => {
            have_shapes(&pattern.params, &ty.params, given)
                && has_shape(&pattern.ret, &ty.ret, given)
        }
        _ => pattern == ty,
    })
}

fn have_shapes(patterns: &[Ty], tys: &[Ty], given: &mut [Option<Ty>]) -> bool {
    let mut both = patterns.iter().zip(tys);
    patterns.len() == tys.len() && both.all(|(pattern, ty)| has_shape(pattern, ty, given))
}

impl InferCtx<'_> {
    /// Calls the function `name` of the library, which has these forms. `None` when it has none.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::infer) fn call_library(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        name: &Name,
        forms: &[&'static LibraryFunction],
        on: Option<Receiver>,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Option<Ty> {
        let mut forms: Vec<Form> = forms.iter().map(|&function| self.form(function)).collect();
        let read = self.find_form(&mut forms, on.as_ref().map(|on| &on.ty), args);
        let form = forms.first()?;
        let updates = form.function.updates.as_ref() == Some(name);
        let key = &form.function.key;
        self.members.insert(
            callee,
            MemberRef::StdMember {
                key: key.clone(),
                updates,
            },
        );
        let called = Called {
            key,
            sig: form.sig(),
            name: name.as_str(),
            on,
            takes_many: form.function.takes_many,
            read,
        };
        let ret = self.call_function(expr_id, callee, &called, type_args, args, expected);
        Some(if updates { Ty::Void } else { ret })
    }

    /// The type of the function `name` of the library where it isn't called: that of the first form
    /// that `on` fits. `None` when it has no form.
    pub(in crate::infer) fn type_of_library_function(
        &mut self,
        forms: &[&'static LibraryFunction],
        on: Option<&Ty>,
    ) -> Option<(MemberRef, Ty)> {
        let mut forms: Vec<Form> = forms.iter().map(|&function| self.form(function)).collect();
        self.find_form(&mut forms, on, &[]);
        let form = forms.into_iter().next()?;
        let targs: Vec<Ty> = form
            .given
            .iter()
            .map(|given| {
                given
                    .clone()
                    .unwrap_or_else(|| Ty::Var(self.unifier.fresh()))
            })
            .collect();
        let params: Vec<Ty> = form
            .params()
            .iter()
            .map(|param| param.ty.subst_params(&targs))
            .collect();
        let ret = form.sig().return_ty.subst_params(&targs);
        let key = form.function.key.clone();
        let member = MemberRef::StdMember {
            key,
            updates: false,
        };
        Some((member, Ty::func(params, ret)))
    }

    fn form(&self, function: &'static LibraryFunction) -> Form {
        let signature = self.db.signature(&function.key);
        Form {
            given: vec![None; signature.type_param_count()],
            function,
            signature,
        }
    }

    /// Brings the form that a call means to the front. What sorts the others out, in this order: the
    /// receiver, the number and the names of the arguments, how many parameters a lambda has, and the
    /// types of the arguments. Gives the types of the arguments that it had to read for that.
    fn find_form(
        &mut self,
        forms: &mut Vec<Form>,
        on: Option<&Ty>,
        args: &[CallArg],
    ) -> BTreeMap<ExprId, Ty> {
        let mut read = BTreeMap::new();
        if let Some(on) = on {
            narrow(forms, |form| {
                let Form {
                    signature, given, ..
                } = form;
                let ItemSignatureKind::Function(sig) = &signature.kind else {
                    return false;
                };
                has_shape(&sig.params[0].ty, on, given)
            });
        }
        narrow(forms, |form| form.takes(args));
        for (at, arg) in args.iter().enumerate() {
            if let Expr::Lambda(lambda) = self.body.exprs[arg.value] {
                let count = self.body.inner[lambda].params.len();
                narrow(forms, |form| {
                    let ty = form.param(at, arg).map(|param| &param.ty);
                    matches!(ty, Some(Ty::Fn(function)) if function.params.len() == count)
                });
            }
        }
        for (at, arg) in args.iter().enumerate() {
            let mut tys = forms
                .iter()
                .map(|form| form.param(at, arg).map(|it| &it.ty));
            let first = tys.next();
            if tys.all(|ty| Some(ty) == first) || !self.is_read_alone(arg.value) {
                continue;
            }
            let db = self.db;
            // A text is what the parameter says: a `string`, or the `Link` of `link(href: "/icon.svg")`.
            if self.is_text_literal(arg.value) {
                narrow(forms, |form| {
                    let wanted = form.param(at, arg).map(|param| param.ty.clone());
                    wanted.is_some_and(|wanted| {
                        let text = Literal::String(Default::default());
                        let ty = self.type_lit(text, Some(&wanted));
                        has_shape(&wanted, &ty, &mut form.given)
                            || fits(db, &ty, &wanted, FitSite::Normal).is_ok()
                    })
                });
                continue;
            }
            let ty = self.type_expr(arg.value, None);
            let ty = self.unifier.resolve_deep(&ty);
            narrow(forms, |form| {
                let Some(wanted) = form.param(at, arg).map(|param| param.ty.clone()) else {
                    return false;
                };
                has_shape(&wanted, &ty, &mut form.given)
                    || fits(db, &ty, &wanted, FitSite::Normal).is_ok()
            });
            read.insert(arg.value, ty);
        }
        read
    }

    fn is_text_literal(&self, expr: ExprId) -> bool {
        matches!(
            self.body.exprs[expr],
            Expr::Lit(Literal::String(_)) | Expr::Str { .. }
        )
    }

    /// Whether `expr` has a type without the one that's expected of it (The expected type, rule 2). A
    /// lambda has one, and the forms went by its parameters already.
    fn is_read_alone(&self, expr: ExprId) -> bool {
        let expr_data = &self.body.exprs[expr];
        if let Expr::Call { callee, .. } = expr_data {
            return self.is_read_alone(*callee);
        }
        let is_waiting = matches!(
            self.res.expr_resolutions.get(expr),
            Some(Resolution::CaseWaiting)
        );
        let is_empty_list = matches!(expr_data, Expr::List(items) if items.is_empty());
        let has_fields =
            matches!(expr_data, Expr::Map(entries) if entries.iter().any(|(key, _)| key.is_name()));
        let needs_a_type = matches!(expr_data, Expr::Lambda(_) | Expr::Null | Expr::EmptyBraces);
        !(is_waiting || is_empty_list || has_fields || needs_a_type)
    }
}
