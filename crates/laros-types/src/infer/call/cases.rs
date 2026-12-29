//! Built-in call helpers (`Map`, `Some`, `action`, `formFor`, `Set`), unified `Ok`/`Err`
//! constructors, and bare union case calls.

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T014, T015};
use laros_hir::{CallArg, ExprId, LibraryFile, LibraryOwner, Path, StdId, TypeRefId};

use crate::fits::{FitSite, as_result_ty, std_adt_named};
use crate::ty::Ty;

use super::super::InferCtx;

impl InferCtx<'_> {
    pub(in crate::infer::call) fn call_std(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        std_id: StdId,
        type_args: &[TypeRefId],
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let name = std_id.name();

        if name == "Map" {
            self.emit_expr(expr_id, T015::MapCall {});
            for a in args {
                let _ = self.type_expr(a.value, None);
            }
            return Ty::Unknown;
        }

        if name == "Some" {
            self.emit_expr(expr_id, T014::UseSomeNull {});
            for a in args {
                let _ = self.type_expr(a.value, None);
            }
            return Ty::Unknown;
        }

        if name == "action" || name == "formFor" {
            if let Some(first) = args.first() {
                self.check_task_arg(expr_id, name, first.value);
            }
            for a in args.iter().skip(1) {
                let _ = self.type_expr(a.value, None);
            }
            let input_ty = Ty::Var(self.unifier.fresh());
            let out_ty = Ty::Var(self.unifier.fresh());
            let ret_id = if name == "action" { "Action" } else { "Form" };
            return std_adt_named(ret_id, [input_ty, out_ty, Ty::Never]);
        }

        if name == "Ok" || name == "Err" {
            let resolved_exp = expected.map(|e| self.unifier.resolve_deep(e));
            return self.call_result_ctor(expr_id, name, args, resolved_exp.as_ref());
        }

        if name == "Set" {
            let elem_exp = match expected {
                Some(Ty::Adt(adt)) if adt.def.is_std_named("Set") && adt.args.len() == 1 => {
                    Some(adt.args[0].clone())
                }
                Some(_) | None => None,
            };
            let elem_ty = elem_exp
                .clone()
                .unwrap_or_else(|| Ty::Var(self.unifier.fresh()));
            for a in args {
                if let Some(exp) = &elem_exp {
                    let _ = self.check_expr(a.value, exp, FitSite::Normal);
                } else {
                    let t = self.type_expr(a.value, None);
                    self.unifier.solve_vars(&t, &elem_ty);
                }
            }
            return std_adt_named("Set", [elem_ty]);
        }

        let name = Name::new(name);
        let forms = LibraryFile::forms(LibraryOwner::Everywhere, &name, false);
        if let Some(ret) = self.call_library(
            expr_id, callee, &name, &forms, None, type_args, args, expected,
        ) {
            return ret;
        }
        for a in args {
            let _ = self.type_expr(a.value, None);
        }
        Ty::Unknown
    }

    pub(in crate::infer::call) fn call_bare_case(
        &mut self,
        expr_id: ExprId,
        callee: ExprId,
        path: &Path,
        args: &[CallArg],
        expected: Option<&Ty>,
    ) -> Ty {
        let Some(case_name) = path.segments.last() else {
            return Ty::Unknown;
        };
        let cname = case_name.as_str();
        let resolved_exp = expected.map(|e| self.unifier.resolve_deep(e));

        // 1. Prefer any matching user union case first (including user unions defining `Ok`/`Err`).
        if let Some(exp) = &resolved_exp
            && !exp.contains_unknown()
            && !exp.contains_var()
            && let Ty::Adt(adt) = peel_nullable(exp)
            && let Some((member_idx, case_ty, fields)) =
                self.lookup_union_member(&adt.def, &adt.args, cname)
        {
            self.cases.insert(expr_id, (adt.def.clone(), member_idx));
            if fields.is_empty() && args.is_empty() {
                self.emit_expr(
                    expr_id,
                    T015::FieldlessCaseCall {
                        case: case_name.clone(),
                    },
                );
            } else {
                let params: Vec<(Name, Ty, bool)> =
                    fields.into_iter().map(|(n, t)| (n, t, false)).collect();
                self.check_args_simple(expr_id, cname, &params, args);
            }
            return case_ty;
        }

        // 2. Built-in `Result` constructors `Ok(...)` / `Err(...)`.
        if cname == "Ok" || cname == "Err" {
            return self.call_result_ctor(expr_id, cname, args, resolved_exp.as_ref());
        }

        // 3. Remaining bare cases.
        let Some(exp) = resolved_exp else {
            self.emit_expr(
                callee,
                T010::UnreadableBareCase {
                    case: case_name.clone(),
                },
            );
            for a in args {
                let _ = self.type_expr(a.value, None);
            }
            return Ty::Unknown;
        };
        if exp.contains_unknown() || exp.contains_var() || self.has_lost_part(&exp) {
            for a in args {
                let _ = self.type_expr(a.value, None);
            }
            return Ty::Unknown;
        }
        self.emit_expr(
            expr_id,
            T010::Mismatch {
                found: Arg::Ty(cname.into()),
                expected: Arg::Ty(self.print_ty(&exp)),
            },
        );
        for a in args {
            let _ = self.type_expr(a.value, None);
        }
        Ty::Unknown
    }

    fn call_result_ctor(
        &mut self,
        expr_id: ExprId,
        cname: &str,
        args: &[CallArg],
        resolved_exp: Option<&Ty>,
    ) -> Ty {
        let is_ok = cname == "Ok";
        if let Some(exp) = resolved_exp
            && !exp.contains_unknown()
            && !exp.contains_var()
        {
            if let Some((ok_ty, err_ty)) = as_result_ty(peel_nullable(exp)) {
                let (ok_ty, err_ty) = (ok_ty.clone(), err_ty.clone());
                if is_ok {
                    self.check_args_simple(
                        expr_id,
                        cname,
                        &[(Name::new("value"), ok_ty.clone(), false)],
                        args,
                    );
                } else {
                    self.check_args_simple(
                        expr_id,
                        cname,
                        &[(Name::new("error"), err_ty.clone(), false)],
                        args,
                    );
                }
                return std_adt_named("Result", [ok_ty, err_ty]);
            }
            self.emit_expr(
                expr_id,
                T010::Mismatch {
                    found: Arg::Ty(cname.into()),
                    expected: Arg::Ty(self.print_ty(exp)),
                },
            );
            for a in args {
                let _ = self.type_expr(a.value, None);
            }
            return Ty::Unknown;
        }

        // Expected is `None`, `Unknown`, or contains `InferVar`: infer `Result<ok, err>`.
        if args.len() > 1 {
            self.emit_expr(
                expr_id,
                T015::WrongArgCount {
                    callee: cname.to_owned(),
                    expected: "1 argument".to_owned(),
                    found: Arg::Count(args.len() as u32),
                },
            );
        }
        let (ok_ty, err_ty) = if is_ok {
            let ok_ty = if args.is_empty() {
                Ty::Void
            } else {
                let first = self.type_expr(args[0].value, None);
                for a in args.iter().skip(1) {
                    let _ = self.type_expr(a.value, None);
                }
                first
            };
            (ok_ty, Ty::Var(self.unifier.fresh()))
        } else {
            let err_ty = if args.is_empty() {
                self.emit_expr(
                    expr_id,
                    T015::MissingArg {
                        callee: cname.to_owned(),
                        name: Name::new("error"),
                    },
                );
                Ty::Unknown
            } else {
                let first = self.type_expr(args[0].value, None);
                for a in args.iter().skip(1) {
                    let _ = self.type_expr(a.value, None);
                }
                first
            };
            (Ty::Var(self.unifier.fresh()), err_ty)
        };
        std_adt_named("Result", [ok_ty, err_ty])
    }
}

fn peel_nullable(ty: &Ty) -> &Ty {
    match ty {
        Ty::Nullable(inner) => inner.as_ref(),
        other @ (Ty::Prim(_)
        | Ty::Void
        | Ty::Never
        | Ty::Unknown
        | Ty::JsValue
        | Ty::SelfTy
        | Ty::Param(_)
        | Ty::Var(_)
        | Ty::Package(_)
        | Ty::CatchErr(_)
        | Ty::Adt(_)
        | Ty::Fn(_)
        | Ty::Pii(_)
        | Ty::Owned(_)) => other,
    }
}
