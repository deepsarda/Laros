//! Argument checking (positional/named/default), `WrongArgCount` formatting, and Calls rule 7
//! (`action()`/`formFor()` task arguments).

use std::collections::BTreeMap;

use laros_base::{ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T015;
use laros_hir::{CallArg, Expr, ExprId, LocalOrigin, Resolution};

use crate::fits::FitSite;
use crate::ty::Ty;

use super::super::InferCtx;

/// The parameter that each argument is for: by its name, or by its place. `None` where there's no such
/// parameter, and for each one without a name behind one that's lost to an error.
fn params_of(params: &[(Name, Ty, bool)], args: &[CallArg]) -> Vec<Option<usize>> {
    let mut places = 0..params.len();
    let mut has_lost = false;
    let param_of = |arg: &CallArg| {
        has_lost |= arg.is_lost();
        match &arg.name {
            _ if arg.is_lost() => None,
            Some(name) => params.iter().position(|(param, _, _)| param == name),
            None if has_lost => None,
            None => places.next(),
        }
    };
    args.iter().map(param_of).collect()
}

/// Each argument that has a parameter, with the type of it.
pub(super) fn with_param_types(params: &[(Name, Ty, bool)], args: &[CallArg]) -> Vec<(ExprId, Ty)> {
    let of = params_of(params, args).into_iter();
    of.zip(args)
        .filter_map(|(param, arg)| Some((arg.value, params[param?].1.clone())))
        .collect()
}

impl InferCtx<'_> {
    pub(in crate::infer) fn check_args_simple(
        &mut self,
        expr_id: ExprId,
        callee: &str,
        params: &[(Name, Ty, bool)],
        args: &[CallArg],
    ) {
        self.check_args(expr_id, callee, params, args, &BTreeMap::new());
    }

    /// Checks `args` against `params`: a name, a type, and whether it has a default. An argument in
    /// `read` was typed already.
    pub(in crate::infer::call) fn check_args(
        &mut self,
        expr_id: ExprId,
        callee: &str,
        params: &[(Name, Ty, bool)],
        args: &[CallArg],
        read: &BTreeMap<ExprId, Ty>,
    ) {
        // One lost to an error may have stood for several, so what's behind it can be for any parameter.
        let has_lost = args.iter().any(CallArg::is_lost);
        // The same for a parameter, which has no name then.
        let has_lost_param = params.iter().any(|(name, _, _)| name.is_missing());
        let mut provided = vec![false; params.len()];
        let mut has_too_many = false;

        for (arg, param) in args.iter().zip(params_of(params, args)) {
            if let Some(param) = param {
                provided[param] = true;
                self.check_value(arg.value, &params[param].1, read);
                continue;
            }
            match &arg.name {
                Some(name) if !arg.is_lost() && !has_lost_param => self.emit_expr(
                    arg.value,
                    T015::UnknownArgName {
                        callee: callee.to_owned(),
                        name: name.clone(),
                    },
                ),
                Some(_) => {}
                None => has_too_many |= !has_lost,
            }
            self.check_value(arg.value, &Ty::Unknown, read);
        }

        if has_too_many && !has_lost_param {
            self.emit_wrong_count(expr_id, callee, params.len(), args.len());
            return;
        }

        if has_lost {
            return;
        }
        for (idx, (pname, ty, has_default)) in params.iter().enumerate() {
            // Nothing can be passed for a `void`: `Ok()` of a `Result<void, E>`.
            let may_be_left_off = *has_default || self.unifier.resolve_deep(ty) == Ty::Void;
            if !provided[idx] && !may_be_left_off && !pname.is_missing() {
                self.emit_expr(
                    expr_id,
                    T015::MissingArg {
                        callee: callee.to_owned(),
                        name: pname.clone(),
                    },
                );
            }
        }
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
        // Either of the two may stand for any parameter, so nothing is known about the others.
        let mut has_lost = false;
        let mut has_name = false;
        for (at, arg) in args.iter().enumerate() {
            has_lost |= arg.is_lost();
            if let Some(name) = arg.name.as_ref().filter(|_| !arg.is_lost()) {
                has_name = true;
                self.emit_expr(
                    arg.value,
                    T015::UnknownArgName {
                        callee: callee.to_owned(),
                        name: name.clone(),
                    },
                );
            }
            let param = params.get(at).filter(|_| !has_lost && !has_name);
            let expected = param.unwrap_or(&Ty::Unknown);
            let _ = self.check_expr(arg.value, expected, FitSite::Normal);
        }
        // Nothing can be passed for a `void`.
        let least = params.iter().filter(|ty| **ty != Ty::Void).count();
        if !has_lost && !has_name && !(least..=params.len()).contains(&args.len()) {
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
    /// can't say by itself, like a bare case, is no error of its own then.
    pub(in crate::infer) fn read_args(&mut self, args: &[CallArg]) {
        for arg in args {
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

    /// Calls rule 7 parts 1 & 2: `action(fn)` / `formFor(fn)` accept only a local body function,
    /// an exposed server function, or a lambda; a local task function may only be passed once
    /// (tracked by [`LocalId`](laros_hir::LocalId), never `Name`).
    pub(in crate::infer::call) fn check_task_arg(
        &mut self,
        call_expr: ExprId,
        helper_name: &str,
        arg_expr: ExprId,
    ) {
        if matches!(self.body.exprs[arg_expr], Expr::Lambda(_)) {
            let _ = self.type_expr(arg_expr, None);
            return;
        }
        let res = self.res.expr_resolutions.get(arg_expr).cloned();
        match res {
            Some(Resolution::Local(local)) => {
                let local_info = &self.body.locals[local];
                if !matches!(local_info.origin, LocalOrigin::Function) {
                    self.emit_expr(
                        arg_expr,
                        T015::InvalidTaskArg {
                            name: helper_name.to_owned(),
                        },
                    );
                    return;
                }
                let name = local_info.name.clone();
                let count = self.local_task_uses.entry(local).or_insert(0);
                *count += 1;
                if *count > 1 {
                    self.emit_expr(call_expr, T015::LocalTaskExclusivity { name });
                }
            }
            Some(Resolution::Item(key)) if key.kind == ItemKind::Function => {}
            Some(Resolution::Unknown) => {}
            Some(
                Resolution::Item(_)
                | Resolution::TypeParam(_)
                | Resolution::SelfType
                | Resolution::External(_)
                | Resolution::Std(_)
                | Resolution::Currency(_)
                | Resolution::CaseWaiting
                | Resolution::FieldWaiting,
            )
            | None => {
                self.emit_expr(
                    arg_expr,
                    T015::InvalidTaskArg {
                        name: helper_name.to_owned(),
                    },
                );
            }
        }
    }
}
