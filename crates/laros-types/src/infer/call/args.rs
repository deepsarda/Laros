//! Argument checking (positional/named/default) and `WrongArgCount` formatting.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::messages::T015;
use laros_diagnostics::{Arg, BodyNode, Diagnostic, Message};
use laros_hir::{CallArg, Expr, ExprId, Literal};

use crate::cases::Union;
use crate::fits::FitSite;
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::member::written_path;
use super::super::near_names::name_in;
use super::super::unify::vars_of;
use super::function::Called;

/// A parameter, as one call asks for it.
#[derive(Clone)]
pub(in crate::infer) struct AskedParam {
    pub(in crate::infer) name: Name,
    pub(in crate::infer) ty: Ty,
    /// Whether it's an option, which a call passes by its name, and may leave out if it has a default.
    pub(in crate::infer) is_option: bool,
}

impl AskedParam {
    pub(in crate::infer) const fn new(name: Name, ty: Ty, is_option: bool) -> Self {
        Self {
            name,
            ty,
            is_option,
        }
    }
}

/// What [`places_of`] says for `params`.
pub(super) fn params_of(params: &[AskedParam], args: &[CallArg]) -> Vec<Option<usize>> {
    let params = params.iter().map(|it| (it.name.clone(), it.is_option));
    places_of(&params.collect::<Vec<_>>(), args)
}

/// The place of the parameter that each argument is for: by its name, or by its place. `None` where there's no such
/// parameter, and for each one without a name behind one that's lost to an error. An option that has its name in the
/// call is for no other argument. Each of the `params` has its name, and whether it's an option.
#[must_use]
pub fn places_of(params: &[(Name, bool)], args: &[CallArg]) -> Vec<Option<usize>> {
    let is_named = |name| args.iter().any(|arg| arg.name.as_ref() == Some(name));
    let is_free = |at: &usize| !(params[*at].1 && is_named(&params[*at].0));
    let mut places = (0..params.len()).filter(is_free);
    let mut has_lost = false;
    let param_of = |arg: &CallArg| {
        has_lost |= arg.is_lost();
        match &arg.name {
            _ if arg.is_lost() => None,
            Some(name) => params.iter().position(|(param, _)| param == name),
            None if has_lost => None,
            None => places.next(),
        }
    };
    args.iter().map(param_of).collect()
}

/// The first argument without a name behind one with a name, where it can't stand (Language specification → Expressions →
/// Calls, rule 1). One that's for an option only lacks its name. `of` is what [`params_of`] gives.
pub(super) fn misplaced(
    params: &[AskedParam],
    args: &[CallArg],
    of: &[Option<usize>],
) -> Option<usize> {
    let mut args = args.iter().zip(of).enumerate();
    args.find(|(_, (arg, _))| arg.name.is_some())?;
    let found = args.find(|(_, (arg, param))| {
        arg.name.is_none() && param.is_some_and(|it| !params[it].is_option)
    });
    found.map(|(place, _)| place)
}

/// Each argument that has a parameter, with the type of it.
pub(super) fn with_param_types(params: &[AskedParam], args: &[CallArg]) -> Vec<(ExprId, Ty)> {
    let of = params_of(params, args).into_iter();
    of.zip(args)
        .filter_map(|(param, arg)| Some((arg.value, params[param?].ty.clone())))
        .collect()
}

impl InferCtx<'_> {
    pub(in crate::infer) fn check_args_simple(
        &mut self,
        expr_id: ExprId,
        callee: &str,
        params: &[AskedParam],
        args: &[CallArg],
    ) {
        self.check_args(expr_id, callee, params, args, &BTreeMap::new());
    }

    /// Checks `args` against `params`. An argument in `read` was typed already.
    pub(in crate::infer) fn check_args(
        &mut self,
        expr_id: ExprId,
        callee: &str,
        params: &[AskedParam],
        args: &[CallArg],
        read: &BTreeMap<ExprId, Ty>,
    ) {
        for (value, ty) in self.check_args_but_open(expr_id, Err(callee), params, args, read) {
            self.check_value(value, &ty, read);
        }
    }

    /// Does what [`Self::check_args`] does, and gives back the arguments that aren't read yet, each with the type of
    /// its parameter: those that can't be read by themselves, like a bare case and `[]`, where no other argument says
    /// what that type is.
    pub(in crate::infer::call) fn check_args_but_open(
        &mut self,
        expr_id: ExprId,
        called: Result<&Called<'_>, &str>,
        params: &[AskedParam],
        args: &[CallArg],
        read: &BTreeMap<ExprId, Ty>,
    ) -> Vec<(ExprId, Ty)> {
        let callee = called.map_or_else(|it| it, |it| it.name);
        let mut waiting = Vec::new();
        // A parameter lost to an error has no name, and may have stood for several.
        let has_lost_param = params.iter().any(|param| param.name.is_missing());
        let mut provided = vec![false; params.len()];
        let of = params_of(params, args);
        let mut left = args.iter().zip(&of).filter(|(_, param)| param.is_none());
        let has_too_many = left.clone().any(|(arg, _)| arg.name.is_none());
        let has_unknown_name = left.any(|(arg, _)| arg.name.is_some());
        let without_arg = (params.iter().enumerate()).filter(|(at, _)| !of.contains(&Some(*at)));
        let without_arg = without_arg.map(|(_, param)| (param.name.clone(), param.is_option));
        let without_arg: Vec<(Name, bool)> = without_arg.collect();
        let is_known = !has_too_many && !has_lost_param;
        let misplaced = misplaced(params, args, &of).filter(|_| is_known);

        for (place, (arg, param)) in args.iter().zip(of).enumerate() {
            let mut wanted = &Ty::Unknown;
            let callee = callee.to_owned();
            if let Some(param) = param {
                let it = &params[param];
                let name = it.name.clone();
                let is_second = std::mem::replace(&mut provided[param], true);
                if misplaced == Some(place) {
                    self.emit_expr(arg.value, T015::PositionalBehindNamed {});
                    wanted = &it.ty;
                } else if is_second {
                    self.emit_expr(arg.value, T015::GivenTwice { name, callee });
                } else if it.is_option && arg.name.is_none() && is_known {
                    self.emit_without_name(expr_id, called, params, args, (place, param));
                } else {
                    wanted = &it.ty;
                }
            } else if let Some(name) = &arg.name
                && !has_lost_param
            {
                let at = self.name_of_arg(expr_id, arg.value);
                self.emit_no_parameter(at, &callee, name, &without_arg);
            }
            if self.waits_for_a_type(arg.value, wanted) {
                waiting.push((arg.value, wanted.clone()));
            } else {
                self.check_value(arg.value, wanted, read);
            }
        }
        // A lambda behind it may have said the type.
        let is_open = |(value, ty): &(ExprId, Ty)| self.waits_for_a_type(*value, ty);
        let (open, known): (Vec<_>, Vec<_>) = waiting.into_iter().partition(is_open);
        for (value, ty) in known {
            self.check_value(value, &ty, read);
        }

        if has_too_many && !has_lost_param {
            self.emit_wrong_count(expr_id, callee, params.len(), args.len());
            return open;
        }

        // A name that's unknown may be meant for the parameter that's missing, and so may a value in the wrong place.
        if has_unknown_name || misplaced.is_some() {
            return open;
        }
        for (param, was_provided) in params.iter().zip(provided) {
            let is_required = called.is_ok_and(|it| it.has_required_option(&param.name));
            // Nothing can be passed for a `void`: `Ok()` of a `Result<void, E>`.
            let may_be_left_off =
                param.is_option && !is_required || self.unifier.resolve_deep(&param.ty) == Ty::Void;
            if !was_provided && !may_be_left_off && !param.name.is_missing() {
                let (callee, name) = (callee.to_owned(), param.name.clone());
                let union = Union::of(self.db, &param.ty);
                let case = union.and_then(|union| {
                    let mut cases = union.cases();
                    Some(cases.find(|case| case.holds_nothing(self.db))?.name)
                });
                let error: Message = match case {
                    Some(case) => T015::MissingChoice { callee, name, case }.into(),
                    None => T015::MissingArg { callee, name }.into(),
                };
                self.emit_expr(expr_id, error);
            }
        }
        open
    }

    /// Does the same for a call whose place asks for nothing. What its result `ret` leaves open is said by what the
    /// arguments give, and nothing is asked of them for it: the `U` of `users.map((User one) => one.email)`.
    pub(in crate::infer::call) fn check_args_unasked(
        &mut self,
        expr_id: ExprId,
        called: &Called<'_>,
        params: &[AskedParam],
        args: &[CallArg],
        read: &BTreeMap<ExprId, Ty>,
        ret: &Ty,
    ) -> Vec<(ExprId, Ty)> {
        let open = vars_of(&self.unifier.resolve_deep(ret));
        let mut unasked = params.to_vec();
        for param in &mut unasked {
            let ty = self.unifier.resolve_deep(&param.ty);
            param.ty = ty.subst_vars(&|var| open.contains(&var).then_some(Ty::Unknown));
        }
        let waiting = self.check_args_but_open(expr_id, Ok(called), &unasked, args, read);
        for (param, arg) in params_of(params, args).into_iter().zip(args) {
            let given = self.types.expr_ty.get(arg.value).cloned();
            if let (Some(param), Some(given)) = (param, given) {
                self.unifier.solve_vars(&given, &params[param].ty);
            }
        }
        self.unifier.give_up_on(ret);
        waiting
    }

    /// Says that the argument `place` of `call` goes by its name. In its order it's for the option `at`, and it could
    /// be for any other that's left and takes the same. `called` is the function, or a name where only the parameters
    /// are known.
    fn emit_without_name(
        &mut self,
        call: ExprId,
        called: Result<&Called<'_>, &str>,
        params: &[AskedParam],
        args: &[CallArg],
        (place, at): (usize, usize),
    ) {
        let AskedParam { name, ty, .. } = &params[at];
        let could_be = |it: &&AskedParam| {
            let is_named = args.iter().any(|arg| arg.name.as_ref() == Some(&it.name));
            it.is_option && it.ty == *ty && !is_named
        };
        let names: Vec<&Name> = params.iter().filter(could_be).map(|it| &it.name).collect();
        // Once it has a name, a value behind it would be for the parameter before its own.
        let is_last = args[place + 1..].iter().all(|arg| arg.name.is_some());
        let has_fix = is_last && called.is_ok_and(|it| it.on.is_some());
        let at = self.anchor_at(BodyNode::Expr(args[place].value.into_raw()));
        let callee = called.map_or_else(|it| it, |it| it.name);
        let mut error = Diagnostic::without_name(at, callee, &names, has_fix);
        if let (Ok(called), [_]) = (called, &*names)
            && called.library.is_some()
            && called.on.is_none()
            && let Expr::Call { callee: path, .. } = &self.body.exprs[call]
            && let Some(path) = written_path(self.body, *path)
        {
            let is_shown = |it: &&AskedParam| {
                !it.is_option || it.name == *name || called.has_required_option(&it.name)
            };
            let shown = params.iter().filter(is_shown);
            let shown =
                shown.map(|it| format!("{}{}", it.name, if it.is_option { ": …" } else { "" }));
            let form = format!("{path}({})", shown.collect::<Vec<_>>().join(", "));
            let name = name.clone();
            error.message = T015::OptionOfModule { name, callee, form }.into();
        }
        self.diagnostics.push(error);
    }

    /// The name in front of `value`, one of the arguments of `call`. Some may be checked before the others.
    fn name_of_arg(&self, call: ExprId, value: ExprId) -> BodyNode {
        let Expr::Call { args, .. } = &self.body.exprs[call] else {
            return BodyNode::Expr(value.into_raw());
        };
        let at = args.iter().position(|arg| arg.value == value);
        name_in(call, at.unwrap_or_default())
    }

    /// Checks `reason`, the one that `callee` asks for: a text that's written right there, with something in it.
    pub(in crate::infer) fn check_reason(&mut self, callee: &str, reason: ExprId) {
        let written = &self.body.exprs[reason];
        let is_there =
            matches!(written, Expr::Lit(Literal::String(text)) if !text.trim().is_empty());
        if !is_there {
            let callee = callee.to_owned();
            self.emit_expr(reason, T015::ReasonNotWritten { callee });
        }
    }

    /// Whether `value` can't be read before something says what `ty`, the type of its parameter, is.
    fn waits_for_a_type(&self, value: ExprId, ty: &Ty) -> bool {
        self.unifier.resolve_deep(ty).contains_var()
            && !matches!(self.body.exprs[value], Expr::Lambda(_))
            && !self.is_read_alone(value)
    }

    /// Checks `args` against the `params` of a function that's only known by its type. The names in there
    /// only tell a reader what it gets (Types → Function types, rule 5).
    pub(in crate::infer::call) fn check_args_of_value(
        &mut self,
        expr_id: ExprId,
        callee: &str,
        params: &[Ty],
        args: &[CallArg],
    ) {
        // One with a name may stand for any parameter, so nothing is known about the others.
        let mut has_name = false;
        for (at, arg) in args.iter().enumerate() {
            if let Some(name) = &arg.name {
                has_name = true;
                self.emit_no_parameter(name_in(expr_id, at), callee, name, &[]);
            }
            let param = params.get(at).filter(|_| !has_name);
            let expected = param.unwrap_or(&Ty::Unknown);
            let _ = self.check_expr(arg.value, expected, FitSite::Normal);
        }
        // Nothing can be passed for a `void`.
        let least = params.iter().filter(|ty| **ty != Ty::Void).count();
        if !has_name && !(least..=params.len()).contains(&args.len()) {
            self.emit_wrong_count(expr_id, callee, params.len(), args.len());
        }
    }

    fn emit_wrong_count(&mut self, expr_id: ExprId, callee: &str, takes: usize, found: usize) {
        self.emit_expr(
            expr_id,
            T015::WrongArgCount {
                callee: callee.to_owned(),
                expected: match takes {
                    1 => "1 argument".to_owned(),
                    _ => format!("{takes} arguments"),
                },
                found: Arg::Count(found as u32),
            },
        );
    }

    /// Reads the arguments of a call that has an error already, or whose function isn't known: what one
    /// can't say by itself, like a bare case, is no error of its own then. A function's name may be what it takes.
    pub(in crate::infer) fn read_args(&mut self, args: &[CallArg]) {
        self.pass_on(args.iter().map(|arg| arg.value));
        for arg in args {
            self.takes_a_function(arg.value);
            self.check_value(arg.value, &Ty::Unknown, &BTreeMap::new());
        }
    }

    /// Checks an argument, a field or an attribute, which `read` has the type of if it was read already.
    pub(in crate::infer) fn check_value(
        &mut self,
        expr_id: ExprId,
        expected: &Ty,
        read: &BTreeMap<ExprId, Ty>,
    ) {
        match read.get(&expr_id) {
            Some(ty) => {
                self.check_fit_and_record(expr_id, ty, expected, FitSite::Normal);
            }
            None => {
                let _ = self.check_expr(expr_id, expected, FitSite::Normal);
            }
        }
    }
}
