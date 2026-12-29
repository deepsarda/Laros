//! Argument checking (positional/named/default, `StdParam::alt_ty`, `optional_index_param`),
//! `WrongArgCount` formatting, and Calls rule 7 (`action()`/`formFor()` task arguments).

use laros_base::{ItemKind, Name};
use laros_diagnostics::Arg;
use laros_diagnostics::messages::T015;
use laros_hir::{CallArg, Expr, ExprId, LocalOrigin, Resolution};

use crate::fits::{FitSite, fits};
use crate::stdlib::MemberSig;
use crate::ty::{Prim, Ty};

use super::super::InferCtx;

impl InferCtx<'_> {
    pub(in crate::infer::call) fn check_args_simple(
        &mut self,
        expr_id: ExprId,
        callee: &str,
        params: &[(Name, Ty, bool)],
        args: &[CallArg],
    ) {
        self.check_args_inner(expr_id, callee, params, args, false, &[]);
    }

    pub(in crate::infer::call) fn check_args_with_std_sig(
        &mut self,
        expr_id: ExprId,
        sig: &'static MemberSig,
        params: &[(Name, Ty, bool)],
        args: &[CallArg],
        owner_args: &[Ty],
        self_ty: Option<&Ty>,
    ) {
        let mut subst_args = owner_args.to_vec();
        for _ in sig.type_params {
            subst_args.push(Ty::Var(self.unifier.fresh()));
        }
        let alt_tys: Vec<Option<Ty>> = sig
            .params
            .iter()
            .map(|p| {
                p.alt_ty.map(|alt| {
                    alt.to_ty(self_ty, 0, owner_args.len() as u32)
                        .subst_params(&subst_args)
                })
            })
            .collect();
        self.check_args_inner(
            expr_id,
            sig.name,
            params,
            args,
            sig.flags.optional_index_param,
            &alt_tys,
        );
    }

    fn check_args_inner(
        &mut self,
        expr_id: ExprId,
        callee: &str,
        params: &[(Name, Ty, bool)],
        args: &[CallArg],
        opt_index: bool,
        alt_tys: &[Option<Ty>],
    ) {
        let mut provided = vec![false; params.len()];
        let mut pos_idx = 0usize;
        // One lost to an error may have stood for several, so what's behind it can be for any parameter.
        let mut has_lost = false;
        // The same for a parameter, which has no name then.
        let has_lost_param = params.iter().any(|(name, _, _)| name.is_missing());

        for arg in args {
            has_lost |= arg.is_lost();
            if arg.is_lost() || (has_lost && arg.name.is_none()) {
                let _ = self.type_expr(arg.value, None);
            } else if let Some(arg_name) = &arg.name {
                if let Some((idx, (_, pty, _))) = params
                    .iter()
                    .enumerate()
                    .find(|(_, (pn, _, _))| pn.as_str() == arg_name.as_str())
                {
                    provided[idx] = true;
                    let alt = alt_tys.get(idx).and_then(Option::as_ref);
                    self.check_single_arg(arg.value, pty, alt, false);
                } else {
                    if !has_lost_param {
                        self.emit_expr(
                            arg.value,
                            T015::UnknownArgName {
                                callee: callee.to_owned(),
                                name: arg_name.clone(),
                            },
                        );
                    }
                    let _ = self.type_expr(arg.value, None);
                }
            } else if pos_idx < params.len() {
                provided[pos_idx] = true;
                let pty = params[pos_idx].1.clone();
                let alt = alt_tys.get(pos_idx).and_then(Option::as_ref);
                let allow_idx = opt_index && pos_idx == 0;
                self.check_single_arg(arg.value, &pty, alt, allow_idx);
                pos_idx += 1;
            } else {
                let _ = self.type_expr(arg.value, None);
                pos_idx += 1;
            }
        }

        if pos_idx > params.len() && !has_lost_param {
            let expected = if params.len() == 1 {
                "1 argument".to_owned()
            } else {
                format!("{} arguments", params.len())
            };
            self.emit_expr(
                expr_id,
                T015::WrongArgCount {
                    callee: callee.to_owned(),
                    expected,
                    found: Arg::Count(args.len() as u32),
                },
            );
            return;
        }

        if has_lost {
            return;
        }
        for (idx, (pname, _, has_default)) in params.iter().enumerate() {
            if !provided[idx] && !has_default && !pname.is_missing() {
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

    fn check_single_arg(
        &mut self,
        expr_id: ExprId,
        expected: &Ty,
        alt_ty: Option<&Ty>,
        allow_opt_index: bool,
    ) {
        if allow_opt_index && matches!(self.body.exprs[expr_id], Expr::Lambda(_)) {
            let _ = self.check_lambda_with_optional_index(expr_id, expected);
            return;
        }
        if let Some(alt) = alt_ty {
            let actual = self.type_expr(expr_id, Some(expected));
            let a = self.unifier.resolve_deep(&actual);
            if a.contains_unknown() || fits(self.db, &a, alt, FitSite::Normal).is_ok() {
                return;
            }
            self.check_fit_and_record(expr_id, &actual, expected, FitSite::Normal);
            return;
        }
        let _ = self.check_expr(expr_id, expected, FitSite::Normal);
    }

    fn check_lambda_with_optional_index(&mut self, expr_id: ExprId, expected_fn: &Ty) -> Ty {
        let Ty::Fn(fn_ty) = expected_fn else {
            return self.type_expr(expr_id, Some(expected_fn));
        };
        let Expr::Lambda(ib_id) = self.body.exprs[expr_id] else {
            return self.check_expr(expr_id, expected_fn, FitSite::Normal);
        };
        let param_count = self.body.inner[ib_id].params.len();
        if param_count == fn_ty.params.len() + 1 {
            let mut extended = fn_ty.params.to_vec();
            extended.push(Ty::Prim(Prim::Number));
            let ext_fn = Ty::func(extended, fn_ty.ret.clone());
            return self.type_lambda(expr_id, ib_id, Some(&ext_fn));
        }
        self.type_lambda(expr_id, ib_id, Some(expected_fn))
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
