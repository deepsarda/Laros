//! Built-in call helpers (`Map`, `Some`, `action`, `formFor`, `Set`), unified `Ok`/`Err`
//! constructors, and bare union case calls.

use std::collections::BTreeMap;

use laros_base::Name;
use laros_diagnostics::Arg;
use laros_diagnostics::messages::{T010, T014, T015};
use laros_hir::{CallArg, ExprId, LibraryFile, LibraryOwner, Path, StdId, TypeRefId};

use crate::decl::DeclDb;
use crate::fits::{FitSite, std_adt_named};
use crate::ty::Ty;

use super::super::InferCtx;
use super::super::expr::said_by;
use super::TypeParams;
use super::args::with_param_types;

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
            self.read_args(args);
            return Ty::Unknown;
        }

        if name == "Some" {
            self.emit_expr(expr_id, T014::UseSomeNull {});
            self.read_args(args);
            return Ty::Unknown;
        }

        if name == "action" || name == "formFor" {
            if let Some(first) = args.first() {
                self.check_task_arg(expr_id, name, first.value);
            }
            for a in args.iter().skip(1) {
                let _ = self.type_expr(a.value, Some(&Ty::Unknown));
            }
            let input_ty = Ty::Var(self.unifier.fresh());
            let out_ty = Ty::Var(self.unifier.fresh());
            let ret_id = if name == "action" { "Action" } else { "Form" };
            return std_adt_named(ret_id, [input_ty, out_ty, Ty::Never]);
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
        self.read_args(args);
        Ty::Unknown
    }

    /// Checks the fields of a case of the union `of`. Where the expected type is that union, it says its
    /// type parameters, and the fields say what it leaves open.
    pub(in crate::infer::call) fn check_case(
        &mut self,
        expr_id: ExprId,
        case: &str,
        of: &Ty,
        fields: Vec<(Name, Ty)>,
        args: &[CallArg],
        expected: Option<&Ty>,
    ) {
        if let Some(expected) = said_by(expected) {
            self.unifier.solve_vars(of, expected);
        }
        let params: Vec<(Name, Ty, bool)> = fields
            .into_iter()
            .map(|(name, ty)| (name, ty, false))
            .collect();
        let mut read = BTreeMap::new();
        if let Ty::Adt(adt) = of
            && let Some(key) = adt.def.key()
        {
            let signature = self.db.signature(key);
            let type_params = TypeParams {
                of: case,
                params: signature.type_params(),
                tys: &adt.args,
            };
            let values = with_param_types(&params, args);
            for mistake in self.solve_type_params(&type_params, &values, &mut read) {
                self.emit_expr(expr_id, mistake);
            }
        }
        self.check_args(expr_id, case, &params, args, &read);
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

        if let Some(exp) = &resolved_exp
            && let Ty::Adt(adt) = exp.behind_null()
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
                self.check_case(expr_id, cname, &case_ty, fields, args, None);
            }
            return case_ty;
        }

        let Some(exp) = resolved_exp else {
            self.emit_expr(
                callee,
                T010::UnreadableBareCase {
                    case: case_name.clone(),
                },
            );
            self.read_args(args);
            return Ty::Unknown;
        };
        if exp.contains_unknown() || exp.contains_var() || self.has_lost_part(&exp) {
            self.read_args(args);
            return Ty::Unknown;
        }
        self.emit_expr(
            expr_id,
            T010::Mismatch {
                found: Arg::Ty(cname.into()),
                expected: Arg::Ty(self.print_ty(&exp)),
            },
        );
        self.read_args(args);
        Ty::Unknown
    }
}
