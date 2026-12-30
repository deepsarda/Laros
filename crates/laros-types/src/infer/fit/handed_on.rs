//! A package's function that's handed on by its name, like the `slug` of `titles.map(slug)`. It may fail, and it may take
//! a while, which a call of it settles, and its name doesn't. So each error here shows the lambda with the call.

use std::sync::Arc;

use laros_diagnostics::messages::{T010, T013};
use laros_diagnostics::{Arg, Message};
use laros_hir::{BodyKind, Expr, ExprId};

use crate::fits::{
    Border, FitSite, across, as_function, as_held, as_result_ty, names_of_params, needed_of,
    std_adt_named,
};
use crate::ty::{FnTy, Ty, TypeDefId};

use super::super::InferCtx;
use super::super::member::written_path;

impl InferCtx<'_> {
    /// The error for the function `value` of a package, of the type `given`, where the function type `expected` hides
    /// that it can fail, or where only a call would wait for it. `None` where that isn't all that's wrong.
    pub(in crate::infer) fn mistake_of_handed_on(
        &self,
        value: ExprId,
        given: &Ty,
        expected: &Ty,
    ) -> Option<Message> {
        let exported = as_function(self.db, given);
        if let (Ty::Fn(function), Ty::Fn(called)) =
            (exported.as_ref().unwrap_or(given), expected.behind_null())
            && function.waits()
            && !called.is_foreign()
        {
            let anything = Ty::func(called.params.clone(), Ty::Unknown);
            across(self.db, given, &anything, Border::Anywhere).ok()?;
            // The lambda would have the error of its call there.
            if self.scope.kind == BodyKind::Lifetime {
                let (takes, call) = self.call_like(value, given, called);
                let (call, gives) = (Arg::Text(call.into()), function.ret.clone());
                return Some(self.promise_in_handler(
                    value,
                    call,
                    &takes,
                    gives,
                    function.throws(),
                ));
            }
            let example = self.lambda_that_calls(value, given, called);
            return Some(T010::NobodyWaits { example }.into());
        }
        let held = as_held(self.db, given, expected)?;
        let expected = needed_of(&held, expected.behind_null());
        let (Ty::Fn(held), Ty::Fn(called)) = (&held, &expected) else {
            return None;
        };
        let (gives, error) = as_result_ty(&held.ret)?;
        let gives = if called.ret == Ty::Void {
            gives
        } else {
            &called.ret
        };
        let result = std_adt_named("Result", [gives.clone(), error.clone()]);
        let right = Ty::func(called.params.clone(), result);
        across(self.db, given.behind_null(), &right, Border::Anywhere).ok()?;
        let example = self.lambda_that_calls(value, given, called);
        Some(self.hidden_error(&expected, &right, example))
    }

    fn hidden_error(&self, expected: &Ty, right: &Ty, example: String) -> Message {
        let [expected, right] = [expected, right].map(|ty| Arg::Ty(self.print_ty(ty)));
        T010::HiddenError {
            expected,
            right,
            example,
        }
        .into()
    }

    /// The same for what a call gave that got the function, like `titles.map(slug)`: a `found` that would be right
    /// if the function couldn't fail.
    pub(in crate::infer) fn mistake_of_call_with(
        &self,
        value: ExprId,
        found: &Ty,
        expected: &Ty,
    ) -> Option<Message> {
        let (function, given, called) = self.handed_on_in(value)?;
        let result = std_adt_named("Result", [called.ret.clone(), std_adt_named("JsError", [])]);
        let without = instead_of(found, &result, &called.ret);
        let is_all = without != *found && self.is_taken(value, &without, expected, FitSite::Normal);
        let example = is_all.then(|| self.lambda_that_calls(function, &given, &called))?;
        Some(self.hidden_error(expected, found, example))
    }

    /// The error of the call `call` that needs a type with an `interface`, where a `ty` is a `Result`: that of
    /// `titles.sortedBy(slug)`. `None` for any other type.
    pub(in crate::infer) fn mistake_of_result_for(
        &self,
        call: ExprId,
        ty: &Ty,
        interface: &TypeDefId,
    ) -> Option<Message> {
        as_result_ty(ty)?;
        let example = self.handed_on_in(call).map_or_else(
            || "(string title) => slug(title).orBug(\"…\")".to_owned(),
            |(function, given, called)| self.lambda_that_calls(function, &given, &called),
        );
        let ty = Arg::Ty(self.print_ty(ty));
        let interface = Arg::Ty(interface.name().into());
        let error = T013::ResultForValue {
            ty,
            interface,
            example,
        };
        Some(error.into())
    }

    /// The package's function that can fail and is handed on in `value`, or in a call in front of it, as in
    /// `titles.map(slug).take(2)`, with its type and what it's called with.
    fn handed_on_in(&self, mut value: ExprId) -> Option<(ExprId, Ty, Arc<FnTy>)> {
        loop {
            let Expr::Call { callee, args, .. } = &self.body.exprs[value] else {
                return None;
            };
            let found = args.iter().find_map(|arg| {
                let ty = self
                    .unifier
                    .resolve_deep(self.types.expr_ty.get(arg.value)?);
                let function = as_function(self.db, &ty).unwrap_or_else(|| ty.clone());
                let Ty::Fn(function) = function else {
                    return None;
                };
                let can_fail = function.throws() && !function.waits();
                can_fail.then_some((arg.value, ty, function))
            });
            if found.is_some() {
                return found;
            }
            let Expr::Field { base, .. } = &self.body.exprs[*callee] else {
                return None;
            };
            value = *base;
        }
    }

    /// What the package's `function`, of the type `given`, takes where one is `called` like this, and its call: the
    /// `string title` of `slug(title)`.
    fn call_like(
        &self,
        function: ExprId,
        given: &Ty,
        called: &FnTy,
    ) -> (Vec<(Ty, String)>, String) {
        let mut names = names_of_params(self.db, given);
        let letters = ('a'..='z').map(String::from).skip(names.len());
        names.extend(letters);
        names.truncate(called.params.len());
        let path = written_path(self.body, function).unwrap_or_else(|| "stop".to_owned());
        let call = format!("{path}({})", names.join(", "));
        (called.params.iter().cloned().zip(names).collect(), call)
    }

    /// `(string title, number at)`.
    pub(in crate::infer) fn print_params(&self, params: &[(Ty, String)]) -> String {
        let params = params.iter();
        let params = params.map(|(ty, name)| format!("{} {name}", self.print_ty(ty)));
        format!("({})", params.collect::<Vec<_>>().join(", "))
    }

    /// The lambda with that call: `(string title) => slug(title).orBug("…")`.
    fn lambda_that_calls(&self, function: ExprId, given: &Ty, called: &FnTy) -> String {
        let (takes, call) = self.call_like(function, given, called);
        // In a handler, an `effect` and the like, a call of a package's function gives its value itself. What a call
        // hands out is one of Laros as soon as it has a name.
        let is_in_a_component = self.scope.kind == BodyKind::Lifetime;
        let gives_its_value = written_path(self.body, function).is_some()
            && (self.scope.throws_are_bugs || is_in_a_component && called.ret == Ty::Void);
        let mut example = format!("{} => {call}", self.print_params(&takes));
        let exported = as_function(self.db, given);
        let can_fail =
            matches!(exported.as_ref().unwrap_or(given).behind_null(), Ty::Fn(it) if it.throws());
        if can_fail && !gives_its_value && as_result_ty(&called.ret).is_none() {
            example.push_str(".orBug(\"…\")");
        }
        example
    }
}

/// `ty` with a `to` for each `from` in it.
fn instead_of(ty: &Ty, from: &Ty, to: &Ty) -> Ty {
    if ty == from {
        return to.clone();
    }
    ty.map_parts(|part| instead_of(part, from, to))
}
