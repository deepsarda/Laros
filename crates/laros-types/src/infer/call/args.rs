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

impl InferCtx<'_> {
    pub(in crate::infer::call) fn check_args_simple(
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
        let mut provided = vec![false; params.len()];
        let mut pos_idx = 0usize;
        // One lost to an error may have stood for several, so what's behind it can be for any parameter.
        let mut has_lost = false;
        // The same for a parameter, which has no name then.
        let has_lost_param = params.iter().any(|(name, _, _)| name.is_missing());

        for arg in args {
            has_lost |= arg.is_lost();
            if arg.is_lost() || (has_lost && arg.name.is_none()) {
                self.type_unless_read(arg.value, read);
            } else if let Some(arg_name) = &arg.name {
                if let Some((idx, (_, pty, _))) = params
                    .iter()
                    .enumerate()
                    .find(|(_, (pn, _, _))| pn.as_str() == arg_name.as_str())
                {
                    provided[idx] = true;
                    self.check_single_arg(arg.value, pty, read);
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
                    self.type_unless_read(arg.value, read);
                }
            } else if pos_idx < params.len() {
                provided[pos_idx] = true;
                let pty = params[pos_idx].1.clone();
                self.check_single_arg(arg.value, &pty, read);
                pos_idx += 1;
            } else {
                self.type_unless_read(arg.value, read);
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
        for (idx, (pname, ty, has_default)) in params.iter().enumerate() {
            // Nothing can be passed for a `void`: `Ok()` of a `Result<void, E>`.
            let may_be_left_off = *has_default || *ty == Ty::Void;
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

    fn type_unless_read(&mut self, expr_id: ExprId, read: &BTreeMap<ExprId, Ty>) {
        if !read.contains_key(&expr_id) {
            let _ = self.type_expr(expr_id, None);
        }
    }

    fn check_single_arg(&mut self, expr_id: ExprId, expected: &Ty, read: &BTreeMap<ExprId, Ty>) {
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
