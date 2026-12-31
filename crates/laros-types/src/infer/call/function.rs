//! A call of a declared function, a project's or the library's: what its type parameters are, whether
//! its arguments fit, and what it gives.

use std::collections::BTreeMap;
use std::iter;

use laros_base::{ItemKey, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T011, T013, T014};
use laros_hir::{CallArg, ExprId, LibraryFunction, StdId, TypeRefId};

use crate::decl::{DeclDb, FnSig, ItemSignatureKind, ParamSig, Runs, TypeParamSig};
use crate::fits::{
    FitResult, FitSite, across, apply_pii, as_list_ty, fits, for_a_labeled, with_labeled_answer,
    worked_out,
};
use crate::keys::has_open_key;
use crate::ty::{Prim, Ty};

use super::super::InferCtx;
use super::super::expr::said_by;
use super::super::owned::with_owners;
use super::TypeParams;
use super::args::{AskedParam, params_of, with_param_types};

/// The function that a call means.
pub(in crate::infer) struct Called<'a> {
    pub(in crate::infer) sig: &'a FnSig,
    /// How many of its type parameters are those of the functions around it, which no call decides.
    pub(in crate::infer) outer: usize,
    /// As the call writes it: `append` for the library's `appended`.
    pub(in crate::infer) name: &'a str,
    /// The value it's called on, which is its first argument: `names` in `names.has(x)`.
    pub(in crate::infer) on: Option<Receiver>,
    /// What `Self` is, for a function of an `impl` or an interface.
    pub(in crate::infer) self_ty: Option<&'a Ty>,
    /// What its file says of it, where the library declares it, and no package.
    pub(in crate::infer) library: Option<&'a LibraryFunction>,
    /// Whether the value it's called on has the label, which `on` and `self_ty` are without.
    pub(in crate::infer) on_a_labeled: bool,
    /// Whether the last parameter, a list, takes its items one by one: `math.max(a, b, c)`.
    pub(in crate::infer) takes_many: bool,
    /// The arguments that were read to find out which form is meant.
    pub(in crate::infer) read: BTreeMap<ExprId, Ty>,
}

/// A function inside a body.
#[derive(Debug)]
pub(in crate::infer) struct InnerFunction {
    pub(in crate::infer) sig: FnSig,
    /// How many of its type parameters are those of the functions around it.
    pub(in crate::infer) outer: usize,
}

/// The value before the `.` of a call.
pub(in crate::infer) struct Receiver {
    pub(in crate::infer) expr: ExprId,
    /// Without its label.
    pub(in crate::infer) ty: Ty,
    pub(in crate::infer) is_labeled: bool,
}

impl<'a> Called<'a> {
    pub(in crate::infer) const fn new(sig: &'a FnSig, name: &'a str) -> Self {
        Self {
            sig,
            outer: 0,
            name,
            on: None,
            self_ty: None,
            library: None,
            on_a_labeled: false,
            takes_many: false,
            read: BTreeMap::new(),
        }
    }

    /// A call of `inner`, a function inside the body that calls it.
    pub(in crate::infer) fn of_inner(inner: &'a InnerFunction, name: &'a str) -> Self {
        Self {
            outer: inner.outer,
            ..Self::new(&inner.sig, name)
        }
    }

    /// Whether `name` is an option of it without a default, which only a library file can say.
    pub(super) fn has_required_option(&self, name: &Name) -> bool {
        let library = self.library;
        library.is_some_and(|it| it.marks.required_options.contains(name))
    }

    /// `ty`, which stands in the signature, with the type arguments of this call.
    fn in_this_call(&self, ty: &Ty, targs: &[Ty]) -> Ty {
        let ty = ty.subst_params(targs);
        match self.self_ty {
            Some(self_ty) => ty.subst_self(self_ty),
            None => ty,
        }
    }

    /// What the argument for the parameter `name` has to fit, which is a `ty` in this call.
    fn asks_for(&self, name: &Name, ty: &Ty) -> Ty {
        let mut params = self.sig.params.iter();
        match params.find(|param| param.name == *name) {
            Some(param) if self.on_a_labeled => {
                let ty = for_a_labeled(&param.ty, ty);
                apply_pii(ty, self.passes_label_on(param))
            }
            Some(param) if self.library.is_some() => with_labeled_answer(&param.ty, ty),
            _ => ty.clone(),
        }
    }

    /// Whether the argument for `param` may have the label, which the result has then: `name.replaceAll("me", email)` is
    /// a `Pii<string>` (Types → Labels, rule 1). What changes the value itself, like `append`, and what gives nothing
    /// has no result that could have it.
    fn passes_label_on(&self, param: &ParamSig) -> bool {
        let Some(library) = self.library else {
            return false;
        };
        let mut updates = library.marks.updates.iter();
        let has_result =
            !updates.any(|it| it.as_str() == self.name) && self.sig.return_ty != Ty::Void;
        (has_result || self.on_a_labeled)
            && !matches!(param.ty, Ty::Fn(_))
            && !library.marks.plain_params.contains(&param.name)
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

/// Whether a value says itself that it's a `ty`, with no type expected of it: a text, a number, a boolean, or a list
/// of them.
fn is_said_by_the_value(ty: &Ty) -> bool {
    !ty.any_node(&|part| !matches!(part, Ty::Prim(_)) && as_list_ty(part).is_none())
}

fn mentions(ty: &Ty, param: &TypeParamSig) -> bool {
    ty.any_node(&|part| matches!(part, Ty::Param(id) if *id == param.id))
}

/// Whether only options name the type parameter `param`: the `B` of `http.post<T, B>(…, B? body = null)`, which
/// `http.post<void>(url)` leaves off in `< >` (Language specification → Types → The expected type, rule 2).
fn is_only_of_options(sig: &FnSig, param: &TypeParamSig) -> bool {
    let mut naming = sig.params.iter().filter(|it| mentions(&it.ty, param));
    !mentions(&sig.return_ty, param) && naming.all(|it| it.has_default)
}

/// Whether a call with these `args` leaves out each option that names `param`, which nothing else does. So nothing of
/// that type is there: the body in `Response(404)` (rule 2 there).
fn is_only_of_options_left_out(sig: &FnSig, args: &[CallArg], param: &TypeParamSig) -> bool {
    let is_left_out = |of: &ParamSig| {
        let is_given = |arg: &CallArg| arg.name.as_ref() == Some(&of.name);
        !mentions(&of.ty, param) || !args.iter().any(is_given)
    };
    let has_constraint = sig.constraints.iter().any(|it| it.param == param.id);
    !has_constraint && is_only_of_options(sig, param) && sig.params.iter().all(is_left_out)
}

impl InferCtx<'_> {
    pub(in crate::infer) fn call_function(
        &mut self,
        expr_id: ExprId,
        called: &Called<'_>,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let sig = called.sig;
        let targs = self.type_args_of(expr_id, called, type_args);
        if let (Some(on), Some(first)) = (&called.on, called.first())
            && !self.fits_the_receiver(expr_id, called, on, first, &targs)
        {
            self.read_args(args);
            return Ty::Unknown;
        }

        if let Some(on) = &called.on {
            self.note_owner_of_items(on.expr, &sig.params, args);
        }
        let by_position = args.iter().filter(|arg| arg.name.is_none()).count();
        // JavaScript's options go by their place, like everything that it passes.
        let is_of_package = matches!(sig.runs, Runs::Foreign { .. });
        let options_from = if is_of_package { by_position } else { 0 };
        let params = sig.params.iter().skip(usize::from(called.on.is_some()));
        let params = params.enumerate().map(|(at, param)| {
            let ty = called.in_this_call(&param.ty, &targs);
            let is_option = param.has_default && at >= options_from;
            let is_option = is_option || called.has_required_option(&param.name);
            AskedParam::new(param.name.clone(), ty, is_option)
        });
        let mut params: Vec<AskedParam> = params.collect();
        if called.takes_many
            && let Some(AskedParam { name, ty: list, .. }) = params.pop()
        {
            // What a package's takes may be a `JsValue` as a whole, and then each of them is one.
            let list = self.unifier.resolve_deep(&list);
            let item = as_list_ty(&list).unwrap_or(&list);
            let item = AskedParam::new(name, item.clone(), false);
            let further = by_position.saturating_sub(params.len());
            params.extend(iter::repeat_n(item, further));
        }
        // Nothing can be passed for a `void`: `signups.add()` of a `Counter<void>`.
        params.retain(|param| self.unifier.resolve_deep(&param.ty) != Ty::Void);
        // What the value before the `.` says is put in first: the `Async` of a stream is that stream.
        let known: Vec<Ty> = targs
            .iter()
            .map(|ty| self.unifier.resolve_deep(ty))
            .collect();
        let returns = called.in_this_call(&sig.return_ty, &known);
        let reports = sig.reports.first();
        let reports = reports.map_or(Ty::Void, |ty| called.in_this_call(ty, &targs));
        let ret = self.type_given_by(expr_id, sig.runs, returns, reports);

        let mistakes_before = self.mistakes_so_far();
        let of = TypeParams {
            of: called.name,
            params: &sig.type_params,
            tys: &targs,
            without_code: None,
        };
        let mut read = called.read.clone();
        let values = with_param_types(&params, args);
        self.read_currencies(called, &targs, &values, &mut read);
        for mistake in self.solve_type_params(&of, &values, &mut read) {
            self.emit_expr(expr_id, mistake);
        }
        // The expected type says what they leave open.
        let inside = expected.and_then(|ty| self.expected_inside(expr_id, ty));
        let is_unasked = inside.is_some_and(Ty::is_unknown);
        if let Some(inside) = said_by(inside) {
            self.unifier.solve_vars(&ret, inside);
        }
        for param in &mut params {
            param.ty = called.asks_for(&param.name, &param.ty);
        }
        let has_labeled = self.let_labeled_in(called, &mut params, args, &mut read);
        let waiting = if is_unasked {
            self.check_args_unasked(expr_id, called, &params, args, &read, &ret)
        } else {
            self.check_args_but_open(expr_id, Ok(called), &params, args, &read)
        };
        let mut has_mistake = self.mistakes_so_far() > mistakes_before;
        let is_open = |ty| self.unifier.resolve_deep(ty).contains_var();
        let open: Vec<bool> = targs.iter().map(is_open).collect();
        // `string b = Set()` has the error of that place: no type parameter would make it fit.
        let is_misfit = inside.is_some_and(|inside| self.is_misfit(expr_id, &ret, inside));
        has_mistake |= is_misfit;
        // What such an argument leaves unknown is no mistake of its own.
        let errors_before = self.diagnostics.len();
        for (value, ty) in waiting {
            self.check_value(value, &ty, &read);
        }
        if has_open_key(&sig.return_ty) {
            let from = called
                .on
                .iter()
                .map(|on| on.expr)
                .chain(args.iter().map(|arg| arg.value));
            self.check_made_keys(expr_id, &ret, from, expected);
        }
        let declared = sig.params.iter().map(|param| &param.ty);
        self.check_made_unions(expr_id, declared.chain([&sig.return_ty]), &targs);
        has_mistake |= self.diagnostics.len() > errors_before;
        let written = called
            .library
            .map_or(&[][..], |it| &it.marks.written_params);
        for (param, arg) in params_of(&params, args).into_iter().zip(args) {
            if !has_mistake && param.is_some_and(|it| written.contains(&params[it].name)) {
                self.check_reason(called.name, arg.value);
            }
        }
        let literal = called
            .library
            .map_or(&[][..], |it| &it.marks.literal_params);
        for (param, arg) in params_of(&params, args).into_iter().zip(args) {
            if param.is_some_and(|it| literal.contains(&params[it].name)) {
                self.check_group_reference(arg.value);
            }
        }
        self.pass_failures_on(expr_id, sig.runs, args);

        for ((targ, param), was_open) in targs.iter().zip(&sig.type_params).zip(open) {
            let found = self.unifier.resolve_deep(targ);
            if let (Ty::Var(var), Some(ty)) = (&found, &param.left_open) {
                self.unifier.bind(*var, called.in_this_call(ty, &targs));
                continue;
            }
            let is_known = !was_open || !(found.contains_var() || found.contains_unknown());
            // Otherwise that mistake is the reason, and it has its error.
            if !is_known
                && !has_mistake
                && !called.is_of_the_receiver(param)
                && !is_only_of_options_left_out(sig, args, param)
            {
                self.emit_expr(
                    expr_id,
                    T013::UninferredTypeParam {
                        callee: called.name.to_owned(),
                        param: param.name.clone(),
                    },
                );
            }
            // So a call around this one doesn't get the error again.
            if !is_misfit {
                self.unifier.give_up_on(&found);
            }
        }
        if let Some(form) = called.library.and_then(|it| it.marks.data) {
            self.check_written_down(form, &values);
        }
        // A label follows the text that the library builds from a value of any type, `json.stringify(user)`, or from
        // markup, `html.render(<Receipt order=@{order} />)` (Types → Labels, rule 2).
        let is_text = called.library.is_some() && sig.return_ty == Ty::Prim(Prim::String);
        let is_labeled = if is_text {
            self.is_text_labeled(&targs, args)
        } else {
            Some(false)
        };
        self.keep_generic_use(expr_id, sig, called.outer, targs);

        is_labeled.map_or(Ty::Unknown, |is_labeled| {
            let is_labeled = is_labeled || has_labeled || called.on_a_labeled;
            worked_out(&sig.return_ty, self.unifier.resolve_deep(&ret), is_labeled)
        })
    }

    /// Reads the arguments that may give their label to the result of `called`, and lets a labeled one be what's
    /// `asked`. Whether there is one. On a labeled value the result has the label anyway.
    fn let_labeled_in(
        &mut self,
        called: &Called<'_>,
        asked: &mut [AskedParam],
        args: &[CallArg],
        read: &mut BTreeMap<ExprId, Ty>,
    ) -> bool {
        if called.on_a_labeled {
            return false;
        }
        let mut has_labeled = false;
        for (at, arg) in params_of(asked, args).into_iter().zip(args) {
            let Some(AskedParam { name, ty, .. }) = at.and_then(|at| asked.get_mut(at)) else {
                continue;
            };
            let mut params = called.sig.params.iter();
            let Some(param) = params.find(|param| param.name == *name) else {
                continue;
            };
            if called.library.is_some()
                && matches!(&param.ty, Ty::Fn(it) if as_list_ty(&it.ret).is_some())
            {
                has_labeled |= self.let_labeled_list_in(ty, arg.value, read);
            }
            has_labeled |= called.passes_label_on(param) && self.let_labeled(ty, arg.value, read);
        }
        has_labeled
    }

    /// Reads `value`, which is `asked` to be of a type without a label, and lets it have one. Whether it does: what's
    /// worked out from it has the label too then.
    pub(in crate::infer) fn let_labeled(
        &mut self,
        asked: &mut Ty,
        value: ExprId,
        read: &mut BTreeMap<ExprId, Ty>,
    ) -> bool {
        let plain = self.unifier.resolve_deep(asked);
        // A type that's still open becomes that of the value, with its label.
        if plain.contains_var() {
            return false;
        }
        // With no type expected of it, a part of `user.nick ?? ""` may have the label too.
        let is_alone = is_said_by_the_value(&plain) && self.is_read_alone(value);
        let given = match read.get(&value) {
            Some(ty) => ty.clone(),
            None => self.type_expr(value, (!is_alone).then_some(&plain)),
        };
        let given_now = self.unifier.resolve_deep(&given);
        read.insert(value, given);
        let labeled = Ty::pii(plain.clone());
        let fits = |expected: &Ty| fits(self.db, &given_now, expected, FitSite::Normal).is_ok();
        let has_label = !fits(&plain) && fits(&labeled);
        if has_label {
            *asked = labeled;
        }
        has_label
    }

    /// Reads `value`, a function that gives a list and that's for a parameter of the type `asked`, and lets it give one
    /// that's labeled as a whole. Whether it does: how many items there are is personal too then.
    fn let_labeled_list_in(
        &mut self,
        asked: &mut Ty,
        value: ExprId,
        read: &mut BTreeMap<ExprId, Ty>,
    ) -> bool {
        let Ty::Fn(function) = self.unifier.resolve_deep(asked) else {
            return false;
        };
        let is_open = function.ret.contains_var();
        let labeled = Ty::pii(function.ret.without_labels());
        let labeled = Ty::func(function.params.clone(), labeled);
        let given = match read.get(&value) {
            Some(ty) => ty.clone(),
            None if is_open => self.type_expr(value, Some(asked)),
            None if function.ret.contains_label() => self.type_expr(value, Some(&labeled)),
            None => return false,
        };
        let given = self.unifier.resolve_deep(&given);
        let is_right = !is_open && fits(self.db, &given, &labeled, FitSite::Normal).is_ok();
        let gives_labeled = matches!(&given, Ty::Fn(it) if matches!(it.ret, Ty::Pii(_)));
        if gives_labeled {
            *asked = labeled;
        }
        // Where the expected type says what an item is, one without a label takes it.
        read.insert(value, if is_right { asked.clone() } else { given });
        gives_labeled
    }

    /// Reads the arguments that name a currency, `Usd` in `price.converted(to: Usd, …)`: those for a type
    /// parameter that the signature has in a `Money< >`. A currency is expected there, so its bare name is
    /// one, and nothing else fits (Language specification → Types → Money and Currency, rule 2).
    fn read_currencies(
        &mut self,
        called: &Called<'_>,
        targs: &[Ty],
        values: &[(ExprId, Ty)],
        read: &mut BTreeMap<ExprId, Ty>,
    ) {
        let sig = called.sig;
        let types = sig.params.iter().map(|param| &param.ty);
        let types: Vec<&Ty> = types.chain([&sig.return_ty]).collect();
        let is_of_an_amount = |param: &TypeParamSig| {
            let amount = Ty::std_adt(StdId::MONEY, [Ty::Param(param.id)]);
            types.iter().any(|ty| ty.any_node(&|part| *part == amount))
        };
        let params = sig.type_params.iter().zip(targs);
        let currencies: Vec<&Ty> = params
            .filter(|(param, targ)| matches!(targ, Ty::Var(_)) && is_of_an_amount(param))
            .map(|(_, targ)| targ)
            .collect();
        let any = Ty::std_adt(StdId::CURRENCY, []);
        for (value, _) in values.iter().filter(|(_, ty)| currencies.contains(&ty)) {
            let ty = match read.get(value) {
                Some(ty) => ty.clone(),
                None => self.type_expr(*value, Some(&any)),
            };
            let ty = self.unifier.resolve_deep(&ty);
            let is_one = fits(self.db, &ty, &any, FitSite::Normal).is_ok();
            if !is_one {
                self.emit_expr(
                    *value,
                    T010::Mismatch {
                        found: Arg::Ty(self.print_ty(&ty)),
                        expected: Arg::Ty(self.print_ty(&any)),
                    },
                );
            }
            read.insert(*value, if is_one { ty } else { Ty::Unknown });
        }
    }

    /// Whether no type parameter that's still open in what's `given` by the `call` could make it fit `expected`.
    fn is_misfit(&self, call: ExprId, given: &Ty, expected: &Ty) -> bool {
        let [given, expected] = [given, expected].map(|ty| self.unifier.resolve_deep(ty));
        let (given, expected) = (given.behind_null(), expected.behind_null());
        let border = self.border_of(call, given, expected);
        !matches!(given, Ty::Var(_))
            && !expected.contains_var()
            && fits(self.db, given, expected, FitSite::Normal) == FitResult::Mismatch
            && across(self.db, given, expected, border).is_err()
    }

    /// The type of the function `key` as a value, not called: `label` in `names.map(label)`.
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
            ..Called::new(sig, "")
        };
        let ty = self.type_as_value(expr_id, &called);
        with_owners(ty, sig, &signature.owner_slots)
    }

    /// The type of `called` as a value. Its type parameters are what the place it's used in says, and it's
    /// without its options (Language specification → Types → Function types, rule 6).
    pub(in crate::infer) fn type_as_value(&mut self, expr_id: ExprId, called: &Called<'_>) -> Ty {
        if called.sig.params.iter().any(|param| param.is_lost) {
            return Ty::Unknown;
        }
        let targs = self.type_args_of(expr_id, called, &[]);
        let params = called.sig.params.iter().filter(|param| !param.has_default);
        let params: Vec<Ty> = params.map(|p| called.in_this_call(&p.ty, &targs)).collect();
        let ty = Ty::func(params, called.in_this_call(&called.sig.return_ty, &targs));
        self.keep_generic_use(expr_id, called.sig, called.outer, targs);
        ty
    }

    /// A type for each type parameter: those in `< >`, or variables that the arguments decide.
    fn type_args_of(
        &mut self,
        expr_id: ExprId,
        called: &Called<'_>,
        type_args: &[TypeRefId],
    ) -> Vec<Ty> {
        let (outer, params) = called.sig.type_params.split_at(called.outer);
        let outer = outer.iter().map(|param| Ty::Param(param.id));
        if type_args.is_empty() {
            return outer.chain(self.fresh_type_args(params)).collect();
        }
        let is_written = |param: &&TypeParamSig| !called.is_of_the_receiver(param);
        let wanted: Vec<&TypeParamSig> = params.iter().filter(is_written).collect();
        let may_be_left_off = |param: &&&TypeParamSig| is_only_of_options(called.sig, param);
        let needed = wanted.len() - wanted.iter().rev().take_while(may_be_left_off).count();
        if !(needed..=wanted.len()).contains(&type_args.len()) {
            let expected = match type_args.len().clamp(needed, wanted.len()) {
                1 => "1 type".to_owned(),
                number => format!("{number} types"),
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
        let own = params.iter().map(|param| {
            let written = written.by_ref().take(usize::from(is_written(&param)));
            match written.last() {
                Some(&ty) => self.lower_type_ref(ty),
                None if is_written(&param) && !is_only_of_options(called.sig, param) => Ty::Unknown,
                None => Ty::Var(self.unifier.fresh()),
            }
        });
        outer.chain(own).collect()
    }

    /// Whether `on` may stand where the first parameter, of the type `first`, is. Its type decides
    /// the type parameters in `first`. It has an error otherwise.
    fn fits_the_receiver(
        &mut self,
        expr_id: ExprId,
        called: &Called<'_>,
        on: &Receiver,
        first: &Ty,
        targs: &[Ty],
    ) -> bool {
        let wanted = first.subst_params(targs);
        // `fee.plusSame(price)`: a `Money<Usd>` is a `Money<Currency>` too.
        let is_right = self.unifier.unify(&on.ty, &wanted) || {
            let found = self.unifier.resolve_deep(&on.ty);
            fits(self.db, &found, &wanted, FitSite::Normal) == FitResult::Exact
        };
        if !is_right {
            let found = self.unifier.resolve_deep(&on.ty);
            let wanted = self.unifier.resolve_deep(&wanted);
            self.emit_mismatch(on.expr, &found, &wanted, FitSite::Normal);
            return false;
        }
        // Two amounts in any `Currency` may have two, so no one `C` is that of both. Of the library, only
        // `sum` asks for a list of one currency, and only `compare` for a second amount in the same one.
        let is_amount = |ty: &Ty| {
            matches!(ty, Ty::Adt(money) if money.def.is_std(StdId::MONEY)
            && matches!(money.args[..], [Ty::Param(_)]))
        };
        let is_any = |ty: &Ty| matches!(ty, Ty::Adt(adt) if adt.def.is_std(StdId::CURRENCY));
        if !self.unifier.resolve_deep(&wanted).any_node(&is_any) {
            return true;
        }
        if matches!(first, Ty::Adt(list) if list.args.iter().any(is_amount)) {
            self.emit_expr(expr_id, T014::ListSumCurrency {});
            return false;
        }
        let mut others = called.sig.params.iter().skip(1);
        if is_amount(first) && others.any(|param| param.ty == *first) {
            let (op, method) = ("compare", "compareSame");
            self.emit_expr(expr_id, T011::OpenCurrency { op, method });
            return false;
        }
        true
    }
}
